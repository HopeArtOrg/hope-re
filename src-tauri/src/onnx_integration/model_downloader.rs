use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::AsyncWriteExt;

const GITHUB_RELEASE_URL: &str = "https://github.com/HopeArtOrg/hope-re/releases/download";

struct Model {
    name: &'static str,
    size: u64,
    sha256: &'static str,
    verified_file: Mutex<Option<FileStamp>>,
}

static MODELS: [Model; 3] = [
    Model::new(
        "noise_algorithm.onnx",
        351470439,
        "83db45e0fcf2ae7f95822fc2afbffd299ba71a79e01fc3f274c35de662a2e07d",
    ),
    Model::new(
        "glaze_algorithm.onnx",
        351461680,
        "3cb3d787aa1e7a26a352b9066644b8478d7bf12b06cd66ca775c6daf7a3a137b",
    ),
    Model::new(
        "nightshade_algorithm.onnx",
        351467826,
        "50998dcf6ea6d5455d71c13a21c98e1e25365ce63e021bc6d0caac6320a07a68",
    ),
];

#[derive(PartialEq)]
struct FileStamp {
    path: PathBuf,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}

impl Model {
    const fn new(name: &'static str, size: u64, sha256: &'static str) -> Self {
        Self {
            name,
            size,
            sha256,
            verified_file: Mutex::new(None),
        }
    }

    fn acquire_download(&self, dest: &Path) -> Result<std::fs::File, String> {
        let lock = std::fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dest.with_extension("onnx.lock"))
            .map_err(|e| format!("Failed to open download lock: {e}"))?;
        lock.try_lock()
            .map_err(|e| format!("Cannot start another download for {}: {e}", self.name))?;

        if let Some(dir) = dest.parent() {
            self.remove_abandoned_downloads(dir);
        }
        Ok(lock)
    }

    fn remove_abandoned_downloads(&self, dir: &Path) {
        let Ok(entries) = dir.read_dir() else { return };
        let prefix = format!("{}.tmp.", self.name);
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| name.strip_prefix(&prefix)) else {
                continue;
            };
            if uuid::Uuid::parse_str(id).is_err()
                || !entry.file_type().is_ok_and(|kind| kind.is_file())
            {
                continue;
            }
            if let Ok(file) = std::fs::File::options().write(true).open(entry.path()) {
                if file.try_lock().is_ok() {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }

    fn stamp(&self, path: &Path, metadata: std::fs::Metadata) -> Option<FileStamp> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        if !metadata.is_file() || metadata.len() != self.size {
            return None;
        }
        Some(FileStamp {
            path: path.to_owned(),
            modified: metadata.modified().ok()?,
            #[cfg(unix)]
            identity: (
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            ),
        })
    }

    fn matches(&self, size: u64, hash: Sha256) -> bool {
        size == self.size
            && hash
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
                == self.sha256
    }

    fn verified(&self, path: &Path) -> bool {
        self.verify(path).is_some()
    }

    fn verify(&self, path: &Path) -> Option<()> {
        let mut cached = self.verified_file.lock().ok()?;
        let stamp = self.stamp(path, path.symlink_metadata().ok()?)?;
        if cfg!(unix) && cached.as_ref() == Some(&stamp) {
            return Some(());
        }

        let mut file = std::fs::File::open(path).ok()?.take(self.size + 1);
        let mut buffer = vec![0; 128 * 1024];
        let mut hash = Sha256::new();
        let mut size = 0;
        loop {
            let count = file.read(&mut buffer).ok()?;
            if count == 0 {
                break;
            }
            size += count as u64;
            hash.update(&buffer[..count]);
        }

        if !self.matches(size, hash)
            || self.stamp(path, file.get_ref().metadata().ok()?)? != stamp
            || self.stamp(path, path.symlink_metadata().ok()?)? != stamp
        {
            return None;
        }
        *cached = Some(stamp);
        Some(())
    }

    async fn check(&'static self, path: PathBuf) -> Result<bool, String> {
        tokio::task::spawn_blocking(move || self.verified(&path))
            .await
            .map_err(|e| format!("Model verification failed: {e}"))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelStatus {
    pub name: String,
    pub exists: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelsCheckResult {
    pub models: Vec<ModelStatus>,
    pub all_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
struct DownloadProgress {
    model_name: String,
    downloaded_bytes: u64,
    total_bytes: u64,
    progress_percent: f64,
}

fn get_models_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {}", e))?;

    let models_dir = app_data.join("models");

    if !models_dir.exists() {
        std::fs::create_dir_all(&models_dir)
            .map_err(|e| format!("Failed to create models directory: {}", e))?;
    }

    Ok(models_dir)
}

pub(super) fn read_verified_model(path: &Path) -> Result<Vec<u8>, String> {
    let name = path.file_name().and_then(|name| name.to_str());
    let model = MODELS.iter().find(|model| Some(model.name) == name);
    read_model_bytes(path, model)
}

fn read_model_bytes(path: &Path, model: Option<&Model>) -> Result<Vec<u8>, String> {
    let read_error = |e| format!("Failed to read model at {path:?}: {e}");
    let file = std::fs::File::open(path).map_err(read_error)?;
    let metadata = file.metadata().map_err(read_error)?;
    let integrity_error = || format!("Model integrity check failed for {path:?}");
    if !metadata.is_file() {
        return Err(integrity_error());
    }

    let expected = model.filter(|model| metadata.len() == model.size);
    let limit = expected.map_or(1024, |model| model.size + 1);
    let mut bytes = Vec::with_capacity(limit as usize);
    file.take(limit)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if bytes.starts_with(b"version https://git-lfs.github.com/spec/") {
        return Err(format!(
            "Model at {path:?} is a Git LFS pointer ({}B), not the actual ONNX model.\nThe model files are not downloaded. Please run: git lfs pull\nOr download models from the app settings if Git LFS is not available.",
            bytes.len()
        ));
    }
    let model = expected.ok_or_else(integrity_error)?;
    if !model.matches(bytes.len() as u64, Sha256::new_with_prefix(&bytes)) {
        return Err(integrity_error());
    }
    Ok(bytes)
}

pub fn resolve_downloaded_model(app: &AppHandle, model_filename: &str) -> Option<PathBuf> {
    let model = MODELS.iter().find(|model| model.name == model_filename)?;
    let path = get_models_dir(app).ok()?.join(model.name);
    model.verified(&path).then_some(path)
}

struct PartialDownload(PathBuf);

impl Drop for PartialDownload {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

async fn store_download<B: AsRef<[u8]>, E: std::fmt::Display>(
    model: &Model,
    dest: &Path,
    length: Option<u64>,
    mut stream: impl futures_util::Stream<Item = Result<B, E>> + Unpin,
    mut progress: impl FnMut(u64),
) -> Result<(), String> {
    if length.is_some_and(|size| size != model.size) {
        return Err(format!("Unexpected content length for {}", model.name));
    }

    let path = dest.with_extension(format!("onnx.tmp.{}", uuid::Uuid::new_v4()));
    let output = std::fs::File::create_new(&path)
        .map_err(|e| format!("Failed to create temporary file: {e}"))?;
    let temp = PartialDownload(path);
    let mut file = tokio::fs::File::from_std(output);
    let mut hash = Sha256::new();
    let mut size = 0;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Download interrupted: {e}"))?;
        let bytes = chunk.as_ref();
        if bytes.len() as u64 > model.size - size {
            return Err(format!("Download exceeds expected size for {}", model.name));
        }
        file.write_all(bytes)
            .await
            .map_err(|e| format!("Failed to write chunk: {e}"))?;
        hash.update(bytes);
        size += bytes.len() as u64;
        if size < model.size {
            progress(size);
        }
    }
    if !model.matches(size, hash) {
        return Err(format!("Model integrity check failed for {}", model.name));
    }
    file.flush()
        .await
        .map_err(|e| format!("Failed to flush file: {e}"))?;
    let output = file.into_std().await;
    std::fs::rename(&temp.0, dest).map_err(|e| format!("Failed to finalize download: {e}"))?;
    if let Ok(metadata) = output.metadata() {
        if let Ok(mut cached) = model.verified_file.lock() {
            *cached = model.stamp(dest, metadata);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn check_models_status(app: AppHandle) -> Result<ModelsCheckResult, String> {
    let models_dir = get_models_dir(&app)?;
    let mut models = Vec::new();
    let mut all_ready = true;

    for model in &MODELS {
        let path = models_dir.join(model.name);
        drop(model.acquire_download(&path));
        let exists = model.check(path.clone()).await?;
        let size_bytes = path.symlink_metadata().map(|m| m.len()).unwrap_or(0);
        if !exists {
            all_ready = false;
        }

        models.push(ModelStatus {
            name: model.name.to_string(),
            exists,
            size_bytes,
        });
    }

    Ok(ModelsCheckResult { models, all_ready })
}

#[tauri::command]
pub async fn download_model(app: AppHandle, model_name: String) -> Result<String, String> {
    let model = MODELS
        .iter()
        .find(|model| model.name == model_name)
        .ok_or_else(|| format!("Unknown model: {model_name}"))?;
    let dest_path = get_models_dir(&app)?.join(model.name);
    let _download_lock = model.acquire_download(&dest_path)?;
    if model.check(dest_path.clone()).await? {
        return Ok(format!("{model_name} already downloaded"));
    }

    let version = env!("CARGO_PKG_VERSION");
    let url = format!("{}/v{}/{}", GITHUB_RELEASE_URL, version, model_name);

    let builder = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::limited(10));
    #[cfg(target_os = "android")]
    let builder = super::model_tls::with_mozilla_roots(builder)?;
    let client = builder
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .get(&url)
        .header("Accept", "application/octet-stream")
        .send()
        .await
        .map_err(|e| format!("Failed to download {}: {}", model_name, e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Download failed for {} (HTTP {}). The model may not be available for version {}",
            model_name,
            response.status(),
            version
        ));
    }

    let total_bytes = model.size;
    let mut last_emitted_percent = -1.0;
    store_download(
        model,
        &dest_path,
        response.content_length(),
        response.bytes_stream(),
        |downloaded_bytes| {
            let progress_percent = downloaded_bytes as f64 / total_bytes as f64 * 100.0;
            if (progress_percent - last_emitted_percent).abs() >= 0.5 {
                last_emitted_percent = progress_percent;
                let _ = app.emit(
                    "model-download-progress",
                    DownloadProgress {
                        model_name: model_name.clone(),
                        downloaded_bytes,
                        total_bytes,
                        progress_percent,
                    },
                );
            }
        },
    )
    .await?;
    let downloaded_bytes = total_bytes;
    let _ = app.emit(
        "model-download-progress",
        DownloadProgress {
            model_name: model_name.clone(),
            downloaded_bytes,
            total_bytes,
            progress_percent: 100.0,
        },
    );

    Ok(format!("{} downloaded successfully", model_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::stream;
    use tauri::async_runtime::block_on;

    fn fixture() -> (PathBuf, Model) {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let model = Model::new(
            "test.onnx",
            3,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        );
        (dir.join(model.name), model)
    }

    #[test]
    fn rejects_corrupt_cache_and_detects_same_size_replacement() {
        let (path, model) = fixture();
        std::fs::write(&path, [42; 2048]).unwrap();
        assert!(!model.verified(&path));
        std::fs::write(&path, b"abc").unwrap();
        assert!(model.verified(&path));
        assert!(model.verified(&path));
        let replacement = path.with_extension("new");
        std::fs::write(&replacement, b"bad").unwrap();
        std::fs::rename(replacement, &path).unwrap();
        assert!(!model.verified(&path));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn errors_preserve_destination_and_other_downloads() {
        let (path, model) = fixture();
        let dir = path.parent().unwrap();
        let active = dir.join("test.onnx.tmp.active");
        std::fs::write(&active, b"partial").unwrap();
        std::fs::write(&path, b"original").unwrap();
        for (length, chunks) in [
            (Some(4), vec![Ok("abc")]),
            (None, vec![Ok("ab"), Ok("cd")]),
            (Some(3), vec![Ok("a")]),
            (None, vec![Ok("bad")]),
            (None, vec![Ok("a"), Err("interrupted")]),
        ] {
            assert!(block_on(store_download(
                &model,
                &path,
                length,
                stream::iter(chunks),
                |_| {}
            ))
            .is_err());
            assert_eq!(std::fs::read(&path).unwrap(), b"original");
            assert!(active.exists());
            assert_eq!(std::fs::read_dir(dir).unwrap().count(), 2);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reaps_orphan_and_cleans_up_after_rename_failure() {
        let (path, model) = fixture();
        let dir = path.parent().unwrap();
        std::fs::create_dir(&path).unwrap();
        let orphan = path.with_extension(format!("onnx.tmp.{}", uuid::Uuid::new_v4()));
        std::fs::write(&orphan, b"partial").unwrap();
        let active = path.with_extension(format!("onnx.tmp.{}", uuid::Uuid::new_v4()));
        let owner = std::fs::File::create_new(&active).unwrap();
        owner.try_lock().unwrap();
        let lock = model.acquire_download(&path).unwrap();
        let result = block_on(store_download(
            &model,
            &path,
            None,
            stream::iter([Ok::<_, &str>("abc")]),
            |_| {},
        ));
        assert!(result.unwrap_err().contains("finalize"));
        assert!(!orphan.exists());
        assert!(active.exists());
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 3);
        drop(lock);
        drop(owner);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn duplicate_transfer_is_blocked_before_fetch_and_released_on_drop() {
        let (path, model) = fixture();
        let first = model.acquire_download(&path).unwrap();
        let active = path.with_extension(format!("onnx.tmp.{}", uuid::Uuid::new_v4()));
        std::fs::write(&active, b"partial").unwrap();
        assert!(model.acquire_download(&path).is_err());
        assert!(active.exists());
        drop(first);
        drop(model.acquire_download(&path).unwrap());
        assert!(!active.exists());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn session_bytes_are_verified_even_after_status_succeeds() {
        let (path, model) = fixture();
        std::fs::write(&path, b"abc").unwrap();
        assert!(model.verified(&path));
        let bytes = read_model_bytes(&path, Some(&model)).unwrap();
        std::fs::write(&path, b"bad").unwrap();
        assert_eq!(bytes, b"abc");
        assert!(read_model_bytes(&path, Some(&model)).is_err());
        std::fs::write(&path, b"abcd").unwrap();
        assert!(read_model_bytes(&path, Some(&model)).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(not(unix))]
    #[test]
    fn ambiguous_stamp_cannot_authorize_bad_content() {
        let (path, model) = fixture();
        std::fs::write(&path, b"bad").unwrap();
        *model.verified_file.lock().unwrap() = model.stamp(&path, path.metadata().unwrap());
        assert!(!model.verified(&path));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn concurrent_valid_downloads_publish_only_verified_bytes() {
        let (path, model) = fixture();
        let download = || {
            store_download(
                &model,
                &path,
                None,
                stream::iter([Ok::<_, &str>("a"), Ok("bc")]),
                |_| {},
            )
        };
        let (first, second) = block_on(futures_util::future::join(download(), download()));
        first.unwrap();
        second.unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"abc");
        assert!(model.verified(&path));
        let dir = path.parent().unwrap();
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cancelled_download_removes_only_its_partial_file() {
        let (path, model) = fixture();
        let dir = path.parent().unwrap();
        block_on(async {
            let chunks = stream::iter([Ok::<_, &str>("a")]).chain(stream::pending());
            let download = store_download(&model, &path, None, chunks, |_| {});
            assert!(futures_util::FutureExt::now_or_never(download).is_none());
        });
        assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn pins_match_lfs_pointers_or_hydrated_models() {
        let dir = std::env::var_os("HOPE_TEST_MODEL_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src-models/models")
            });
        for model in &MODELS {
            let path = dir.join(model.name);
            if path.metadata().unwrap().len() < 1024 {
                let pointer = std::fs::read_to_string(path).unwrap();
                assert!(pointer
                    .lines()
                    .any(|line| line == format!("oid sha256:{}", model.sha256)));
                assert!(pointer
                    .lines()
                    .any(|line| line == format!("size {}", model.size)));
            } else {
                assert!(model.verified(&path), "{}", model.name);
                assert_eq!(read_verified_model(&path).unwrap().len() as u64, model.size);
            }
        }
    }
}
