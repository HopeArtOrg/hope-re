# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [2.6.3] - 2026-12-16

### Changed

- Update `@tanstack/svelte-query-devtools` from 6.1.48 to 6.4.10 for development only ([#147](https://github.com/HopeArtOrg/hope-re/pull/147)).

## [2.6.2] - 2026-12-14

### Fixed

- Offer a copy-link control in the update dialog and keep the release URL as selectable text, since the packaged app denies new windows.
- Add regression tests for the install and restart path and for the dialog layout that keeps status and actions visible.
- Close a superseded update handle after the replacement check commits, and close any handle deferred during an active download.
- Show a failed background update check separately from an install failure.
- Clamp long error text so it cannot push the dialog footer out of view.
- Check for a fresh update before retrying a stale update handle.
- Recognise permission denied, disk space, read-only filesystem and cross-device link failures in the error messages.

## [2.6.1] - 2026-12-14

### Fixed

- Show update progress and errors in the dialog at all times, without scrolling.
- Explain update failures in plain language and offer a manual download path.
- Stop reporting a successful install as failed when the automatic restart fails.
- Stop closing a superseded update handle while the dialog still needs it.

## [2.6.0] - 2026-12-13

### Changed

- Limit protection and watermarking to PNG, JPEG and WebP files up to 64 MiB and 16,384 pixels per side. Protection accepts up to 33,554,432 pixels in total and watermarking up to 16,777,216.
- Verify model sizes and SHA-256 hashes before replacing or loading files. Failed downloads leave existing models intact, so you can keep protecting artwork offline with verified local models.
- Run model checks and system information lookups in the background to keep the interface responsive.
- Update Svelte to 5.60.2, Node.js to 26.15.0, pnpm to 12.29.0 and Rust to 1.100.1. Run lint and frontend tests in the pre-commit hook and check the content security policy when the Tauri configuration changes.

### Fixed

- Discard late results when you cancel protection, including during encoding. Wait for the active job to stop before starting another.
- Clear old watermark results when you replace an image. Check that signatures fit the image and contain 1 to 4,096 UTF-8 bytes.
- Keep the System Info dialog title and controls visible while you scroll through details with the keyboard.
- Skip query developer tools when WebKit reports an invalid language tag such as `C` during development.

## [2.5.5] - 2026-12-07

### Added

- Add Spanish (`es`) localization with a full translated dictionary and the native `Español` language option.
- Add Korean (`ko`) localization with a full translated dictionary, the native `한국어` language option, and Gaegu font support with Korean system fallbacks for Hangul.

### Changed

- Extend the x18n JSON locale resources and locale registry to six locales, keeping every dictionary key-synced with `en.json`.
- Document the six-locale workflow, the `src/lib/i18n/` registry and resource layout, and the Korean font fallback across the repository docs.

### Thanks

- Thanks to @PedroFlores199 for the Spanish localization.
- Thanks to the Hope:RE community for reviewing the Korean localization.

## [2.5.4] - 2026-12-07

### Changed

- Update SvelteKit to 3 and adapter-static to 4; project configuration now lives in the `sveltekit(...)` Vite plugin, `$lib` is declared explicitly, and `$app/environment` moved to `$app/env`.
- Update the Windows crate to 0.101 and verify the DXGI/COM GPU detection against the Windows target.
- Expand the README with the SvelteKit 3, Nix/direnv, oxlint/oxfmt, Vitest, x18n, and split CI workflow setup.

### Fixed

- Restore the Windows release build by upgrading ort to rc.15 and using the published CPU prebuilt runtime bundle.
- Remove the xnnpack feature that has no matching rc.15 prebuilt bundle.

## [2.5.3] - 2026-12-07

### Added

- Add x18n with JSON locale resources, a config, and `pnpm i18n:check` in the TypeScript lint workflow.
- Add the reviewed Dependabot dependency batches for the frontend and Rust backend.

### Changed

- Move `en`, `vi`, `ja`, and `zh` from TypeScript modules to JSON resources while keeping the typed `t()` runtime.
- Update Svelte 5.60, Vite 8.4, Tauri 2.13, Lucide 1.87, Tailwind Variants 4, and the testing stack.
- Update sysinfo 0.40, base64 0.23, sha2 0.11, and the backend minor/patch group.

### Fixed

- Adapt the system info collectors to the fallible sysinfo 0.40 constructors.
- Format the sha2 0.11 digest as lowercase hex.
- Use the `LucideIcon` type after the Lucide 1.87 update.
- Build release artifacts with the CPU ONNX Runtime feature set until the ort GPU bundles resolve on the runners.

## [2.5.2] - 2026-12-07

### Added

- Add the oxlint and oxfmt toolchain with Svelte support, anti-slop rules, no-emoji enforcement, and tsgolint type-aware checks.
- Add the Graphify graph-first integration for OpenCode, Codex, Claude Code, and Google Antigravity.
- Add the Orca worktree and orchestration contract with the DeepSeek V4.1 Flash 1017 OpenCode model.
- Add Vitest and Cargo test suites with split lint and test workflows.
- Add the lean flake-parts development shell and direnv support.

### Changed

- Reuse ONNX sessions across protection requests instead of loading the model from disk each time.
- Reuse SPSA direction and tile buffers instead of allocating two tiles per direction per iteration.
- Parallelize fallback noise generation, pixel application, and result blending with Rayon.
- Remove the checked-in VS Code settings.

### Fixed

- Fix the Context7 skill source and remove the remote MCP dependency.
- Fix the Clippy findings that blocked `-D warnings`.
- Keep TypeScript 6.0.3 because svelte-check 4.7.9 does not support TypeScript 7 yet; tsgolint still runs TypeScript 7 semantic analysis for type-aware linting.

## [2.5.1] - 2026-07-25

### Added

- Add `flake.nix` for better DX on Linux.

### Fixed

- Fix typo error in the `models_downloader.rs`, which still use the old version nametag instead of `v2.x.x`.

### Changed

- Add `flake.nix` for future development and fix `src-tauri/src/onnx_integration/model_downloader.rs`'s typo.
- Update version for the `actions/checkout`, `actions/setup-node`, and `tauri-apps/tauri-action` for both `publish.yml`, and `lint.yml`.

## [2.5.0] - 2026-07-15

### Added

- Add CODEBASE.md documenting the architecture, project structure, key dependencies, and the ONNX model pipeline.
- Add CODING_CONVENTION.md documenting the TypeScript, Svelte, i18n, and Rust coding standards.
- Add CONTRIBUTE.md documenting setup commands, testing, pre-commit hooks, the commit convention, CI/CD, and the tag-driven release flow.
- Add CI_CD_PIPELINE.md documenting the lint gate, the tag-driven release build matrix, the model upload job, and required secrets.
- Add CORE_FUNCTION.md documenting the Tauri command surface and the protection, watermarking, model management, update, and system info flows.

### Changed

- Restructure AGENTS.md into a documentation hub that features CODEBASE.md, CODING_CONVENTION.md, and CONTRIBUTE.md alongside the agent skill guides.
- Bump version to 2.5.0 across package.json, Cargo.toml, and tauri.conf.json.

## [2.4.0] - 2026-07-15

### Added

- Add in-app language switching with full UI localization for English, Vietnamese, Japanese, and Chinese.

## [2.3.0] - 2026-07-15

### Security

- Point the updater endpoint at the HopeArtOrg organization so update checks resolve to the correct release manifest.
- Sanitize update release notes with DOMPurify before rendering to prevent HTML/script injection from the update manifest.
- Remove the unused create_ort_session command, which accepted an arbitrary filesystem path from the webview.

### Fixed

- Prefill the extraction seed from the embed step so custom-seed watermark verification round-trips correctly.
- Record the watermark signature length in UTF-8 bytes instead of UTF-16 code units so non-ASCII signatures verify correctly.
- Guard against negative intensity and epsilon values that could panic the protection worker.
- Add a re-entrancy guard to image protection, stop the progress listener before re-registering it, treat user cancellation as a non-error, and clear pending reset timers.
- Keep both tabs mounted so an in-progress protection run survives switching tabs.
- Add connection and read timeouts to model downloads, clean up temporary files on failure, and sweep stale temp files on start.
- Save protected images with the correct file extension (jpeg vs png) based on the encoded output.
- Fix macOS GPU detection parsing and the Android build by adding a cancel_protection stub and splitting the Linux and Android execution-provider configuration.
- Make the theme store a singleton with a single system-theme listener, guard the file-upload race, reset fullscreen zoom on open, sync the window-control state, and add accessible labels to window and dialog controls.

### Changed

- Rename the ResourceDownloadGuard props type to ResourceDownloadGuardProps for consistency with other components.
- Use the logical inset-e-4 utility instead of end-4, and document the Tailwind CSS 4 inset-e-_ and inset-s-_ convention in AGENTS.md.
- Narrow the accepted image MIME types to png, jpeg, and webp, and disable native drag-and-drop so HTML5 drop works across platforms.
- Bump version to 2.3.0 across package.json, Cargo.toml, and tauri.conf.json.

### Removed

- Remove unused UI component families (tabs, badge, switch), dead store members, the VerificationStatus barrel re-export, and the non-functional watermark strength slider.
- Remove the unused @fontsource/be-vietnam-pro dependency.

### Added

- Add the dompurify dependency for update-notes sanitization.

## [2.2.3] - 2026-07-13

### Fixed

- Prevent false positive watermark verification on normal images using a robust character printability ratio check that filters out unwatermarked garbage (mostly null bytes) without modifying the embedded text. This preserves the original length mapping and backward compatibility.
- Fix GitHub Actions workflow self-installer crash by reordering the Node.js setup step before the pnpm installation and pinning the pnpm version to 11.11.0.

### Changed

- Bump version to 2.2.3 across package.json, Cargo.toml, and tauri.conf.json.
- Refactor extract-form.svelte to extract the verification status display into a new VerificationStatus component (located in watermark-tab/) for better separation of concerns.
- Update all component barrel files to use the direct export style.

## [2.2.2] - 2026-07-11

### Fixed

- Resolve result image zoom dialog not triggering on the Cloak Canvas tab when clicking the magnifying glass icon.

### Changed

- Bump version to 2.2.2 across package.json, Cargo.toml, and tauri.conf.json.
- Remove any type from GlazeForm component props and rename the props type definition to GlazeFormProps.

## [2.2.1] - 2026-07-10

### Added

- Integrate the blind watermarking feature in the Rust Tauri backend using the blind_watermark crate.
- Expose embed_watermark and extract_watermark Tauri commands asynchronously to prevent main UI thread freezing.
- Add Svelte Query mutations useEmbedWatermark and useExtractWatermark for watermark processing.
- Implement the Signature Ink settings tab containing embed-form.svelte and extract-form.svelte.
- Add use-watermark-state.svelte.ts global store to synchronize seed keys and lengths between embedder and extractor.
- Create Background.svelte component to encapsulate the drawing doodles and keep the background vibe in sync.

### Changed

- Refactor +page.svelte to implement vertical, overlapping notebook-divider-style tabs on the left.
- Refactor glaze-tab.svelte into glaze-tab.svelte and glaze-form.svelte to separate canvas views from settings controls.
- Bump version to 2.2.1 across package.json, Cargo.toml, and tauri.conf.json.

## [2.1.19] - 2026-06-14

### Changed

- Update dependencies to their latest versions, including Svelte 5.56.3 and Vite 8.0.16.
- Refactor UI components to utilize modern Svelte 5 declaration tags (`{const}`) with `$derived` for improved reactivity and alignment with the latest framework standards.
- Update GitHub Actions `publish` workflow to use the `windows-2025-vs2026` runner to ensure CI/CD stability.
- Bump version to 2.1.19 across package.json, Cargo.toml, and tauri.conf.json.

## [2.1.18] - 2026-05-31

### Changed

- Refactor UI components to remove legacy Svelte `{@const}` syntax in favor of modern Svelte 5 patterns (dot notation and inlining) for improved performance and maintainability.
- Bump version to 2.1.18 across package.json, Cargo.toml, and tauri.conf.json.

## [2.1.17] - 2026-05-22

### Fixed

- Resolved rendering issues on Linux Wayland environments by removing hardcoded `libwebkit2gtk-4.1` versions to prevent DMA-BUF conflicts.

## [2.1.16] - 2026-05-21

### Features

- Add official app logo to the header within a hand-drawn "doodle-blob" frame, featuring subtle hover animations to match the digitized studio aesthetic

### Fixed

- Fix invisible UI elements in dark mode: rendered image action buttons (download, inspect), protection progress dialog, and decorative stickers ("PHEW!", "Heads up!") now have proper contrast and theme-aware backgrounds
- Improve theme consistency across system info dialog and quality preset selectors by adding missing dark mode background variants

### Changed

- Bump version to 2.1.16 across package.json, Cargo.toml, and tauri.conf.json

## [2.1.15] - 2026-05-20

### Features

- Add refined `CatIcon` component to replace the legacy sleeping cat SVG doodle, enhancing the studio aesthetic with higher quality line-art

### Fixed

- Remove developer comments from `+page.svelte` and `download-icon.svelte` for cleaner source code production

## [2.1.14] - 2026-05-20

### Fixed

- Fix error status bar displaying generic error message instead of actual error details when image protection fails
- Make AlgorithmParams validation less strict by warning instead of erroring on very small epsilon values, preventing false rejections of valid low-intensity protection settings
- Improve error reporting by showing actual backend error messages in the UI status bar instead of generic fallback message
- Fix input type mismatch for Glaze and Nightshade ONNX models: cast style_index and target_index from i64 to i32 to match model specification
- Fix STATUS_ACCESS_VIOLATION crash during Glaze/Nightshade inference by using boxed slices for proper tensor data ownership and lifetime management
- Fix use-after-free in ONNX tensor creation by inlining image tensor creation in Glaze/Nightshade model runners to ensure backing data remains valid throughout session.run() execution
- Fix ORT input mapping by using positional inputs instead of named inputs to work with ONNX model tensor ordering
- Fix protection process stuck at 0% on CPU by increasing progress update frequency (every 5 iterations) and reducing SPSA directions from 12 to 4 for faster inference
- Fix backend processing continuing after cancellation by implementing thread-safe `AtomicBool` checks in all protection loops
- Fix missing action buttons (save/inspect) on rendered image by adding required group container class to allow hover visibility
- Fix inability to download artwork while zoomed in by adding download action directly to the fullscreen inspection view
- Add enhanced error logging for ONNX model input/output diagnostics to help troubleshoot tensor mapping issues

### Features

- Add custom hand-sketched `DownloadIcon` component as part of the digitized art studio aesthetic, using a balanced quill design that matches the visual weight of Lucide icons

### Changed

- Re-disable DirectML execution provider on Windows due to persistent `STATUS_ACCESS_VIOLATION` crashes that occur even with minimal graph optimization and sequential execution; fallback to stable CPU/CUDA inference
- Refactor backend protection pipeline into a clean functional style using closures, pipelines, and iterator combinators for better maintainability, performance, and lifetime safety
- Increase SPSA progress reporting frequency for better UI feedback during long-running protection tasks

## [2.1.13] - 2026-05-20

### Changed

- Bump Tauri crate to v2.11.2 and tauri-build to v2.6.2 to match @tauri-apps/api v2.11.0 (resolves version mismatch warning)
- Bump @tailwindcss/vite from 4.2.4 to 4.3.0
- Bump @tanstack/svelte-query and devtools from 6.1.24 to 6.1.29
- Bump @tauri-apps/api from 2.10.1 to 2.11.0
- Bump @tauri-apps/plugin-dialog from 2.7.0 to 2.7.1
- Bump @tauri-apps/plugin-fs from 2.5.0 to 2.5.1
- Bump @tauri-apps/plugin-store from 2.4.2 to 2.4.3
- Bump marked from 18.0.2 to 18.0.3
- Bump tailwindcss from 4.2.4 to 4.3.0
- Bump @antfu/eslint-config from 8.2.0 to 9.0.0
- Bump @lucide/svelte from 1.11.0 to 1.16.0
- Bump @sveltejs/kit from 2.58.0 to 2.60.1
- Bump @sveltejs/vite-plugin-svelte from 7.0.0 to 7.1.2
- Bump @tauri-apps/cli from 2.10.1 to 2.11.2
- Bump bits-ui from 2.18.0 to 2.18.1
- Bump eslint from 10.2.1 to 10.4.0
- Bump lint-staged from 16.4.0 to 17.0.5
- Bump svelte from 5.55.5 to 5.55.8
- Bump svelte-check from 4.4.6 to 4.4.8
- Bump tailwind-merge from 3.5.0 to 3.6.0
- Bump vite from 8.0.10 to 8.0.13
- Enable error-level logging in release builds (Info in debug) for production troubleshooting

### Fixed

- Fix all ESLint errors: add keys to {#each} blocks, replace mutable Date with SvelteDate, disable resolve() check for generic button component
- Fix app crash when applying Glaze or Nightshade protection by correcting ONNX model input tensor data type from i32 to i64 for style and target indices
- Fix CRITICAL: SPSA tile shape mismatch by replacing silent fallback with proper error propagation in spsa_pgd_on_tile
- Fix NaN propagation in edge weight calculations by clamping inverse edge values to [0.5, 1.5]
- Fix download race condition with concurrent model downloads by using UUID-based temporary file naming
- Fix unvalidated float operations by adding AlgorithmParams.validate() for epsilon, alpha_multiplier, and perceptual_weight range checks
- Fix integer overflow in pixel indexing for large images by using checked arithmetic for 4K+ resolution handling
- Fix ownership issue in SPSA tile array construction by cloning data before Array::from_shape_vec

### Security

- Remove path information disclosure: eliminate models_dir from ModelsCheckResult API response
- Add SHA256 integrity verification for downloaded ONNX models to detect corruption or tampering
- Add uuid crate for cryptographic random temporary file naming during model downloads

## [2.1.12] - 2026-04-28

### Changed

- Update GitHub workflow actions to latest versions: `actions/checkout@v6`, `actions/setup-node@v6`, and `pnpm/action-setup@v6`
- Bump version to 2.1.12 across package.json, Cargo.toml, and tauri.conf.json

## [2.1.11] - 2026-04-28

### Features

- **Tactile Studio Environment**: Transform the static UI into a Digitized Art Studio with materials-based textures:
  - Yellow sticky notes for original image panels
  - Blue notebook paper for configuration menus with authentic line patterns and vertical margins
  - Layered canvas sheets with torn bottom edges for rendered results
  - Realistic studio props: Thumbtacks, butterfly clips, pencil, brush, eraser, and a sleeping cat doodle
- **Doodle-ized Controls**: Replace standard UI elements with hand-drawn alternatives:
  - Wobbly "doodle-line" borders and "doodle-blob" shapes for buttons and icons
  - Custom hand-sketched icons: Quill (Save), Looking Glass (Inspect), and Brush (Reminders)
  - Thick, tactile slider tracks and hand-drawn blob thumbs

### Improved

- **Typography Overhaul**:
  - Switch primary font to `Patrick Hand` for a clean, professional hand-written aesthetic
  - Increase base font size to 1.25rem (20px) for significantly better legibility
  - Boost label and title sizes (up to 2xl) and description text (to base) across all menus
- **Accessibility & Contrast**:
  - Increase text contrast by darkening light-mode foregrounds and brightening dark-mode foregrounds
  - Soften background pastel colors to reduce eye strain while maintaining material authenticity
  - Move hardware interface badge (DirectML) to the left to prevent overlap with decorative elements
- **Performance & Responsiveness**:
  - Disable transitions during active slider interaction for immediate, lag-free visual feedback
  - Apply `select-none` and `pointer-events-none` to all decorative elements to ensure they don't interfere with mouse clicks or text selection
- **Header Refinement**: Doodle-ize the application header with a floating feel and hand-drawn border

### Fixed

- Fix Vite internal server error caused by nested `@utility` directives and definition order in Tailwind CSS v4
- Fix standard badges rendering as "code-style" blocks; replaced with tactile hand-drawn blobs
- Fix inconsistent padding and alignment in adjustment menus for better visual balance

### Changed

- Bump version to 2.1.11 across package.json, Cargo.toml, and tauri.conf.json
- Replace `Google Itim` and `Rubik Spray Paint` font experiments with `@fontsource/patrick-hand`

## [2.1.9] - 2026-03-05

### Fixed

- Fix email address typo in CODE_OF_CONDUCT.md missing `.com` domain suffix
- Fix COMMIT_CONVENTION.md referencing "Template Contributing Guidelines" instead of "Contributing Guidelines"

### Changed

- Translate CONTRIBUTING.md from Vietnamese to English and remove CLA section
- Translate SECURITY.md from Vietnamese to English
- Expand PULL_REQUEST_TEMPLATE.md with structured description, type of change checklist, and submission checklist
- Bump `marked` from 17.0.3 to 17.0.4
- Bump `@internationalized/date` from 3.11.0 to 3.12.0
- Bump `@lucide/svelte` from 0.576.0 to 0.577.0
- Bump `@tauri-apps/cli` from 2.10.0 to 2.10.1
- Bump `bits-ui` from 2.16.2 to 2.16.3
- Bump `lint-staged` from 16.3.1 to 16.3.2
- Bump `svelte` from 5.53.6 to 5.53.7
- Bump `svelte-sonner` from 1.0.7 to 1.0.8

## [2.1.8] - 2026-03-05

### Changed

- Add Hope:RE favicon to README for visual brand identity
- Bump version to 2.1.8 across package.json, Cargo.toml, and tauri.conf.json

## [2.1.7] - 2026-03-04

### Fixed

- Fix ONNX model inference running on CPU-only even when GPU acceleration is available because `load_model()` in `model.rs` never called `build_execution_providers()`, while the separate `create_ort_session` test command did; protection pipeline now uses CUDA (NVIDIA), DirectML (Windows), CoreML (macOS/iOS), or XNNPACK (Linux/Android) when available
- Fix `theme.svelte.ts` not following the `use-*.svelte.ts` store naming convention; rename to `use-theme.svelte.ts` and update imports in `+layout.svelte` and `theme-toggle.svelte`

### Changed

- Increase noise algorithm epsilon from `intensity * 0.16` to `intensity * 0.48` and iterations from 250 to 500 for significantly stronger adversarial perturbation
- Increase noise `alpha_multiplier` from 3.0 to 5.0 and reduce `perceptual_weight` from 0.4 to 0.15 to allow more aggressive per-step changes
- Increase glaze algorithm epsilon from `intensity * 0.10` to `intensity * 0.36` and iterations from 350 to 600 for stronger style cloaking
- Increase glaze `alpha_multiplier` from 2.5 to 4.5 and reduce `perceptual_weight` from 0.8 to 0.3
- Increase nightshade algorithm epsilon from `intensity * 0.09` to `intensity * 0.32` and iterations from 500 to 750 for stronger data poisoning
- Increase nightshade `alpha_multiplier` from 3.0 to 5.0 and reduce `perceptual_weight` from 1.2 to 0.4
- Increase `SPSA_DIRECTIONS_PER_ITER` from 8 to 12 for higher-quality gradient estimates producing stronger perturbations
- Raise edge weight map floor from 0.3 to 0.5 so flat/smooth image areas receive more perturbation instead of concentrating only on edges
- Widen intensity slider range from 1-25 (max 0.25) to 1-50 (max 0.50) and update default from 50 to 30
- Update intensity level thresholds from Low (<0.09) / Medium (<0.17) / High to Low (<0.15) / Medium (<0.35) / High
- Update render quality time estimates to reflect increased iteration counts: Faster ~2-5 mins, Fast ~10-25 mins, Default ~20-50 mins, Slower ~40-90 mins, Slowest ~60-150 mins
- Fix README incorrectly describing TanStack Query as managing "server state" when the app is fully static and client-side with no backend server; all query operations invoke local Tauri commands via IPC
- Add tribute to the original Hope app (version 1) in README with links to `HopeADeff/Hope` and `HopeArtOrg/hope-archive`

## [2.1.6] - 2026-03-03

### Fixed

- Fix macOS DMG builds failing Gatekeeper privacy checks by adding ad-hoc code signing (`signingIdentity: "-"`) to `bundle.macOS` in Tauri config, allowing the app to pass macOS security validation without a paid Apple Developer certificate
- Fix spurious `nul` file created in the project root on Windows when Tauri redirects output to the `NUL` device during builds; delete the file and add `nul` to `.gitignore`

### Changed

- Bump `@tanstack/svelte-query` from 6.0.18 to 6.1.0
- Bump `@lucide/svelte` from 0.575.0 to 0.576.0
- Bump `@sveltejs/kit` from 2.53.2 to 2.53.4
- Bump `lint-staged` from 16.2.7 to 16.3.1
- Bump `svelte` from 5.53.5 to 5.53.6
- Bump `svelte-check` from 4.4.3 to 4.4.4

## [2.1.5] - 2026-03-01

### Fixed

- Fix minimized dock never rendering in the DOM because `useModelDownload()` declared all `$state` variables (`isDownloading`, `modelProgress`, `minimized`, etc.) inside the function body, making each caller get completely independent state; when `ResourceDownloadGuard` set `minimized = true`, the `MinimizedDock` instance still had `minimized = false`
- Move model download shared state (`isDownloading`, `currentModelIndex`, `modelProgress`, `error`, `minimized`) to module scope so all consumers share the same singleton state, matching the pattern already used by `useUpdater()`
- Fix updater `dismiss()` not closing the dialog when a download/install is active, leaving both the dialog overlay and the minimized dock competing for attention

## [2.1.4] - 2026-03-01

### Fixed

- Fix minimized dock pill buttons invisible against page background due to `bg-background/95` blending into the page and `border-border/40` having near-zero effective opacity in dark mode
- Replace near-transparent dock styling with opaque `bg-card` background, full `border-border`, and `ring-1 ring-border/50` outer ring for clear visibility in both light and dark themes
- Increase icon container background from `bg-primary/10` to `bg-primary/15` for stronger icon presence

### Changed

- Replace `Minimize2Icon` (diagonal shrink arrow) with `MinusIcon` (standard window minimize dash) in model download and updater dialogs for a more recognizable minimize affordance

## [2.1.3] - 2026-03-01

### Fixed

- Fix window drag, maximize, and close buttons blocked by dialog overlays on Windows because the `fixed inset-0 z-50` overlay covered the custom titlebar drag region
- Fix model download dialog being completely unclosable and blocking the entire app with no way to interact with the titlebar while downloading
- Fix minimized dock positioned at bottom-left where it was not discoverable, move to bottom-right
- Fix minimize button placed on left side of dialogs inconsistent with close button position, move to top-right
- Fix invalid `inset-s-4` class on updater dialog minimize button
- Replace deprecated Tailwind v3 classes with v4 idioms: `outline-none` to `outline-hidden`, arbitrary centering values to fraction utilities, `ring-offset` pattern to `focus-visible:ring` pattern

### Features

- Add retractable dialog system for model downloader and updater dialogs with minimize button that collapses active background tasks into floating dock icons at bottom-right
- Add minimized dock component showing real-time download/update progress with animated activity indicators and click-to-restore behavior
- Add minimize-on-escape support for model download dialog when download is in progress

### Changed

- Set `data-platform="windows"` on document root to enable platform-specific CSS for dialog overlay offset below the 30px custom titlebar
- Update updater dialog dismiss behavior to auto-minimize instead of closing when download or install is active
- Update updater dialog to hide close button and show minimize button during active download/install
- Update model download store with `minimized`, `needsDialog`, `dialogOpen`, `minimize()`, and `restore()` for retractable dialog support
- Update updater store with `minimized`, `isActive`, `minimize()`, and `restore()` for retractable dialog support
- Replace `MinimizeIcon` with `Minimize2Icon` for clearer minimize affordance in both dialogs
- Remove redundant minimize button from updater dialog footer, consolidate to top-right icon only

## [2.1.1] - 2026-03-01

### Fixed

- Fix updater dialog unscrollable in window and window-fullscreen modes when release notes exceed viewport height, making the update button unreachable
- Fix release notes rendered as plain text instead of parsed markdown, losing all formatting from GitHub release bodies

### Performance

- Eliminate per-direction `Array4` heap allocations in SPSA hot loop by pre-allocating plus/minus tile buffers and writing directly via `as_slice_mut` + `copy_from_slice`
- Increase `SPSA_DIRECTIONS_PER_ITER` from 4 to 8 for higher-quality gradient estimation producing stronger adversarial perturbations
- Lower SPSA momentum beta from 0.9 to 0.85 for faster adaptation in short iteration runs
- Reduce perceptual weight for noise (0.5 to 0.4) and nightshade (1.5 to 1.2) to allow stronger perturbation magnitude relative to perceptual constraint

### Changed

- Add `marked` runtime markdown parser for rendering GitHub release notes as formatted HTML in the updater dialog
- Add scrollable release notes area with `max-h-[85vh]` viewport constraint and `overflow-y-auto` so dialog content never exceeds screen bounds
- Add scoped CSS for rendered markdown (headings, lists, code blocks, links, blockquotes) consistent with app design tokens
- Increase noise algorithm epsilon from 0.06 to 0.08 and iterations from 200 to 250 for stronger concept confusion
- Increase noise alpha_multiplier from 2.5 to 3.0 for more aggressive per-step perturbation
- Increase glaze algorithm epsilon from 0.035 to 0.05 and iterations from 300 to 350 for more effective style cloaking
- Increase glaze alpha_multiplier from 2.0 to 2.5 and reduce perceptual_weight from 1.0 to 0.8 for stronger perturbation
- Increase nightshade algorithm epsilon from 0.03 to 0.045 and alpha_multiplier from 2.5 to 3.0 for stronger data poisoning
- Enhance fallback noise with multi-scale frequency-domain patterns (3 octaves + sinusoidal wave) instead of single-scale block noise for better AI confusion
- Reduce fallback noise step decay from 0.5 to 0.3 for sustained perturbation strength across iterations

## [2.1.0] - 2026-03-01

### Fixed

- Fix version numbering scheme so auto-updater correctly detects new releases for users on v2.0.77 and earlier (semver: 2.0.77 > 2.0.8, so those users could never update)

### Performance

- Replace `System::new_all()` + `refresh_all()` with targeted `System::new()` + `refresh_cpu_all()` in CPU info gathering, avoiding unnecessary disk/memory/network enumeration
- Replace `System::new_all()` + `refresh_all()` with targeted `System::new()` + `refresh_memory()` in memory info gathering for the same reason
- Enable ONNX Runtime `GraphOptimizationLevel::Level3` for maximum model graph optimization during session creation
- Reduce perceptual loss computation from two separate accumulator loops to a single `(diff_plus^2 - diff_minus^2)` difference accumulator, halving per-element work
- Replace division-by-3 in edge weight grayscale conversion with multiplication by `1.0 / 3.0` for faster FP math
- Use iterator-based `fold` for min/max edge weight computation instead of manual branching loop
- Pre-compute row offsets in edge weight Sobel filter to eliminate repeated `y * w` multiplications
- Reduce SPSA progress event emission frequency from every 10 to every 20 iterations to lower IPC overhead
- Replace `Vec::clone()` with `Vec::to_vec()` for SPSA plus/minus tile construction to clarify intent

### Features

- Add app version display to system info dialog, showing current version from `CARGO_PKG_VERSION` alongside platform, CPU, GPU, memory, and storage details

### Changed

- Align noise algorithm parameters to exact training values: epsilon=0.06, iterations=200, alpha_multiplier=2.5, perceptual_weight=0.5
- Align glaze algorithm parameters to exact training values: epsilon=0.035, iterations=300, alpha_multiplier=2.0, perceptual_weight=1.0
- Align nightshade algorithm parameters to exact training values: epsilon=0.03, iterations=500, alpha_multiplier=2.5, perceptual_weight=1.5
- Restore SPSA decay exponents to standard values (gamma=0.101, alpha=0.602) matching optimization literature
- Restore SPSA momentum beta to 0.9 and perturbation probe size (`ck_initial`) to `epsilon * 0.1` for stable convergence

## [2.0.77] - 2026-02-28

### Performance

- Pre-allocate SPSA buffers (`direction`, `plus_data`, `minus_data`, `grad_estimate`) once outside the iteration loop instead of allocating 150,528-element vectors every iteration
- Add momentum (beta=0.9) to SPSA gradient descent for faster convergence with fewer iterations, replacing raw sign-based PGD
- Eliminate f32-to-u8-to-f32 roundtrip in tile blending by reading protected tile values directly from the Array4 instead of converting through `tile_to_pixels` intermediate buffer
- Skip bilinear interpolation in tile blending when tile dimensions match TILE_SIZE (224x224), avoiding unnecessary per-pixel math for full-size tiles
- Simplify SPSA edge weight expansion from triple-expand `[ew, ew, ew]` + flatten pattern to direct per-channel assignment, eliminating intermediate `Vec<[f32; 3]>` allocation
- Extract shared `create_image_tensor()` helper in algorithms module to deduplicate tensor creation across noise, glaze, and nightshade model runners
- Pre-allocate base64 encoding output buffer with estimated capacity based on pixel count and quality setting
- Increase `alpha_multiplier` from 2.5 to 3.5 (noise, nightshade) and 2.0 to 3.0 (glaze) for stronger per-iteration perturbation impact
- Simplify SPSA gradient computation from `diff / (2.0 * ck * direction[i])` to `diff_over_2ck * direction[i]` by factoring out the constant divisor

### Features

- Add manual update check button to header alongside system info and theme toggle
- Show toast notification when manually checking for updates and already on latest version

### Changed

- Redesign update dialog to match Zen aesthetic with `CircleArrowUpIcon`, version subtitle, "What's new" label, monospace progress percentage, and cleaner button labels
- Convert `useUpdater()` composable from per-instance state to module-level singleton so header button and dialog share update lifecycle state
- Add `dialogOpen` and `openDialog()` to updater composable for manual dialog trigger support
- Move `seeded_rand` function from `spsa.rs` to `encoding.rs` where it is actually used, removing dead export from SPSA module
- Inline `load_session_cpu_only` into `load_model` in model.rs, removing unnecessary private function indirection
- Remove unused `tile_to_pixels` function and `Rgba` import from preprocessing module
- Group tile blend parameters into `TileRegion` struct to satisfy clippy `too_many_arguments` lint

## [2.0.76] - 2026-02-28

### Fixed

- Fix `STATUS_ACCESS_VIOLATION` crash during ONNX model inference caused by DirectML execution provider failing to handle jax2onnx-exported ops, segfaulting on partial node assignment
- Fix ONNX input name mismatch where jax2onnx auto-generated names (`in_0`, `in_1`) did not match hardcoded names (`input`, `style_index`, `target_index`) by switching to positional `ort::inputs!` macro arguments
- Fix `TensorRef` (borrowed) and `Tensor` (owned) mixed ownership in `ort::inputs!` macro causing undefined memory access with GPU execution providers
- Fix ndarray version mismatch between project (`ndarray 0.16`) and `ort` crate (`ndarray 0.17`) by constructing tensors via `(shape, Box<[T]>)` tuple form instead of passing `Array4` directly
- Fix nightshade algorithm stuck at 0% progress due to CPU inference being ~100x slower than GPU, making SPSA loop take 10-40 minutes per tile before any progress event emitted

### Changed

- Load ONNX models with CPU-only execution provider instead of DirectML/CUDA to prevent segfaults from unsupported GPU ops
- Reduce `SPSA_DIRECTIONS_PER_ITER` from 16 to 4 for feasible CPU inference times while maintaining gradient estimation quality
- Reduce noise `max_iterations` from 250 to 50, glaze from 350 to 60, nightshade from 500 to 75 to target ~1-2 minutes per tile on CPU
- Remove unused `array4_to_tensor_ref` function and `TensorRef` import from preprocessing module
- Add `rename_model_inputs()` function to ONNX export notebook to rename jax2onnx auto-generated input names to proper names for future model exports

## [2.0.75] - 2026-02-28

### Fixed

- Refactored `spsa_pgd_on_tile` function to reduce parameters from 9 to 7 by grouping progress-related parameters into a new `TileProgress` struct
- Fixed incorrect newline styles in Rust source files using `cargo fmt`

## [2.0.7] - 2026-02-28

### Features

- Add Tauri updater plugin for automatic desktop app updates with signed artifacts
- Add update dialog that checks for new versions on launch with download progress and one-click install
- Add `useUpdater()` composable for update check, download, install, and dismiss lifecycle
- Add `tauri-plugin-process` for app restart after update installation

### Performance

- Add perceptual loss term to SPSA gradient estimation matching Python `combined_loss()` pattern with `mean(diff^2 * (1.5 - edge_weight)) * perceptual_weight * 100` scaling
- Add edge-weighted gradient application before sign operation to concentrate perturbations in textured areas where they are less visible to humans
- Replace LCG-based `seeded_rand` with Xoshiro128++ PRNG for statistically independent Rademacher random directions in SPSA
- Add bilinear interpolation in tile-to-image blending replacing nearest-neighbor sampling to eliminate blocky artifacts on edge tiles
- Increase noise epsilon from 0.06 to 0.08 and iterations from 200 to 250 for stronger AI disruption
- Increase glaze epsilon from 0.035 to 0.05 and iterations from 300 to 350 for more effective style cloaking
- Increase nightshade epsilon from 0.03 to 0.045 for stronger data poisoning perturbations
- Fix noise and nightshade alpha_multiplier from 2.0 to 2.5 matching actual Python training code

### Bug Fixes

- Fix `compute_edge_weight_map()` never being called despite existing in preprocessing, leaving edge-aware perturbation weighting completely inactive
- Fix ONNX inference errors silently treated as `0.0` loss corrupting gradient estimates; add consecutive failure counter with 5-failure abort threshold
- Fix gradient averaging dividing by total directions instead of only successful directions, under-weighting gradients when some ONNX inferences fail
- Fix GELU activation mismatch in ONNX export notebook using `jax.nn.gelu(x, approximate=True)` instead of `nn.gelu(x)` matching training notebooks
- Fix ONNX models not bundled in desktop production builds because `resources` array in `tauri.conf.json` was empty, causing silent fallback to basic random noise instead of CLIP-guided adversarial perturbation
- Fix SPSA optimization producing weak perturbations due to low default intensity (20/100, epsilon=0.024) being 40% of training baseline (epsilon=0.06); raise default to 50/100 to match training
- Fix SPSA optimization under-converging due to low default render quality (50%) halving iteration count; raise default to 75%

### Changed

- Rotate updater signing keypair and update public key in Tauri config to fix incorrect private key password error during builds
- Add `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` to publish workflow for signing updater artifacts
- Add `updaterJsonPreferNsis` to publish workflow for Windows NSIS installer preference in `latest.json`
- Add `updater:default` and `process:allow-restart` permissions to Tauri capabilities
- Add `createUpdaterArtifacts` to bundle config and updater plugin config with public key and GitHub Releases endpoint
- Add `perceptual_weight` field to `AlgorithmParams` struct with per-algorithm defaults (noise: 0.5, glaze: 1.0, nightshade: 1.5)
- Pass edge weight map from `tiling.rs` through to `spsa_pgd_on_tile()` for per-tile edge-aware optimization
- Bundle ONNX models in desktop builds via `"resources": ["../src-models/models/*.onnx"]` in `tauri.conf.json`
- Raise default intensity slider from 20 to 50 and default render quality from 50 to 75 in `use-protection.svelte.ts`
- Add prominent amber warning banner on the main page when protection completes with fallback (model not loaded)
- Expose `modelUsed` and `resultMessage` from `useProtection()` composable for downstream UI consumption

## [2.0.44] - 2026-02-28

### Bug Fixes

- Fix CUDA inference incorrectly reported as available on systems without NVIDIA GPU by adding `has_nvidia_gpu()` hardware check before `CUDA::default().is_available()`
- Fix `render_quality=0` ("Faster" preset) producing unchanged images because `render_factor` was multiplied into intensity, making effective perturbation zero
- Fix intensity and render quality settings conflated into a single multiplier instead of independently controlling perturbation strength and iteration count
- Fix `render_quality` clamp range from `1..100` to `0..100` to accept the "Faster" preset value of 0
- Fix fallback protection silently returning success with no log output in release builds by removing `cfg!(debug_assertions)` guard from `log::warn!` calls
- Fix Android build failing for x86/x86_64 emulator targets by moving `ort` dependency from global `[dependencies]` to target-specific sections that exclude unsupported architectures
- Fix protection progress stuck at 90% because frontend used fake `setInterval` simulation instead of real backend progress events
- Fix all buttons rendering as circles/pills by changing `rounded-full` to `rounded-lg` in the `buttonVariants` base class
- Fix rendered image overlay buttons (download/fullscreen) using explicit `rounded-full` override instead of `rounded-lg`
- Fix dialog close button using `rounded-xs` instead of `rounded-lg` for consistent corner radius
- Fix stale protected image from previous render visible when starting a new protection run by calling `mutation.reset()` before each new run

### Changed

- Rewrite `apply_fallback_noise()` from single-pass random noise to multi-iteration algorithm with varying block scales, decreasing step sizes, and accumulated perturbations clamped to epsilon bounds
- Add `model_used` field to `ProtectionResult` so frontend can distinguish real ONNX model protection from fallback noise
- Show warning toast "Image protected with basic fallback. Download AI models for stronger protection." when fallback is used instead of misleading success message
- Add `onnx_stubs` module with stub Tauri commands for unsupported Android architectures (x86, x86_64) to allow compilation without ONNX Runtime
- Gate `onnx_integration` module behind `cfg` to exclude unsupported Android targets
- Replace fake frontend progress simulation with real `protection-progress` Tauri events emitted from Rust backend during tile processing and SPSA iterations
- Add `ProtectionProgress` struct with stage, tile/iteration counts, and percentage for granular progress reporting
- Pass `AppHandle` through `apply_model_protection` and `spsa_pgd_on_tile` to enable event emission
- Update frontend `useProtection()` to use `listen()` for `protection-progress` events instead of `setInterval`
- Update render quality time estimates to realistic ranges based on actual iteration counts (e.g., "~1-2 mins" for Faster, "~10-30 mins" for Default)
- Remove fake "Estimated time remaining" formula from progress component
- Update rendered image overlay button backgrounds from `bg-background/60` to `bg-muted/60` for subtler Zen aesthetic
- Rename "Cancel" button to "Clear" with `RotateCcwIcon` when not processing; keep "Cancel" with `XIcon` during active protection

## [2.0.42] - 2026-02-28

### Bug Fixes

- Drop `x86_64-apple-darwin` (Intel Mac) build target since `ort-sys@2.0.0-rc.11` no longer provides prebuilt ONNX Runtime binaries for that platform

## [2.0.41] - 2026-02-28

### Bug Fixes

- Fix CoreML `with_subgraphs()` call to pass explicit `bool` argument required by ort v2.0.0-rc.11 API, fixing macOS and iOS builds
- Replace `native-tls` with `rustls` across all TLS-dependent crates to fix Android cross-compilation failing on missing OpenSSL
- Fix Android build failing with `ort-sys` unable to find prebuilt ONNX Runtime binaries for `x86_64-linux-android` with CUDA feature set
- Fix Android build failing for x86/x86_64 emulator targets where no ONNX Runtime prebuilt binaries exist

### Changed

- Switch `reqwest` from default features to explicit feature set with `rustls-tls` instead of `default-tls`
- Switch `ort` TLS feature from `tls-native` to `tls-rustls` for pure-Rust TLS support
- Split `ort` execution provider features into platform-conditional dependencies (CUDA + DirectML on Windows, CUDA + XNNPACK on Linux, CoreML on macOS/iOS, XNNPACK on Android)
- Restrict Android build targets to `aarch64` (ARM64) only, since ONNX Runtime has no prebuilt binaries for x86/x86_64 Android

## [2.0.4] - 2026-02-27

### Features

- Wire up real ONNX model inference for image protection using SPSA gradient estimation and PGD adversarial perturbation
- Process images via overlapping 224x224 tiles with feathered blending for seamless full-resolution output
- Pass style_index and target_index tensors to Glaze and Nightshade models respectively
- Map render_quality to PGD iteration count and intensity to perturbation epsilon for user-controllable protection strength
- Graceful fallback to simple noise when ONNX models are unavailable or fail to load
- Resolve bundled ONNX model paths via Tauri AppHandle resource directory
- Add `useProtectImage()` TanStack Svelte Query mutation for image protection invocations
- Add `buildProtectionSettings()` helper to construct protection settings from UI state
- Add `useImage()` composable for image upload (FileReader), download (Tauri dialog + fs), and fullscreen state
- Add `useProtection()` composable for protection settings state, progress simulation, and mutation execution
- Add iOS and Android GPU detection in system_info module
- Add `tauri-plugin-dialog` and `tauri-plugin-fs` plugins with Tauri capability permissions for save dialog and file writing
- Register `protect_image` Tauri command in invoke handler
- Add platform-specific ONNX Runtime execution providers (ort crate):
  - Windows x64: CUDA + DirectML
  - macOS x64/ARM64: CoreML
  - iOS: CoreML
  - Linux x64/ARM64: CUDA + XNNPACK
  - Android: XNNPACK
- Add automatic ONNX model download on first launch from GitHub Releases with streaming progress
- Add `check_models_status` and `download_model` Tauri commands for model lifecycle management
- Add `ResourceDownloadGuard` dialog component that blocks app usage until all models are downloaded
- Add `useModelDownload()` composable for sequential model download orchestration with Tauri event listening
- Add `useModelsStatus()` and `useDownloadModel()` TanStack Query hooks for model download state

### Bug Fixes

- Fix `protect_image` command not performing real image processing (was using placeholder seeded noise instead of ONNX model inference)
- Fix duplicate `build_execution_providers_internal()` dead code in protection.rs by reusing `build_execution_providers()` from capabilities.rs
- Fix glaze style mapping to match frontend values (abstract, impressionist, cubist, sketch, watercolor)
- Fix nightshade target mapping to match frontend values (dog, cat, car, landscape, person, building, food, abstract)
- Fix missing iOS and Android branches in gpu.rs `detect_gpu()` cfg dispatch
- Fix badge border-radius from rounded-full to rounded-lg for consistent Zen aesthetic
- Fix image placeholder icon containers border-radius (rounded-2xl to rounded-lg) and spacing
- Filter inference capabilities to only return execution providers where `is_available()` is true
- Remove `available` and `registered` fields from `ExecutionProviderInfo` since all listed providers are available

### Changed

- Refactor +page.svelte from 333 lines to 166 lines by extracting logic into composable files
- Move image upload, download, and fullscreen logic to `use-image.svelte.ts` composable
- Move protection settings state, progress simulation, and execution to `use-protection.svelte.ts` composable
- Convert `protectImage()` from direct async invoke to TanStack `createMutation` wrapper
- Update `protect_image` Tauri command signature to accept `AppHandle` for resource path resolution
- Update primary font from Montserrat to Be Vietnam Pro for cleaner Zen-like aesthetic
- Add JetBrains Mono Variable font for numeric displays (intensity, output quality, progress)
- Update foreground color to charcoal black (#2D2D2D / oklch(0.18 0 95)) for light mode with dark mode responsiveness
- Derive `isProcessing` from `mutation.isPending` and `resultImage` from `mutation.data` instead of duplicating in `$state`
- Remove ONNX model bundling from `tauri.conf.json` (models now downloaded at runtime)
- Refactor `protection.rs` (697 lines) into `protection/` module directory with focused files: types, model loading, preprocessing, algorithms, SPSA optimization, tiling, and encoding

## [2.0.3] - 2026-02-26

### Bug Fixes

- Fix publish.yml workflow and styling corrections
- Update npm packages to latest versions ([#50](https://github.com/HopeArtOrg/hope-re/pull/50))

### Changed

- Bump version from 2.0.2-alpha to 2.0.3 stable release across package.json, Cargo.toml, and tauri.conf.json

## [2.0.2-alpha] - 2026-02-26

### Features

- UI overhaul with new file drop zone component, glaze style select, and nightshade target select ([#47](https://github.com/HopeArtOrg/hope-re/pull/47))
- ONNX model export notebook (`5_export_onnx.ipynb`) and runtime integration ([#37](https://github.com/HopeArtOrg/hope-re/pull/37))
- ONNX YAML uploading scripts for CI/CD pipeline ([#39](https://github.com/HopeArtOrg/hope-re/pull/39))

### Bug Fixes

- Publish script corrections and version bump ([#48](https://github.com/HopeArtOrg/hope-re/pull/48))
- Build errors on macOS and Linux platforms ([#45](https://github.com/HopeArtOrg/hope-re/pull/45))
- Tauri build script version mismatch ([#44](https://github.com/HopeArtOrg/hope-re/pull/44))
- Publishing branch error in CI workflow ([#43](https://github.com/HopeArtOrg/hope-re/pull/43))
- Publishing scripts for release pipeline ([#42](https://github.com/HopeArtOrg/hope-re/pull/42))
- Upload scripts for artifact distribution ([#40](https://github.com/HopeArtOrg/hope-re/pull/40))

### Changed

- Updated theme toggle, system info dialog, and base image placeholder UI ([#47](https://github.com/HopeArtOrg/hope-re/pull/47))
- Reworked app.css color scheme with oklch values ([#47](https://github.com/HopeArtOrg/hope-re/pull/47))
- Removed input-prompt, target-description-input, and target-style-select components in favor of algorithm-specific selects ([#47](https://github.com/HopeArtOrg/hope-re/pull/47))
- Updated dependency versions (SvelteKit, Svelte, ESLint, bits-ui, tailwindcss) ([#42](https://github.com/HopeArtOrg/hope-re/pull/42))

## [2.0.1-alpha] - 2025-12-24

### Features

- Main application UI with image placeholders, fullscreen dialog, adjustments menu, protection progress panel, algorithm/style/quality selectors, and intensity slider ([#16](https://github.com/HopeArtOrg/hope-re/pull/16))
- Application header with theme toggle and system info dialog ([#14](https://github.com/HopeArtOrg/hope-re/pull/14))
- Custom window titlebar for desktop platforms ([#9](https://github.com/HopeArtOrg/hope-re/pull/9))
- Tailwind CSS v4 and shadcn-svelte component library integration ([#8](https://github.com/HopeArtOrg/hope-re/pull/8))
- Tauri v2 desktop app shell with Rust backend ([#7](https://github.com/HopeArtOrg/hope-re/pull/7))
- ESLint, Husky, and lint-staged for code quality and pre-commit hooks ([#5](https://github.com/HopeArtOrg/hope-re/pull/5))
- GitHub contribution rules and MIT LICENSE ([#6](https://github.com/HopeArtOrg/hope-re/pull/6))
- Cache and state management with TanStack Svelte Query, replacing local Svelte stores ([#23](https://github.com/HopeArtOrg/hope-re/pull/23))
- ML notebook: initial Colab notebook for model development ([#25](https://github.com/HopeArtOrg/hope-re/pull/25))
- ML notebook: CLIP-to-JAX model conversion ([#27](https://github.com/HopeArtOrg/hope-re/pull/27))
- ML notebook: noise algorithm implementation ([#29](https://github.com/HopeArtOrg/hope-re/pull/29))
- ML notebook: Glaze protection algorithm ([#31](https://github.com/HopeArtOrg/hope-re/pull/31))
- ML notebook: Nightshade data poisoning algorithm ([#34](https://github.com/HopeArtOrg/hope-re/pull/34))

### Bug Fixes

- Custom window titlebar rendering on non-Windows platforms ([#12](https://github.com/HopeArtOrg/hope-re/pull/12))
- Intensity slider UI and types integrity ([#19](https://github.com/HopeArtOrg/hope-re/pull/19))
- Unnecessary comments and formatting in +page.svelte
- Naming inconsistencies in project configuration ([#32](https://github.com/HopeArtOrg/hope-re/pull/32))

### Refactoring

- Separate types into dedicated files and fix slider UI color ([#18](https://github.com/HopeArtOrg/hope-re/pull/18))
- Clearer type definitions across components ([#21](https://github.com/HopeArtOrg/hope-re/pull/21))

### Security

- Update SvelteKit and Svelte packages to avoid CVE from older versions ([#20](https://github.com/HopeArtOrg/hope-re/pull/20))
