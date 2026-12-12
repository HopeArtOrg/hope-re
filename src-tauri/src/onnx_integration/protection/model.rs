use std::path::PathBuf;

use ort::environment::Environment;
use ort::session::Session;
use std::sync::OnceLock;

use crate::onnx_integration::capabilities::build_execution_providers;
use crate::onnx_integration::model_downloader::{read_verified_model, resolve_downloaded_model};

pub fn load_model(model_path: &std::path::Path) -> Result<Session, String> {
    let model_bytes = read_verified_model(model_path)?;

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
            if path.is_file() {
                return Ok(path.clone());
            }
        }
    }

    Err(format!(
        "Model file {} not found. Please download models from the app settings or ensure they are available in {:?}",
        model_filename, resource_dir
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_replacement_before_ort_parses_it() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let candidate = dir.join("noise_algorithm.onnx");
        std::fs::write(&candidate, b"original").unwrap();
        let resolved = candidate.canonicalize().unwrap();
        let replacement = dir.join("replacement");
        std::fs::write(&replacement, [0; 4096]).unwrap();
        std::fs::rename(replacement, candidate).unwrap();
        let result = load_model(&resolved);
        std::fs::remove_dir_all(dir).unwrap();
        assert!(matches!(result, Err(error) if error.contains("integrity")));
    }
}
