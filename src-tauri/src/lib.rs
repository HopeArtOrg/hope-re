pub mod blind_watermark;
mod commands;
mod image_input;
#[cfg(not(all(target_os = "android", not(target_arch = "aarch64"))))]
mod onnx_integration;
#[cfg(all(target_os = "android", not(target_arch = "aarch64")))]
mod onnx_stubs;
pub mod system_info;

use commands::{
    cancel_protection, check_models_status, download_model, embed_watermark, extract_watermark,
    get_inference_capabilities, get_system_info, protect_image,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            get_inference_capabilities,
            protect_image,
            embed_watermark,
            extract_watermark,
            cancel_protection,
            check_models_status,
            download_model
        ])
        .setup(|app| {
            use tauri::Manager;
            #[cfg(not(all(target_os = "android", not(target_arch = "aarch64"))))]
            app.manage(onnx_integration::protection::ProtectionState::default());

            #[cfg(target_os = "windows")]
            {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_decorations(false);
                }
            }

            let log_level = if cfg!(debug_assertions) {
                log::LevelFilter::Info
            } else {
                log::LevelFilter::Warn
            };
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log_level)
                    .build(),
            )?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[test]
fn main_window_permissions_match_frontend_operations() {
    use std::collections::BTreeSet;
    use tauri::utils::acl::capability::{CapabilityFile, PermissionEntry};

    let CapabilityFile::Capability(capability) = include_str!("../capabilities/default.json")
        .parse()
        .unwrap()
    else {
        panic!("expected one main window capability");
    };
    assert_eq!(capability.windows, ["main"]);
    assert!(capability.local && capability.remote.is_none());
    assert!(capability.webviews.is_empty());
    let permissions: BTreeSet<_> = capability
        .permissions
        .iter()
        .map(|permission| match permission {
            PermissionEntry::PermissionRef(id) => id.get(),
            _ => panic!("unexpected filesystem or command scope"),
        })
        .collect();
    assert_eq!(
        permissions,
        BTreeSet::from([
            "core:event:allow-listen",
            "core:event:allow-unlisten",
            "core:resources:allow-close",
            "core:window:allow-close",
            "core:window:allow-minimize",
            "core:window:allow-is-maximized",
            "core:window:allow-toggle-maximize",
            "core:window:allow-internal-toggle-maximize",
            "core:window:allow-start-dragging",
            "store:allow-get",
            "store:allow-set",
            "store:allow-load",
            "dialog:allow-save",
            "fs:deny-default",
            "fs:deny-open",
            "fs:deny-write",
            "fs:allow-write-file",
            "updater:allow-check",
            "updater:allow-download-and-install",
            "process:allow-restart",
        ])
    );
}
