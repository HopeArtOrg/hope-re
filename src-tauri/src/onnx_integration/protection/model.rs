use std::path::PathBuf;

use ort::environment::Environment;
use ort::session::Session;
use std::sync::OnceLock;

use crate::onnx_integration::capabilities::build_execution_providers;
use crate::onnx_integration::model_downloader::resolve_downloaded_model;

fn is_git_lfs_pointer(bytes: &[u8]) -> bool {
    bytes.starts_with(b"version https://git-lfs.github.com/spec/")
}

pub fn load_model(model_path: &std::path::Path) -> Result<Session, String> {
    let model_bytes = std::fs::read(model_path)
        .map_err(|e| format!("Failed to read model at {:?}: {}", model_path, e))?;

    if is_git_lfs_pointer(&model_bytes) {
        return Err(format!(
            "Model at {:?} is a Git LFS pointer ({}B), not the actual ONNX model.\nThe model files are not downloaded. Please run: git lfs pull\nOr download models from the app settings if Git LFS is not available.",
            model_path,
            model_bytes.len()
        ));
    }

    if model_bytes.len() < 1000 {
        log::warn!(
            "Model file {:?} is suspiciously small ({}B), may not be a valid ONNX file",
            model_path,
            model_bytes.len()
        );
    }

    let eps = build_execution_providers();

    let builder = Session::builder(environment()?)
        .map_err(|e| format!("Failed to create session builder: {}", e))?
        .with_optimization_level(ort::session::builder::GraphOptimizationLevel::Level3)
        .map_err(|e| format!("Failed to set optimization level: {}", e))?;

    let mut builder = if !eps.is_empty() {
        log::info!("Loading model with {} execution provider(s)", eps.len());
        builder
            .with_execution_providers(eps)
            .map_err(|e| format!("Failed to set execution providers: {}", e))?
    } else {
        builder
    };

    builder
        .commit_from_memory(&model_bytes)
        .map_err(|e| format!("Failed to load model from {:?}: {}", model_path, e))
}

fn environment() -> Result<&'static Environment, String> {
    static ENVIRONMENT: OnceLock<Environment> = OnceLock::new();

    if let Some(environment) = ENVIRONMENT.get() {
        return Ok(environment);
    }

    let environment = ort::init()
        .with_name("hope-re")
        .build()
        .map_err(|e| format!("Failed to initialize ONNX Runtime: {}", e))?;
    let _ = ENVIRONMENT.set(environment);

    ENVIRONMENT
        .get()
        .ok_or_else(|| "ONNX Runtime environment is unavailable".to_string())
}

pub fn resolve_model_path(app: &tauri::AppHandle, model_filename: &str) -> Result<PathBuf, String> {
    use tauri::Manager;

    if let Some(downloaded) = resolve_downloaded_model(app, model_filename) {
        return Ok(downloaded);
    }

    let resource_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Failed to resolve resource directory: {}", e))?;

    let candidates = [
        resource_dir.join(model_filename),
        resource_dir.join("models").join(model_filename),
        resource_dir
            .join("src-models")
            .join("models")
            .join(model_filename),
    ];

    for path in &candidates {
        if path.exists() {
            return Ok(path.clone());
        }
    }

    if cfg!(debug_assertions) {
        let dev_candidates = [
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join("src-models")
                .join("models")
                .join(model_filename),
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("src-models")
                .join("models")
                .join(model_filename),
        ];

        for path in &dev_candidates {
            if let Ok(canonical) = path.canonicalize() {
                if canonical.exists() {
                    return Ok(canonical);
                }
            }
        }
    }

    Err(format!(
        "Model file {} not found. Please download models from the app settings or ensure they are available in {:?}",
        model_filename, resource_dir
    ))
}
