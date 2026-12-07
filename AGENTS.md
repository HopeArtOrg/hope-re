# Hope:RE - Agent Instructions

AI art protection desktop app. Adversarial perturbations are applied on device through ONNX models.

| Layer    | Stack                                                                  |
| -------- | ---------------------------------------------------------------------- |
| Frontend | SvelteKit 3, Svelte 5 runes, TypeScript, Tailwind CSS 4, shadcn-svelte |
| Backend  | Rust, Tauri v2, ONNX Runtime (`ort`)                                   |
| ML       | JAX/Python notebooks exported to ONNX                                  |
| Design   | Minimalistic Japanese Zen studio                                       |

## Read Order

1. This file.
2. [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md) for roles, ownership, and handoffs.
3. The document from the map below that covers the area you will change.
4. The skills named by your role and task.

## Documentation Map

| Document                                           | Read it for                                                                                                        |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md)           | Agent roster, ownership boundaries, handoff contract, and skill coverage                                           |
| [.codex/TEAM_WORKFLOW.md](.codex/TEAM_WORKFLOW.md) | Codex phase procedure, handoff contract, and required checks                                                       |
| [CODEBASE.md](CODEBASE.md)                         | Architecture: project structure, key dependencies, and the ONNX model pipeline (training, distribution, inference) |
| [CORE_FUNCTION.md](CORE_FUNCTION.md)               | Features: the Tauri command surface and how protection, watermarking, models, updates, and system info flow        |
| [CODING_CONVENTION.md](CODING_CONVENTION.md)       | Code style: TypeScript/Svelte and Rust conventions, naming, imports, runes, state management, i18n rules           |
| [CONTRIBUTE.md](CONTRIBUTE.md)                     | Workflow: build/dev/lint commands, testing, pre-commit hooks, commit convention, CI/CD, and the release flow       |
| [CI_CD_PIPELINE.md](CI_CD_PIPELINE.md)             | Pipelines: the lint gate, the tag-driven release build matrix, model upload, and required secrets                  |

## Non-Negotiable Rules

The complete standards live in [CODING_CONVENTION.md](CODING_CONVENTION.md). These are the rules agents break most often.

- No comments in code, including inline, block, and JSDoc. No emojis anywhere: markdown, commits, toasts, and logs.
- kebab-case filenames for `.ts`, `.svelte`, and `.css`; snake_case for Rust files and directories.
- Svelte 5 runes only (`$props`, `$state`, `$derived`, `$effect`). No legacy syntax and no `<style>` blocks.
- Use `type`, never `interface`. Use `import type` for type-only imports.
- All user-facing text goes through `t("dot.path")` from `$lib/stores/use-i18n.svelte`; add every new key to all six JSON locales (`en`, `vi`, `ja`, `zh`, `es`, `ko`) and run `pnpm i18n:check`.
- Tauri commands return `Result<T, String>` and convert errors with `.map_err()`.
- Run `pnpm lint` before committing. Follow conventional commits: `<type>(<scope>): <subject>`.
- Report every command actually run and its outcome. Never claim an unrun check passed and never weaken a gate.
- Do not commit, push, tag, or open a pull request unless the user asked for it.

## Test-First Gate

Always write tests before implementing anything.

1. Write the failing test that describes the behavior.
2. Run it and confirm it fails for the expected reason.
3. Write the smallest implementation that passes.
4. Run the focused test, then the full suite.
5. Refactor only with the suite green.

If the changed layer has no test harness, add the harness as part of the first change. A bug fix starts with a test that reproduces the bug. A behavior-preserving refactor keeps the existing tests green and adds characterization coverage when the behavior is not already covered.

Never claim a test passed unless the command was run. Report the command and its result. A failing check is acceptable only when the missing harness is part of the scheduled work and the gap is reported.

## Workflow

Multi-part work follows the roster sequence: architect, developer, reviewer, integrator. Each role has one owner per file and one writer at a time. Cross-scope work is handed to the owning specialist instead of edited in the same pass. The full contract is in [AGENT_DIRECTORY.md](AGENT_DIRECTORY.md).

A change is done only when the owning role reports:

- The files changed and the ownership boundary they belong to.
- The behavior covered and the test or check that proves it.
- Every command run with its actual result.
- Unresolved risks, skipped checks, or follow-up work.

## Client Entry Points

| Client             | Agent definitions   | Project instructions                                |
| ------------------ | ------------------- | --------------------------------------------------- |
| OpenCode           | `.opencode/agents/` | `AGENTS.md`, `opencode.json`                        |
| Codex              | `.codex/agents/`    | `AGENTS.md`, `.codex/config.toml`                   |
| Claude Code        | `.claude/agents/`   | `CLAUDE.md`, `.claude/settings.json`                |
| Google Antigravity | `.agents/agents/`   | `AGENTS.md`, `.agents/rules/`, `.agents/workflows/` |

The same role names and ownership exist in every client. A roster change lands in all four locations in one commit.
On this machine, OpenCode agents pin `opencode-go/deepseek-v4.1-flash#max` (DeepSeek V4.1 Flash 1017), and `opencode.json` sets it as the project default. Claude Code and Antigravity inherit their parent model; Codex uses its configured default.

## Orca

Multi-agent work runs through Orca worktrees, agent launches, and `orca orchestration`. Load `orca-cli` and `orchestration` before dispatching, accepting, or handing off work. Every OpenCode dispatch passes `--model opencode-go/deepseek-v4.1-flash#max`. Report the worktree, agent handle, prompt outcome, and verification evidence; use Orca mail instead of typing into another agent's terminal.

## Skills

All shared and project skills live in `.agents/skills/`. Load the skill named by the roster before starting work that it covers. [SKILL.md](SKILL.md) is the human-readable catalog and `skills-lock.json` pins the installed sources.

The `context7` skill is pinned to https://www.skills.sh/intellectronica/agent-skills/context7 and queries the Context7 HTTP API directly. The project does not configure a Context7 MCP server.

Every role loads `graphify` before a codebase question, plan, review, or change, and follows the graph-first gate below. The OpenCode plugin and the platform skill copies are generated files; keep them byte-identical when refreshing integrations, even if an upstream generated file keeps its own comments.

When a skill is unavailable, follow the repository documents and say so in the report instead of inventing its guidance.

Vendored skill text under `.agents/skills/` is upstream content and may keep its original glyphs and examples. The no-emoji rule applies to first-party files, commits, toasts, and logs.

## Commands

Frontend:

```bash
pnpm install       # install dependencies
pnpm dev           # Vite dev server on port 3000
pnpm lint          # oxlint check
pnpm format        # oxfmt
pnpm check         # svelte-kit sync + svelte-check
pnpm test          # Vitest unit and component tests
pnpm tauri dev     # full desktop app development
pnpm tauri build   # production desktop build
```

Rust, from `src-tauri/`:

```bash
cargo check        # type check
cargo clippy       # lint
cargo fmt          # format
cargo test --tests # Rust integration tests
```

OpenCode commands in `.opencode/commands/`:

| Command       | Purpose                                  |
| ------------- | ---------------------------------------- |
| `component`   | Create a new Svelte 5 component          |
| `lint`        | Run oxlint and fix errors                |
| `precommit`   | Full pre-commit validation pipeline      |
| `typecheck`   | Type-check frontend and backend          |
| `protect`     | Work with the image protection pipeline  |
| `onnx-export` | Work with the ONNX model export pipeline |

Do not abuse production builds. Remove `build`, `.svelte-kit`, and `src-tauri/target` after validation if they were created only for a check.

## Repository Invariants

- The ONNX models are large binary assets distributed through Git LFS and GitHub Releases; never commit regenerated binaries without an explicit request.
- The protection pipeline stays on device. Network access is limited to model download, update checks, and system information.
- Keep one owner per pull request scope. A pull request is ready only when it is assigned and labeled.

## Graphify

This project uses Graphify as the first context source for every agent.

Before any task that reads, plans, reviews, or changes code:

1. Check whether `graphify-out/graph.json` exists.
2. If it exists, run `graphify query "<question>"` before the first grep, search, or source-file read.
3. If it is missing, build it with `graphify .` or `/graphify .` before starting.
4. Put this rule in every subagent prompt that explores code.

Use `graphify path "<A>" "<B>"` for relationships, `graphify explain "<concept>"` for a node neighborhood, and `graphify section "<heading>"` when the answer is under a Markdown heading. Results carry file:line citations and EXTRACTED, INFERRED, or AMBIGUOUS edge tags. Read raw files only for lines the graph or an earlier read already located.

Dirty graph files are expected after hooks or incremental updates. Only skip Graphify when the task is about stale or incorrect graph output, or the user explicitly says not to use it. If `graphify-out/wiki/index.md` exists, use it for broad navigation. Read `graphify-out/GRAPH_REPORT.md` only for broad architecture review.

After modifying code, run `graphify update .` to keep the graph current. `graphify-out/` is a local cache and is not committed. The OpenCode plugin, Codex hook, Claude Code hooks, and Antigravity rules are generated by `scripts/install_graphify_integrations.sh` and verified by `scripts/check_graphify_integrations.sh`.
