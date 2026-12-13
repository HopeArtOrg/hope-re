use sysinfo::{CpuRefreshKind, System};

pub fn get_cpu_info() -> String {
    let mut sys = match System::new() {
        Ok(sys) => sys,
        Err(_) => return "Unknown CPU".to_string(),
    };
    sys.refresh_cpu_specifics(CpuRefreshKind::nothing());

    sys.cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string())
}
