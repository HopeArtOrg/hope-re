# Hope:RE - CI/CD Pipeline

Reference for the GitHub Actions pipelines: what runs, when, and what they produce. For the step-by-step release procedure see [CONTRIBUTE.md](CONTRIBUTE.md); for what the released app does at runtime see [CORE_FUNCTION.md](CORE_FUNCTION.md).

## Pull Requests and Pushes

Five workflows run on pull requests targeting `main` and pushes to `main`. Each filters changed paths independently. Rust jobs watch `src-tauri/**`, and frontend jobs watch `src/**`, `tests/**`, package files and selected configuration. Each also watches its own workflow file. Changes to `src-tauri/tauri.conf.json` trigger both Rust jobs, `android.yml` and `ts-test.yml`, which runs the content security policy tests in `tests/unit-test/tauri-config.test.ts`. Changes confined to root Markdown files skip these jobs.

The frontend jobs install Node.js 26.15.0 and pnpm 12.29.0, then run `pnpm install --frozen-lockfile`. Rust jobs use Rust 1.100.1 and run the Cargo commands in `src-tauri/`.

| Workflow        | Scope                                 | Commands                                                               |
| --------------- | ------------------------------------- | ---------------------------------------------------------------------- |
| `ts-lint.yml`   | TypeScript, Svelte, config, and tests | `pnpm lint`, `pnpm format:check`, `pnpm i18n:check`                    |
| `ts-test.yml`   | Frontend behavior                     | `pnpm check`, `pnpm test:coverage`, coverage artifact                  |
| `rust-lint.yml` | Rust sources and tests                | `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` |
| `rust-test.yml` | Rust behavior                         | `cargo test --tests`                                                   |
| `android.yml`   | ARM64 debug APK                       | `pnpm tauri android build --debug --apk --target aarch64`              |

### Android debug build

`.github/workflows/android.yml` watches its own file and the following paths under `src-tauri/` for both events.

- `gen/android/**` except `gen/android/app/src/main/assets/**`
- `tauri.conf.json`, `tauri.android.conf.json`, `build.rs`, `Cargo.toml` and `Cargo.lock`
- `src/onnx_integration/model_downloader.rs` and `src/onnx_integration/model_tls.rs`

The Ubuntu 24.04 runner uses the same Node.js, pnpm and Rust versions as the other jobs. It installs the `aarch64-linux-android` target, runs `pnpm install --frozen-lockfile`, selects JDK 21 and sets `NDK_HOME` from `ANDROID_NDK_HOME`.

The job expects exactly one debug APK, tests its archive with `unzip -tq` and checks for `lib/arm64-v8a/libhope_remake_lib.so`. It stops after package verification. Device testing and APK distribution are separate steps outside this workflow.

## Release Pipeline (`publish.yml`)

Pushing a tag matching `v*` starts the workflow. Before pushing, verify the tag signature, commit checks and release notes using the [release checklist](CONTRIBUTE.md#cutting-a-release).

### Job: `validate-release`

This read-only job accepts only stable tags of the form `vMAJOR.MINOR.PATCH`. Each component must be zero or a positive integer without leading zeros. The gate rejects prerelease suffixes and build metadata.

The version after the `v` must match all four application versions in `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and the local `hope-ad` entry in `src-tauri/Cargo.lock`. A failure blocks the entire build matrix and model upload. On success, the job passes the validated tag to `publish-tauri`.

### Job: `publish-tauri`

The matrix publishes a non-draft release, so installers can appear before the models.

| Runner                | Target                 |
| --------------------- | ---------------------- |
| `macos-latest`        | `aarch64-apple-darwin` |
| `windows-2025-vs2026` | Windows x86_64         |
| `ubuntu-24.04`        | Linux amd64            |
| `ubuntu-24.04-arm`    | Linux arm64            |

Each matrix leg:

1. Checkout, Node.js 26.15.0, pnpm 12.29.0 and Rust 1.100.1 (plus the macOS ARM target). Linux legs install the WebKitGTK/GTK system dependencies.
2. `pnpm install --frozen-lockfile`.
3. Derives the version from the tag (`v2.5.0` becomes `2.5.0`).
4. Extracts the release notes from the matching `## [2.5.0]` section of `CHANGELOG.md` (falls back to a generic body if the section is missing).
5. `tauri-apps/tauri-action` builds the bundles and creates (or updates) the GitHub release named `Hope v2.5.0` on the pushed tag, uploading the installers and signed updater bundles and the `latest.json` manifest (NSIS preferred on Windows).

### Job: `upload-models`

Runs after all `publish-tauri` legs succeed:

1. Checkout with Git LFS and pull the LFS objects.
2. Fail if no ONNX files are found or if a file in `src-models/models/*.onnx` still contains a Git LFS pointer.
3. Run `gh release upload` with `--clobber` to attach the models to the same release. Reruns replace assets with matching names.

For an intentional model change, update the corresponding `MODELS` entry in `src-tauri/src/onnx_integration/model_downloader.rs` before building the release. Copy the byte count from the new Git LFS pointer's `size` field and the digest from `oid sha256:`. From `src-tauri/`, run `cargo test --lib pins_match_lfs_pointers_or_hydrated_models` to check all three entries against pointers or hydrated files. Publish the new models with the matching app version. Replacing an asset with different bytes under an existing tag causes that version's app to reject the download.

The upload job checks for unresolved pointers. It does not count exactly three models or compare SHA-256 digests. Verify all three released files against the tagged Git LFS sizes and SHA-256 object IDs. See [CORE_FUNCTION.md](CORE_FUNCTION.md) for the app's download path.

## Required Secrets

| Secret                               | Used for                                             |
| ------------------------------------ | ---------------------------------------------------- |
| `GITHUB_TOKEN`                       | Creating the release and uploading assets (built in) |
| `TAURI_SIGNING_PRIVATE_KEY`          | Signing the updater artifacts                        |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Unlocking the signing key                            |
