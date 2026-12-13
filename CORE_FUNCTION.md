# Hope:RE - Core Functions

What the app does and how each feature flows from the Svelte UI through the Tauri command layer into Rust. For the underlying architecture and ONNX pipeline internals see [CODEBASE.md](CODEBASE.md); for code style see [CODING_CONVENTION.md](CODING_CONVENTION.md).

## Tauri Command Surface

All backend calls go through `invoke()` wrappers in `src/lib/queries/` (TanStack Query hooks). Registered commands (`src-tauri/src/lib.rs`):

| Command                      | Input                                  | Output                  | Purpose                                 |
| ---------------------------- | -------------------------------------- | ----------------------- | --------------------------------------- |
| `protect_image`              | `imageBase64`, `settings`              | `ProtectionResult`      | Run the protection pipeline             |
| `cancel_protection`          | none                                   | none                    | Request cancellation of the active job  |
| `embed_watermark`            | `imageBase64`, `watermark`, `seed?`    | signed image (base64)   | Embed a blind watermark                 |
| `extract_watermark`          | `imageBase64`, `watermarkLen`, `seed?` | extracted text          | Recover an embedded watermark           |
| `check_models_status`        | none                                   | `ModelsCheckResult`     | Report verified local ONNX models       |
| `download_model`             | `modelName`                            | status string           | Download one ONNX model                 |
| `get_inference_capabilities` | none                                   | `InferenceCapabilities` | List available execution providers      |
| `get_system_info`            | none                                   | `SystemInfo`            | CPU/GPU/memory/storage/platform details |

## Image Input Limits

Protection and watermarking accept PNG, JPEG and WebP. The file after base64 decoding must be at most 64 MiB. Neither width nor height may exceed 16,384 pixels. The total pixel count (width times height) must also fit the operation.

| Operation                         | Maximum pixels |
| --------------------------------- | -------------: |
| Protection                        |     33,554,432 |
| Watermark embedding or extraction |     16,777,216 |

## Image Protection (Cloak Canvas)

All machine learning runs on device. The app processes artwork locally and downloads model files separately.

- Algorithms: `noise` (adversarial noise), `glaze` (style cloaking with a style index), `nightshade` (data poisoning toward a target concept).
- UI: `glaze-tab` + `ProtectionMenu` collect algorithm, intensity, output quality, render quality, and the conditional glaze style or nightshade target. `buildProtectionSettings()` normalizes them (intensity slider value divided by 100) into `ProtectionSettings`.
- Execution: `use-protection.svelte.ts` calls `protect_image` and subscribes to the `protection-progress` event (`stage`, `tile_current`/`tile_total`, `iteration_current`/`iteration_total`, `percent`); stages are `loading`, `processing`, `encoding`, `complete`.
- Result: `ProtectionResult { image_base64, success, message, model_used }`. When the ONNX models are unavailable the backend falls back to basic protection and `model_used` is `false`; the UI shows a fallback warning.
- The backend allows one active protection job at a time. It rejects overlapping requests until the worker exits, even if the UI has already reset.
- Cancellation is cooperative. The UI resets without showing an error and ignores late results. The worker checks for cancellation before encoding and again after encoding. If `cancel_protection` arrives during encoding, the encoder can finish, but the worker discards the output and skips the `complete` event. Once the worker enters the completion phase, cancellation has no effect.

## Blind Watermarking (Signature Ink)

The `blind_watermark` crate embeds a signature in the frequency domain.

- Embed (`embed_watermark`): hides UTF-8 signature text, optionally keyed by a numeric seed. The UI records the signature length in UTF-8 bytes and can hand the signed canvas straight to the verifier (`use-watermark-state.svelte.ts` carries image, length, and seed between the two sub-tabs).
- Extract (`extract_watermark`): recovers `watermarkLen` bytes, optionally with the seed. The frontend validates the result with a printability check (at least 70 percent printable characters) before declaring the signature verified; garbage output is reported as "no valid signature".

## Model Management

The app downloads the three ONNX models separately from the installer. Each model has a pinned filename, exact byte count and SHA-256 digest built into the app.

- `ResourceDownloadGuard` uses `check_models_status` to request missing or invalid models. The status field `exists` means the cached file passed verification. On Unix, the app can reuse a successful check while the file path, size, identity and timestamps remain unchanged. The dialog tracks `model-download-progress` events and can be minimized while downloads continue.
- `download_model` accepts a known model name and fetches `https://github.com/HopeArtOrg/hope-re/releases/download/v{version}/{modelName}` using the Cargo package version. It counts and hashes incoming bytes while writing a temporary file under `app_data_dir/models/`. Only a matching size and digest allow the file to replace the destination. A failed integrity check leaves the previous file untouched.
- Each new ONNX Runtime session independently checks the size and SHA-256 digest of the bytes read into memory, even after a successful cache check. The runtime loads those same verified bytes. This also applies to resource files and local development models.
- To verify the on-device cache, compare the local file's byte count and SHA-256 digest with the corresponding Git LFS pointer at the release tag. A progress event or a logged digest alone cannot establish a match. See [CI_CD_PIPELINE.md](CI_CD_PIPELINE.md) for the upload checks.

## Inference Capabilities

`get_inference_capabilities` returns the active ONNX Runtime execution providers for the current platform (CUDA, DirectML, CoreML, XNNPACK, or CPU fallback, selected via `#[cfg(...)]`). The UI surfaces them as a badge next to the protection menu.

## System Info (Studio Vitals)

`get_system_info` gathers OS/hostname, CPU, memory, GPU, storage, and the app version via the `system_info` module; the header dialog renders it with a manual refresh.

## Auto-Update

On desktop, `use-updater.svelte.ts` checks the latest release's `latest.json` through `tauri-plugin-updater`. The app uses the updater public key in `src-tauri/tauri.conf.json` to verify signed updates. The user can minimize the download, install the update and relaunch the app.

`parseMarkdown` renders release notes with `marked`, drops raw HTML and images, keeps link text and sanitizes the result with DOMPurify.

## Localization and Theming

- Six locales (`en`, `vi`, `ja`, `zh`, `es`, `ko`) with a header language switcher; every user-facing string resolves through `t()` (rules in [CODING_CONVENTION.md](CODING_CONVENTION.md)).
- Light/dark/system theme via `use-theme.svelte.ts`.
- Both preferences persist to the Tauri store file `settings.json`.
