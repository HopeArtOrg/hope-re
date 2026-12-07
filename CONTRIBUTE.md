# Hope:RE - Contributing Guide

How to set up, develop, test, commit, and release. For architecture see [CODEBASE.md](CODEBASE.md); for code style see [CODING_CONVENTION.md](CODING_CONVENTION.md); for agent roles and ownership see [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md).

## Development Shell

The repository ships a Nix flake with the Tauri system libraries and the Rust, Node, pnpm, and Lefthook toolchain.

```bash
nix develop          # enter the shell directly
direnv allow         # or load it automatically with direnv
pnpm install         # install frontend dependencies
```

`.envrc` loads the flake and any local `.env` file. The first `direnv allow` builds the shell.

## Build / Dev / Lint Commands

```bash
pnpm install              # install frontend dependencies
pnpm dev                  # start Vite dev server (port 3000)
pnpm build                # production build (Vite SSG)
pnpm lint                 # oxlint check
pnpm format               # oxfmt
pnpm check                # svelte-kit sync + svelte-check (type checking)
pnpm check:watch          # same with --watch
pnpm tauri dev             # full desktop app dev (Rust + frontend)
pnpm tauri build           # production desktop build
```

Rust backend (run from `src-tauri/`):

```bash
cargo build               # build Rust backend
cargo check               # type check only
cargo clippy               # lint Rust code
cargo fmt                  # format Rust code (rustfmt)
```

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

The agent test-first gate applies: write the failing test before implementing a behavior change.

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

- Lint (`lint.yml`): runs `pnpm lint` on every pull request into `main` (Ubuntu, Node 24, pnpm 11).
- Release (`publish.yml`): triggered by pushing a version tag matching `v*` (e.g. `v2.5.0`).
  Builds the multi-platform Tauri bundles (macOS ARM, Windows x64, Linux amd64/arm64),
  creates the GitHub release named after the tag with notes extracted from the matching
  `CHANGELOG.md` section, and uploads the ONNX models (Git LFS) to the release.

## Cutting a Release

Releases follow semantic versioning and are driven by `v*` tags, not by pushes to `main`.

1. Bump the version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
   (`hope-ad` package), and `src-tauri/tauri.conf.json`. All four must match.
2. Add a `## [x.y.z]` section to `CHANGELOG.md`; the workflow extracts the release notes
   from it (tag `v2.5.0` maps to section `## [2.5.0]`).
3. Land the bump on `main` through a pull request.
4. Tag the release commit and push the tag:

```bash
git tag v2.5.0
git push origin v2.5.0
```

The tag push triggers `publish.yml`. Keep the embedded app version in sync with the tag
so the updater manifest matches the released build.
