mod algorithms;
mod encoding;
mod model;
mod preprocessing;
mod spsa;
mod tiling;
mod types;

use crate::image_input::decode_image;
use ndarray::Array4;
use ort::session::Session;
use std::sync::atomic::Ordering;

use algorithms::{
    get_glaze_params, get_glaze_style_index, get_nightshade_params, get_nightshade_target_index,
    get_noise_params, run_glaze_model, run_nightshade_model, run_noise_model,
};
use encoding::{apply_fallback_noise, encode_image_to_base64};
use model::{load_model, resolve_model_path};
use tiling::apply_model_protection;
use types::{AlgorithmParams, ProtectionProgress};
pub use types::{ProtectionResult, ProtectionSettings, ProtectionState};

use tauri::Emitter;

#[tauri::command]
pub fn cancel_protection(state: tauri::State<'_, ProtectionState>) {
    state.cancel();
    log::info!("Protection cancellation requested");
}

#[tauri::command]
pub async fn protect_image(
    app: tauri::AppHandle,
    image_base64: String,
    settings: ProtectionSettings,
    state: tauri::State<'_, ProtectionState>,
) -> Result<ProtectionResult, String> {
    let run = state.begin().map_err(localized_failure)?;
    tauri::async_runtime::spawn_blocking(move || {
        run.check_cancelled()?;
        let img = decode_image(&image_base64)?;
        drop(image_base64);
        run.check_cancelled()?;
        emit_progress(&app, "loading", 2.0);
        let (protected, message, model_used) =
            execute_protection(&app, &run.state, &img, &settings)?;
        drop(img);
        let image_base64 = run.encode(
            || {
                emit_progress(&app, "encoding", 96.0);
                encode_image_to_base64(&protected, settings.output_quality.clamp(1, 100))
            },
            || emit_progress(&app, "complete", 100.0),
        )?;
        Ok(ProtectionResult {
            image_base64,
            success: true,
            message,
            model_used,
        })
    })
    .await
    .map_err(localized_failure)?
}

fn localized_failure(error: impl std::fmt::Display) -> String {
    log::error!("Protection request failed: {error}");
    String::new()
}

fn emit_progress(app: &tauri::AppHandle, stage: &str, percent: f64) {
    let _ = app.emit(
        "protection-progress",
        ProtectionProgress {
            stage: stage.to_string(),
            tile_current: 0,
            tile_total: 0,
            iteration_current: 0,
            iteration_total: 0,
            percent,
        },
    );
}

fn execute_protection(
    app: &tauri::AppHandle,
    state: &ProtectionState,
    img: &image::DynamicImage,
    settings: &ProtectionSettings,
) -> Result<(image::DynamicImage, String, bool), String> {
    if !settings.intensity.is_finite() || settings.intensity < 0.0 {
        return Err(format!(
            "intensity must be a non-negative finite number, got {}",
            settings.intensity
        ));
    }

    let render_factor = settings.render_quality.clamp(0, 100) as f32 / 100.0;

    match settings.algorithm.as_str() {
        "noise" => {
            let params = get_noise_params(settings.intensity);
            let iterations = (params.max_iterations as f32 * render_factor).max(1.0) as u32;
            run_with_model(
                app,
                state,
                img,
                "noise_algorithm.onnx",
                params,
                iterations,
                run_noise_model,
                |img, i, iter| {
                    apply_fallback_noise(img, i, get_now_seed(), iter, || {
                        state.is_cancelled.load(Ordering::SeqCst)
                    })
                },
                "Noise",
                settings.intensity,
            )
        }
        "glaze" => {
            let style = settings.glaze_style.as_deref().unwrap_or("abstract");
            let style_index = get_glaze_style_index(style);
            let params = get_glaze_params(settings.intensity);
            let iterations = (params.max_iterations as f32 * render_factor).max(1.0) as u32;
            run_with_model(
                app,
                state,
                img,
                "glaze_algorithm.onnx",
                params,
                iterations,
                move |s, i| run_glaze_model(s, i, style_index),
                |img, i, iter| {
                    apply_fallback_noise(img, i * 0.8, style_index as u32, iter, || {
                        state.is_cancelled.load(Ordering::SeqCst)
                    })
                },
                &format!("Glaze ({})", style),
                settings.intensity,
            )
        }
        "nightshade" => {
            let target = settings.nightshade_target.as_deref().unwrap_or("dog");
            let target_index = get_nightshade_target_index(target);
            let params = get_nightshade_params(settings.intensity);
            let iterations = (params.max_iterations as f32 * render_factor).max(1.0) as u32;
            run_with_model(
                app,
                state,
                img,
                "nightshade_algorithm.onnx",
                params,
                iterations,
                move |s, i| run_nightshade_model(s, i, target_index),
                |img, i, iter| {
                    apply_fallback_noise(img, i * 1.2, target_index as u32 + 100, iter, || {
                        state.is_cancelled.load(Ordering::SeqCst)
                    })
                },
                &format!("Nightshade ({})", target),
                settings.intensity,
            )
        }
        _ => Err(format!("Unknown algorithm: {}", settings.algorithm)),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_with_model<F, G>(
    app: &tauri::AppHandle,
    state: &ProtectionState,
    img: &image::DynamicImage,
    model_name: &str,
    params: AlgorithmParams,
    iterations: u32,
    mut run_fn: F,
    fallback_fn: G,
    label: &str,
    intensity: f32,
) -> Result<(image::DynamicImage, String, bool), String>
where
    F: FnMut(&mut Session, &Array4<f32>) -> Result<f32, String> + 'static,
    G: FnOnce(&image::DynamicImage, f32, u32) -> Result<image::DynamicImage, String>,
{
    let model_result = resolve_model_path(app, model_name).and_then(|path| {
        let mut sessions = state
            .sessions
            .lock()
            .map_err(|_| "model cache is poisoned".to_string())?;

        if !sessions.contains_key(model_name) {
            sessions.insert(model_name.to_string(), load_model(&path)?);
        }

        Ok(())
    });

    match model_result {
        Ok(()) => {
            log::info!("{} ONNX model ready", label);
            let mut sessions = state
                .sessions
                .lock()
                .map_err(|_| "model cache is poisoned".to_string())?;
            let session = sessions
                .get_mut(model_name)
                .ok_or_else(|| format!("{} model missing from cache", label))?;
            let protected = apply_model_protection(
                img,
                session,
                &params,
                iterations,
                &mut run_fn,
                Some(app),
                state,
            )?;
            Ok((
                protected,
                format!("{} protection applied with ONNX model", label),
                true,
            ))
        }
        Err(e) => {
            log::error!("{} model failed to load: {}", label, e);
            if state.is_cancelled.load(Ordering::SeqCst) {
                return Err("Protection cancelled".to_string());
            }
            let protected = fallback_fn(img, intensity, iterations)?;
            Ok((
                protected,
                format!("{} protection applied with fallback ({})", label, e),
                false,
            ))
        }
    }
}

fn get_now_seed() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_else(|_| std::time::Duration::from_secs(0))
        .as_secs() as u32
}

#[cfg(test)]
mod baseline;

#[cfg(test)]
mod input_tests {
    use super::decode_image;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;

    #[test]
    fn protection_enforces_image_axis_limit() {
        for width in [16384, 16385] {
            let mut bytes = Cursor::new(Vec::new());
            RgbImage::new(width, 1)
                .write_to(&mut bytes, ImageFormat::Png)
                .unwrap();
            let input = format!(
                "data:image/png;base64,{}",
                STANDARD.encode(bytes.into_inner())
            );
            assert_eq!(decode_image(&input).is_ok(), width == 16384);
        }
    }
}
