use serde::Serialize;

use crate::system_info::{self, PlatformInfo};

#[derive(Debug, Clone, Serialize)]
pub struct SystemInfo {
    pub platform: PlatformInfo,
    pub cpu: String,
    pub memory: String,
    pub gpu: String,
    pub storage: String,
    pub app_version: String,
}

#[tauri::command]
pub async fn get_system_info() -> Result<SystemInfo, String> {
    tauri::async_runtime::spawn_blocking(|| SystemInfo {
        platform: system_info::get_platform_info(),
        cpu: system_info::get_cpu_info(),
        memory: system_info::get_memory_info(),
        gpu: system_info::get_gpu_info(),
        storage: system_info::get_storage_info(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    })
    .await
    .map_err(|error| error.to_string())
}

#[test]
fn system_info_is_awaitable_and_preserves_the_response() {
    let info = tauri::async_runtime::block_on(get_system_info()).unwrap();
    assert_eq!(info.app_version, env!("CARGO_PKG_VERSION"));
    assert!(!info.platform.os.is_empty());
    assert!(!info.cpu.is_empty());
    assert!(info.memory.ends_with("GB"));
    assert!(!info.gpu.is_empty());
    assert!(info.storage.ends_with("GB"));
}
