use crate::system_info::get_platform_info;
#[cfg(all(any(target_os = "windows", target_os = "linux"), feature = "cuda"))]
use crate::system_info::has_nvidia_gpu;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExecutionProviderInfo {
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct InferenceCapabilities {
    pub providers: Vec<ExecutionProviderInfo>,
    pub platform: String,
}

#[cfg(target_os = "windows")]
#[allow(unused_mut)]
pub(super) fn build_execution_providers() -> Vec<ort::ep::ExecutionProviderDispatch> {
    let mut eps: Vec<ort::ep::ExecutionProviderDispatch> = Vec::new();

    #[cfg(feature = "cuda")]
    if has_nvidia_gpu() && ort::ep::CUDA::is_available().unwrap_or(false) {
        eps.push(ort::ep::CUDA::default().build());
    }

    eps
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(super) fn build_execution_providers() -> Vec<ort::ep::ExecutionProviderDispatch> {
    use ort::ep::ExecutionProvider;

    let mut eps: Vec<ort::ep::ExecutionProviderDispatch> = Vec::new();

    if ort::ep::CoreML::is_available().unwrap_or(false) {
        let coreml = ort::ep::CoreML::default()
            .with_subgraphs(true)
            .with_compute_units(ort::ep::coreml::ComputeUnits::CPUAndNeuralEngine);
        eps.push(coreml.build());
    }

    eps
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[allow(unused_mut)]
pub(super) fn build_execution_providers() -> Vec<ort::ep::ExecutionProviderDispatch> {
    let mut eps: Vec<ort::ep::ExecutionProviderDispatch> = Vec::new();

    #[cfg(all(feature = "cuda", target_os = "linux"))]
    if has_nvidia_gpu() && ort::ep::CUDA::is_available().unwrap_or(false) {
        eps.push(ort::ep::CUDA::default().build());
    }

    eps
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_os = "linux",
    target_os = "android"
)))]
pub(super) fn build_execution_providers() -> Vec<ort::ep::ExecutionProviderDispatch> {
    Vec::new()
}

#[allow(unused_mut)]
fn get_inference_capabilities_internal() -> InferenceCapabilities {
    let platform_info = get_platform_info();
    let platform = format!("{} {}", platform_info.os, platform_info.arch);
    let mut providers = vec![ExecutionProviderInfo {
        name: "CPU".to_string(),
    }];

    #[cfg(all(target_os = "windows", feature = "cuda"))]
    if has_nvidia_gpu() && ort::ep::CUDA::is_available().unwrap_or(false) {
        providers.insert(
            0,
            ExecutionProviderInfo {
                name: "CUDA".to_string(),
            },
        );
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        use ort::ep::ExecutionProvider;

        if ort::ep::CoreML::is_available().unwrap_or(false) {
            providers.insert(
                0,
                ExecutionProviderInfo {
                    name: "CoreML".to_string(),
                },
            );
        }
    }

    #[cfg(all(target_os = "linux", feature = "cuda"))]
    if has_nvidia_gpu() && ort::ep::CUDA::is_available().unwrap_or(false) {
        providers.insert(
            0,
            ExecutionProviderInfo {
                name: "CUDA".to_string(),
            },
        );
    }

    InferenceCapabilities {
        providers,
        platform,
    }
}

#[tauri::command]
pub fn get_inference_capabilities() -> Result<InferenceCapabilities, String> {
    Ok(get_inference_capabilities_internal())
}
