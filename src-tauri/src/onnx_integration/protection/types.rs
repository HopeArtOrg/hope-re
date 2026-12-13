use ndarray::Array4;
use ort::session::Session;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const TILE_SIZE: u32 = 224;
pub const TILE_OVERLAP: u32 = 32;
pub const SPSA_DIRECTIONS_PER_ITER: usize = 4;

pub type ModelRunFn = dyn FnMut(&mut Session, &Array4<f32>) -> Result<f32, String>;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProtectionSettings {
    pub algorithm: String,
    pub intensity: f32,
    pub output_quality: u8,
    pub render_quality: u8,
    pub glaze_style: Option<String>,
    pub nightshade_target: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProtectionResult {
    pub image_base64: String,
    pub success: bool,
    pub message: String,
    pub model_used: bool,
}

pub struct TileProgress {
    pub app: Option<tauri::AppHandle>,
    pub tile_current: u32,
    pub tile_total: u32,
}

#[derive(Debug, Clone)]
pub struct AlgorithmParams {
    pub epsilon: f32,
    pub max_iterations: u32,
    pub alpha_multiplier: f32,
    pub perceptual_weight: f32,
}

impl AlgorithmParams {
    pub fn validate(&self) -> Result<(), String> {
        if !self.epsilon.is_finite() {
            return Err(format!(
                "epsilon must be a finite number, got {}",
                self.epsilon
            ));
        }

        if self.epsilon < 0.0 {
            return Err(format!(
                "epsilon must be non-negative, got {}",
                self.epsilon
            ));
        }

        if self.epsilon <= 0.0 {
            log::warn!(
                "epsilon is very small ({}) which may cause poor protection. Consider increasing intensity.",
                self.epsilon
            );
        }

        if !self.alpha_multiplier.is_finite() || self.alpha_multiplier <= 0.0 {
            return Err(format!(
                "alpha_multiplier must be a positive finite number, got {}",
                self.alpha_multiplier
            ));
        }

        if !self.perceptual_weight.is_finite() {
            return Err(format!(
                "perceptual_weight must be a finite number, got {}",
                self.perceptual_weight
            ));
        }

        if self.perceptual_weight < 0.0 || self.perceptual_weight > 1.0 {
            return Err(format!(
                "perceptual_weight must be in range [0.0, 1.0], got {}",
                self.perceptual_weight
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProtectionProgress {
    pub stage: String,
    pub tile_current: u32,
    pub tile_total: u32,
    pub iteration_current: u32,
    pub iteration_total: u32,
    pub percent: f64,
}

#[derive(Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Running,
    Completing,
}

#[derive(Clone, Default)]
pub struct ProtectionState {
    phase: Arc<Mutex<Phase>>,
    pub is_cancelled: Arc<AtomicBool>,
    pub sessions: Arc<Mutex<HashMap<String, Session>>>,
}

pub(super) struct ProtectionRun {
    pub(super) state: ProtectionState,
}

impl ProtectionState {
    fn phase(&self) -> std::sync::MutexGuard<'_, Phase> {
        self.phase.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(super) fn begin(&self) -> Result<ProtectionRun, &'static str> {
        let mut phase = self.phase();
        if *phase != Phase::Idle {
            return Err("Protection already in progress");
        }
        self.is_cancelled.store(false, Ordering::SeqCst);
        *phase = Phase::Running;
        Ok(ProtectionRun {
            state: self.clone(),
        })
    }

    pub(super) fn cancel(&self) {
        let phase = self.phase();
        if *phase == Phase::Running {
            self.is_cancelled.store(true, Ordering::SeqCst);
        }
    }
}

impl ProtectionRun {
    pub(super) fn check_cancelled(&self) -> Result<(), String> {
        if self.state.is_cancelled.load(Ordering::SeqCst) {
            return Err("Protection cancelled".into());
        }
        Ok(())
    }

    pub(super) fn encode(
        self,
        encode: impl FnOnce() -> Result<String, String>,
        complete: impl FnOnce(),
    ) -> Result<String, String> {
        self.check_cancelled()?;
        let encoded = encode()?;
        {
            let mut phase = self.state.phase();
            self.check_cancelled()?;
            *phase = Phase::Completing;
        }
        complete();
        Ok(encoded)
    }
}

impl Drop for ProtectionRun {
    fn drop(&mut self) {
        *self.state.phase() = Phase::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_starts_with_an_empty_model_cache() {
        let state = ProtectionState::default();

        assert!(state.sessions.lock().expect("cache lock").is_empty());
    }
}

#[cfg(test)]
mod run_tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn detached_worker_owns_the_slot_until_it_exits() {
        let state = ProtectionState::default();
        let run = state.begin().unwrap();
        let (resume, wait) = channel();
        let (done, result) = channel();
        drop(tauri::async_runtime::spawn_blocking(move || {
            wait.recv().unwrap();
            let outcome = run.check_cancelled();
            drop(run);
            done.send(outcome).unwrap();
        }));
        state.cancel();
        assert!(state.begin().is_err());
        resume.send(()).unwrap();
        assert_eq!(
            result
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .unwrap_err(),
            "Protection cancelled"
        );
        assert!(state.begin().is_ok());
    }

    #[test]
    fn competing_request_cannot_clear_cancellation() {
        let state = ProtectionState::default();
        let active = state.begin().unwrap();
        assert!(state.begin().is_err());
        state.cancel();
        std::thread::scope(|scope| {
            scope.spawn(|| assert!(state.begin().is_err()));
        });
        assert!(active.state.is_cancelled.load(Ordering::SeqCst));
        drop(active);
        let next = state.begin().unwrap();
        assert!(!next.state.is_cancelled.load(Ordering::SeqCst));
    }

    #[test]
    fn cancellation_during_encoding_suppresses_completion() {
        let state = ProtectionState::default();
        let run = state.begin().unwrap();
        let result = run.encode(
            || {
                state.cancel();
                Ok("encoded".into())
            },
            || panic!("cancelled protection completed"),
        );
        assert_eq!(result.unwrap_err(), "Protection cancelled");
        assert!(state.begin().is_ok());
    }

    #[test]
    fn errors_and_dropped_work_release_the_slot() {
        let state = ProtectionState::default();
        drop(state.begin().unwrap());
        let run = state.begin().unwrap();
        let result = run.encode(
            || Err("encode failed".into()),
            || panic!("unexpected success"),
        );
        assert_eq!(result.unwrap_err(), "encode failed");
        assert!(state.begin().is_ok());
    }

    #[test]
    fn completion_keeps_the_slot_until_progress_is_sent() {
        let state = ProtectionState::default();
        state.cancel();
        let run = state.begin().unwrap();
        let result = run.encode(|| Ok("encoded".into()), || assert!(state.begin().is_err()));
        assert_eq!(result.unwrap(), "encoded");
        assert!(state.begin().is_ok());
    }
}
