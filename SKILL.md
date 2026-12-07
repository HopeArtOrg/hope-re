---
name: hope-re
description: Primary skill for the Hope:RE AI art protection desktop application. Covers the project overview, Zen design language, key conventions, commands, and the installed skill catalog.
---

# Hope:RE

Primary skill for the Hope:RE AI art protection desktop application.

## When to Use

Load this skill for Hope:RE features, fixes, reviews, or repository work. Pair it with the role skills listed in [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md).

## Project Overview

Hope:RE protects artwork from unauthorized generative AI training with on-device adversarial perturbations.

- Frontend: SvelteKit 3, Svelte 5, TypeScript, Tailwind CSS 4, shadcn-svelte
- Backend: Rust, Tauri v2, ONNX Runtime (`ort`)
- ML: JAX/Python notebooks exported to ONNX
- Design: minimalistic Japanese Zen studio

## Design Language

### Color Palette

Light mode:

- Background: soft cream `oklch(0.94 0.015 80)`
- Foreground: charcoal gray `oklch(0.15 0.02 80)`
- Primary: deep violet `oklch(0.35 0.06 80)`

Dark mode:

- Background: deep charcoal `oklch(0.25 0.02 80)`
- Foreground: soft white `oklch(0.98 0.01 80)`
- Primary: light violet `oklch(0.9 0.05 80)`

### Visual Elements

- Doodle lines: `border-radius: 255px 15px 225px 15px/15px 225px 15px 255px`
- Doodle blobs: `border-radius: 60% 40% 30% 70% / 60% 30% 70% 40%`
- Textures: sticky notes, canvas sheets, dot grid background

### Artistic Metaphors

- Original Canvas and Rendered Canvas for image panels
- Apply Ink instead of Protect
- New Sheet instead of Reset
- Protect Power and Patience Level for sliders
- Creative Idea for algorithm selection
- Style Vibe for glaze styles

### Typography

Patrick Hand for the handwritten artistic feel, with Gaegu for Hangul, tight heading spacing, and generous line height. All styling uses Tailwind utilities; no `<style>` blocks.

## Key Commands

```bash
pnpm dev              # Vite dev server on port 3000
pnpm tauri dev        # full desktop app development
pnpm lint             # oxlint check
pnpm check            # svelte-kit sync + svelte-check
```

Rust, from `src-tauri/`:

```bash
cargo check           # type check
cargo clippy          # lint
```

## Conventions

- Use `type`, never `interface`; use `import type` for type-only imports.
- Svelte 5 runes only; no legacy syntax and no `<style>` blocks.
- kebab-case for `.ts`, `.svelte`, and `.css`; snake_case for Rust.
- No comments in code and no emojis anywhere.
- Tauri commands return `Result<T, String>` with `.map_err()`.
- All user-facing text uses `t("dot.path")` with `en`, `vi`, `ja`, `zh`, `es`, and `ko` entries.
- Conventional commits: `<type>(<scope>): <subject>`.

## Project Structure

```
src/                  # Frontend (SvelteKit + Svelte 5)
src-tauri/            # Backend (Rust / Tauri v2)
src-models/           # ML training notebooks and ONNX models
```

## Skill Catalog

Skills are installed under `.agents/skills/` and shared sources are pinned in `skills-lock.json`.

### Workflow

| Skill                                 | Use for                                         |
| ------------------------------------- | ----------------------------------------------- |
| `planning-and-task-breakdown`         | Ordered slices, scope, and acceptance criteria  |
| `test-driven-development`             | Failing test first, then implementation         |
| `incremental-implementation`          | Thin, verifiable changes                        |
| `code-review-and-quality`             | Multi-axis review before merge                  |
| `debugging-and-error-recovery`        | Root-cause debugging and minimal fixes          |
| `git-workflow-and-versioning`         | Branches, commits, pull requests, and releases  |
| `documentation-and-adrs`              | Decisions, docs, and drift checks               |
| `security-and-hardening`              | Untrusted input, dependencies, and supply chain |
| `codebase-design`                     | Deep-module vocabulary and interface design     |
| `improve-codebase-architecture`       | Deepening and architecture review               |
| `untangle-codebase`                   | Whole-codebase refactor planning                |
| `grill-me`                            | Stress-test a plan before implementation        |
| `thermo-nuclear-code-quality-review`  | Maximum-rigor quality review                    |
| `pragmatic-functional-programming`    | Practical FP without academic overhead          |
| `functional-programming-fundamentals` | Pure functions, composition, currying           |
| `find-skills`                         | Discover a skill for a missing capability       |
| `context7`                            | Current library docs via skills.sh/context7     |

### Frontend

| Skill                       | Use for                                          |
| --------------------------- | ------------------------------------------------ |
| `svelte-component`          | New Svelte 5 components in this repository       |
| `svelte5-best-practices`    | Runes, snippets, SvelteKit patterns              |
| `svelte-code-writer`        | Svelte documentation lookup and analysis         |
| `typescript-advanced-types` | Generics, conditional, mapped, and utility types |
| `tanstack-query`            | TanStack Svelte Query hooks                      |
| `ui-ux-pro-max`             | Styles, palettes, typography, and UX guidelines  |
| `frontend-design`           | Deliberate visual direction and typography       |
| `chrome-devtools`           | Browser automation and debugging                 |

### Backend and ML

| Skill                   | Use for                                            |
| ----------------------- | -------------------------------------------------- |
| `tauri-command`         | New Rust Tauri v2 commands                         |
| `tauri-v2`              | Tauri configuration, IPC, capabilities, and builds |
| `rust-best-practices`   | Idiomatic Rust and error handling                  |
| `onnx-rust-integration` | Loading and running ONNX models with `ort`         |
| `onnx-export`           | JAX to ONNX export in the notebook pipeline        |
| `protection-algorithm`  | SPSA-PGD adversarial perturbation pipeline         |
| `model-distribution`    | Git LFS and GitHub Releases model delivery         |

### Orchestration

| Skill           | Use for                                        |
| --------------- | ---------------------------------------------- |
| `orca-cli`      | Worktrees, terminals, handoffs, and Orca state |
| `orchestration` | Orca workers, supervision, and task dispatch   |

### Release and Modes

| Skill                | Use for                                        |
| -------------------- | ---------------------------------------------- |
| `nix-best-practices` | Flakes, overlays, and Nix development shells   |
| `github-actions`     | CI workflows and artifact handling             |
| `install-anti-slop`  | Anti-slop Oxlint plugin installation           |
| `ponytail`           | Smallest working solution and minimal code     |
| `caveman`            | Compressed output with full technical accuracy |

See [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md) for role coverage.
