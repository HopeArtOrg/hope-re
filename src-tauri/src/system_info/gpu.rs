use std::sync::Mutex;
use std::time::{Duration, Instant};

const GPU_CACHE_TTL: Duration = Duration::from_secs(5);
static GPU: Mutex<Option<(Instant, GpuDetails)>> = Mutex::new(None);

#[derive(Clone)]
struct GpuDetails {
    name: String,
    vram_mb: Option<u64>,
}

fn cached_gpu_at(
    cache: &mut Option<(Instant, GpuDetails)>,
    now: Instant,
    probe: impl FnOnce() -> GpuDetails,
) -> &GpuDetails {
    if cache
        .as_ref()
        .is_some_and(|(at, _)| now.duration_since(*at) >= GPU_CACHE_TTL)
    {
        *cache = None;
    }
    &cache.get_or_insert_with(|| (now, probe())).1
}

fn gpu_details() -> GpuDetails {
    let mut cache = GPU.lock().unwrap_or_else(|error| error.into_inner());
    cached_gpu_at(&mut cache, Instant::now(), detect_gpu).clone()
}

impl GpuDetails {
    fn is_nvidia(&self) -> bool {
        self.name.to_uppercase().contains("NVIDIA")
    }

    fn into_display_name(self) -> String {
        if let Some(vram) = self.vram_mb {
            let vram_gb = vram / 1024;
            if vram_gb > 0 {
                format!("{} ({} GB)", self.name, vram_gb)
            } else {
                format!("{} ({} MB)", self.name, vram)
            }
        } else {
            self.name
        }
    }
}

pub fn has_nvidia_gpu() -> bool {
    gpu_details().is_nvidia()
}

pub fn get_gpu_info() -> String {
    gpu_details().into_display_name()
}

fn detect_gpu() -> GpuDetails {
    #[cfg(target_os = "windows")]
    {
        detect_gpu_windows()
    }

    #[cfg(target_os = "macos")]
    {
        detect_gpu_macos()
    }

    #[cfg(target_os = "linux")]
    {
        detect_gpu_linux()
    }

    #[cfg(target_os = "ios")]
    {
        detect_gpu_ios()
    }

    #[cfg(target_os = "android")]
    {
        detect_gpu_android()
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_os = "ios",
        target_os = "android"
    )))]
    {
        GpuDetails {
            name: "N/A".to_string(),
            vram_mb: None,
        }
    }
}

#[cfg(target_os = "windows")]
fn detect_gpu_windows() -> GpuDetails {
    if let Some(gpu) = detect_gpu_windows_dxgi() {
        return gpu;
    }

    detect_gpu_windows_wmic()
}

#[cfg(target_os = "windows")]
fn detect_gpu_windows_dxgi() -> Option<GpuDetails> {
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::System::Com::*;

    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return None;
        }

        let factory: IDXGIFactory1 = match CreateDXGIFactory1() {
            Ok(f) => f,
            Err(_) => {
                CoUninitialize();
                return None;
            }
        };

        let adapter = match factory.EnumAdapters1(0) {
            Ok(a) => a,
            Err(_) => {
                CoUninitialize();
                return None;
            }
        };

        let desc = match adapter.GetDesc1() {
            Ok(d) => d,
            Err(_) => {
                CoUninitialize();
                return None;
            }
        };

        let name = String::from_utf16_lossy(&desc.Description)
            .trim_end_matches('\0')
            .to_string();

        let vram_mb = (desc.DedicatedVideoMemory / 1024 / 1024) as u64;

        CoUninitialize();

        Some(GpuDetails {
            name,
            vram_mb: if vram_mb > 0 { Some(vram_mb) } else { None },
        })
    }
}

#[cfg(target_os = "windows")]
fn detect_gpu_windows_wmic() -> GpuDetails {
    use std::process::Command;

    let output = Command::new("wmic")
        .args(["path", "win32_VideoController", "get", "name"])
        .output();

    if let Ok(output) = output {
        let gpu_output = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = gpu_output.lines().collect();

        if lines.len() > 1 {
            let gpu_name = lines[1].trim();
            if !gpu_name.is_empty() {
                return GpuDetails {
                    name: gpu_name.to_string(),
                    vram_mb: None,
                };
            }
        }
    }

    GpuDetails {
        name: "N/A".to_string(),
        vram_mb: None,
    }
}

#[cfg(target_os = "macos")]
fn detect_gpu_macos() -> GpuDetails {
    use std::process::Command;

    let output = Command::new("system_profiler")
        .args(["SPDisplaysDataType"])
        .output();

    if let Ok(output) = output {
        let gpu_output = String::from_utf8_lossy(&output.stdout);
        let mut gpu_name = String::new();
        let mut vram_mb: Option<u64> = None;

        for line in gpu_output.lines() {
            let line_trimmed = line.trim();

            if line_trimmed.starts_with("Chipset Model: ") {
                if let Some((_, after)) = line_trimmed.split_once(": ") {
                    gpu_name = after.trim().to_string();
                }
            }

            if line_trimmed.contains("VRAM") && line_trimmed.contains(":") {
                if let Some((_, after)) = line_trimmed.split_once(": ") {
                    let vram_str = after.trim();
                    vram_mb = parse_vram(vram_str);
                }
            }
        }

        if !gpu_name.is_empty() {
            return GpuDetails {
                name: gpu_name,
                vram_mb,
            };
        }
    }

    GpuDetails {
        name: "N/A".to_string(),
        vram_mb: None,
    }
}

#[cfg(target_os = "linux")]
fn detect_gpu_linux() -> GpuDetails {
    use std::process::Command;

    let output = Command::new("lspci").args(["-v"]).output();

    if let Ok(output) = output {
        let lspci_output = String::from_utf8_lossy(&output.stdout);
        let mut gpu_name = String::new();
        let mut vram_mb: Option<u64> = None;
        let mut in_vga_section = false;

        for line in lspci_output.lines() {
            if line.contains("VGA compatible controller") || line.contains("3D controller") {
                if let Some(gpu_part) = line.split(':').nth(2) {
                    gpu_name = gpu_part.trim().to_string();
                    in_vga_section = true;
                }
            } else if in_vga_section && line.contains("Memory at") && line.contains("size=") {
                if let Some(size_part) = line.split("size=").nth(1) {
                    let size_str = size_part.split(']').next().unwrap_or("").trim();
                    vram_mb = parse_vram(size_str);
                    break;
                }
            } else if in_vga_section && line.is_empty() {
                break;
            }
        }

        if !gpu_name.is_empty() {
            return GpuDetails {
                name: gpu_name,
                vram_mb,
            };
        }
    }

    GpuDetails {
        name: "N/A".to_string(),
        vram_mb: None,
    }
}

#[cfg(target_os = "ios")]
fn detect_gpu_ios() -> GpuDetails {
    GpuDetails {
        name: "Apple GPU (Metal)".to_string(),
        vram_mb: None,
    }
}

#[cfg(target_os = "android")]
fn detect_gpu_android() -> GpuDetails {
    use std::process::Command;

    let output = Command::new("getprop").args(["ro.hardware"]).output();

    if let Ok(output) = output {
        let hardware = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !hardware.is_empty() {
            return GpuDetails {
                name: format!("{} GPU", hardware),
                vram_mb: None,
            };
        }
    }

    GpuDetails {
        name: "Mobile GPU".to_string(),
        vram_mb: None,
    }
}

#[cfg(any(test, target_os = "macos", target_os = "linux"))]
fn parse_vram(vram_str: &str) -> Option<u64> {
    let vram_lower = vram_str.to_lowercase();

    let number: u64 = vram_str
        .chars()
        .filter(|c| c.is_numeric())
        .collect::<String>()
        .parse()
        .ok()?;

    if vram_lower.contains("gb") {
        Some(number * 1024)
    } else if vram_lower.contains("mb") {
        Some(number)
    } else if vram_lower.contains('g') {
        Some(number * 1024)
    } else {
        Some(number)
    }
}

#[test]
fn display_and_nvidia_check_share_one_probe() {
    let mut cache = None;
    let mut probes = 0;
    let start = Instant::now();
    let mut read = |seconds| {
        cached_gpu_at(&mut cache, start + Duration::from_secs(seconds), || {
            probes += 1;
            GpuDetails {
                name: "Nvidia Test".to_owned(),
                vram_mb: Some(8192),
            }
        })
        .clone()
    };

    assert_eq!(read(0).into_display_name(), "Nvidia Test (8 GB)");
    assert!(read(1).is_nvidia());
    assert_eq!(read(2).into_display_name(), "Nvidia Test (8 GB)");
    assert!(read(4).is_nvidia());
    assert_eq!(probes, 1);
}

#[test]
fn parses_vram_in_megabytes() {
    assert_eq!(parse_vram("256M"), Some(256));
    assert_eq!(parse_vram("8 GB"), Some(8192));
    assert_eq!(parse_vram("512 MB"), Some(512));
    assert_eq!(parse_vram("unavailable"), None);
}

#[test]
fn expired_gpu_probe_retries_failures_and_detects_hardware_changes() {
    let mut cache = None;
    let start = Instant::now();
    let probe = |name: &str| GpuDetails {
        name: name.to_owned(),
        vram_mb: None,
    };
    let first = cached_gpu_at(&mut cache, start, || probe("N/A"));
    assert_eq!(first.name, "N/A");
    let warm = cached_gpu_at(&mut cache, start + Duration::from_secs(4), || {
        panic!("probe repeated before expiry")
    });
    assert_eq!(warm.name, "N/A");
    let recovered = cached_gpu_at(&mut cache, start + Duration::from_secs(5), || {
        probe("NVIDIA")
    });
    assert_eq!(recovered.name, "NVIDIA");
    let changed = cached_gpu_at(&mut cache, start + Duration::from_secs(10), || probe("AMD"));
    assert_eq!(changed.name, "AMD");
}
