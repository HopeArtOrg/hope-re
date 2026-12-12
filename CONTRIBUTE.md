# Hope:RE - Contributing Guide

How to set up, develop, test, commit, and release. For architecture see [CODEBASE.md](CODEBASE.md); for code style see [CODING_CONVENTION.md](CODING_CONVENTION.md); for agent roles and ownership see [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md).

## Development Shell

The Nix flake provides Tauri system libraries, Lefthook, Rust 1.100.1, Node.js 26.15.0 and pnpm 12.29.0. On Linux, the shell includes `xz` in its build inputs and adds its library directory to `LD_LIBRARY_PATH`. The minimum Rust version declared in `src-tauri/Cargo.toml` is 1.95. Use the pinned compiler to match CI.

```bash
nix develop          # enter the shell directly
direnv allow         # or load it automatically with direnv
pnpm install --frozen-lockfile
```

`.envrc` loads the flake and any local `.env` file. The first `direnv allow` builds the shell.

## Build / Dev / Lint Commands

```bash
pnpm install              # install frontend dependencies
pnpm dev                  # start Vite dev server (port 3000)
pnpm build                # production build (Vite SSG)
pnpm lint                 # oxlint check
pnpm format               # oxfmt
pnpm format:check         # check formatting without writing files
pnpm check                # Svelte checks and TypeScript 7 config checks
pnpm check:watch          # watch Svelte checks only
pnpm tauri dev             # full desktop app dev (Rust + frontend)
pnpm tauri build           # production desktop build
```

Rust backend (run from `src-tauri/`):

```bash
cargo build               # build Rust backend
cargo check               # type check only
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

### Android ARM64 debug build

To reproduce `android.yml` locally, install the Android SDK and NDK and the `aarch64-linux-android` Rust target. Set `JAVA_HOME` to JDK 21, `ANDROID_HOME` to the SDK directory and `NDK_HOME` to the NDK directory. From the repository root, run the following commands.

```bash
pnpm install --frozen-lockfile
pnpm tauri android build --debug --apk --target aarch64
```

Look for one APK under `src-tauri/gen/android/app/build/outputs/apk/*/debug/`. CI checks archive integrity and the ARM64 library. Test startup on a device or emulator separately.

## Testing

Vitest covers the frontend and Cargo covers the Rust backend. The test layout mirrors the tachyon
project: category folders under `tests/` for frontend and `src-tauri/tests/` for Rust.

```bash
pnpm test                  # Vitest run
pnpm i18n:check             # x18n key, placeholder, and usage check
pnpm test:watch            # Vitest watch
pnpm test:coverage         # Vitest with v8 coverage
cargo test --tests         # Rust integration tests, from src-tauri/
```

Write a focused test first and confirm it fails for the expected reason. Implement the smallest change that passes, rerun the test and run the full suite before refactoring.

## Pre-commit Hooks

Lefthook runs the `pre-commit` job from `.lefthook.yml`, which executes `pnpm lint` and `pnpm test`.
Install the hooks with `pnpm install` (the `prepare` script runs `lefthook install --reset-hooks-path`).
Always run `pnpm lint` and `pnpm test` before committing.

## Commit Convention

Angular-style conventional commits. Format: `<type>(<scope>): <subject>`

Types: `feat`, `fix`, `perf` (appear in changelog), `build`, `ci`, `docs`, `style`, `refactor`, `test`.
Subject: imperative present tense, no capital first letter, no trailing period.
Example: `feat(protection): add nightshade intensity control`

## CI/CD

Full pipeline reference: [CI_CD_PIPELINE.md](CI_CD_PIPELINE.md).

- Pull requests into `main` and pushes to `main` run separate lint and test workflows for TypeScript and Rust according to the changed paths. Editing `src-tauri/tauri.conf.json` also triggers `ts-test.yml` to check the Tauri content security policy.
- `android.yml` checks the ARM64 debug APK on changes to the Android project, Tauri configuration and selected Rust inputs. See the [Android path filters](CI_CD_PIPELINE.md#android-debug-build).
- Pushing a `v*` tag starts `publish.yml`. After `validate-release` succeeds, the four desktop builds publish bundles and the updater manifest. Model upload waits for all four builds to succeed.

## Cutting a Release

Use a stable semantic version tag of the form `vMAJOR.MINOR.PATCH`. The `validate-release` job rejects leading zeros in multi-digit components, prerelease suffixes and build metadata.

1. Bump the version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
   (local `hope-ad` package), and `src-tauri/tauri.conf.json`. The job blocks publication unless all four match the tag without its leading `v`.
2. Add a nonempty `## [x.y.z]` section to `CHANGELOG.md`. The workflow extracts the release notes
   from it (tag `v2.5.0` maps to section `## [2.5.0]`). Check this manually because missing notes produce a generic release body.
3. Merge through an assigned and labeled pull request. Confirm all four lint and test workflows and the Android debug build passed on the exact merged `main` commit. Check the release notes, signing secrets and availability of all three Git LFS objects.
4. As the authorized releaser, check that the version tag is unused locally and remotely. Create a signed annotated tag on the verified commit. Replace `vX.Y.Z` with the release tag and set `COMMIT_SHA` to the verified commit.

```bash
git tag -s vX.Y.Z "${COMMIT_SHA:?}" -m "Hope vX.Y.Z"
git verify-tag vX.Y.Z
git rev-parse 'vX.Y.Z^{commit}'
```

5. Confirm the trusted signing fingerprint and commit SHA before running `git push origin refs/tags/vX.Y.Z`. Verify the tag on GitHub.
6. Check the four desktop builds and the download URLs in `latest.json`. Verify updater signatures with the app's public key and compare all three model sizes and SHA-256 hashes with their tagged Git LFS pointers. Smoke-test an upgrade from the previous release. Recover partial uploads on the same commit without moving the tag.
