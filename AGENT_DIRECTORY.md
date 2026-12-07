# Hope:RE Agent Directory

[AGENTS.md](AGENTS.md) is the canonical rule set. This file is the roster: every role, what it owns, what it may do, and where each client keeps its definition.

## Client Definitions

| Client             | Roster location              | Frontmatter                                                                                          |
| ------------------ | ---------------------------- | ---------------------------------------------------------------------------------------------------- |
| OpenCode           | `.opencode/agents/<name>.md` | `description`, `mode: subagent`, optional V2 `permissions` list                                      |
| Codex              | `.codex/agents/<name>.toml`  | `name`, `description`, `sandbox_mode`, `developer_instructions`                                      |
| Claude Code        | `.claude/agents/<name>.md`   | `name`, `description`, `tools`, `model: inherit`                                                     |
| Google Antigravity | `.agents/agents/<name>.md`   | `name`, `description`, `tools`, `mainAgent`, `subagent`, `model`, `commandExecutionPolicy`, `skills` |

`.opencode/agents/` and `.codex/agents/` are the source of truth for role bodies. `.claude/agents/` and `.agents/agents/` mirror them, so a role change lands in all four locations in one commit.

## Model Policy

On this machine every OpenCode agent pins `opencode-go/deepseek-v4.1-flash#max` (DeepSeek V4.1 Flash 1017), and `opencode.json` sets the same model as the project default. Claude Code and Antigravity use `model: inherit`; Codex uses its configured default. Every Orca dispatch for these roles passes the OpenCode model explicitly.

## Orca

Multi-agent work runs through Orca worktrees, agent launches, and `orca orchestration`. Load `orca-cli` and `orchestration` before dispatching, accepting, or handing off work. Every dispatch passes `--model opencode-go/deepseek-v4.1-flash#max` for OpenCode workers. Report the worktree, agent handle, prompt outcome, and verification evidence; never type into another agent's terminal when Orca mail can carry the message.

Codex child agents inherit the parent turn's sandbox and approval state. A role file's `sandbox_mode` is advisory there, so spawn read-only work from a read-only Codex session.

## Workflow Roles

| Role         | Owns                                                                                                                                        | OpenCode permissions                                                                                                   | Codex sandbox     | Claude Code tools                     |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | ----------------- | ------------------------------------- |
| `architect`  | Scoped plans, ownership boundaries, acceptance criteria, and the failing test or smallest failing check each slice needs. Never implements. | `edit: deny`                                                                                                           | `read-only`       | `Read, Grep, Glob, Bash`              |
| `developer`  | The assigned slice only, inside the architect scope, tests first; when no harness exists, add it with the first change.                     | default (write)                                                                                                        | `workspace-write` | `Read, Grep, Glob, Bash, Edit, Write` |
| `reviewer`   | Independent review of the diff and evidence: correctness, ownership, security, compatibility, tests, conventions, and scope.                | `edit` deny; `shell` denied except `git diff*`, `git status*`, `git show*`, `git log*`, and read-only `gh pr` commands | `read-only`       | `Read, Grep, Glob, Bash`              |
| `integrator` | Ownership overlaps, finding routing, final combined diff, required verification, and delivery summary. Write without commit or push.        | default (write)                                                                                                        | `workspace-write` | `Read, Grep, Glob, Bash, Edit, Write` |

## Domain Specialists

| Role       | Owned paths                                                                                                                                                                               |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `frontend` | `src/routes/`, `src/lib/components/`, `src/lib/queries/`, `src/lib/stores/`, `src/lib/i18n/`, `src/lib/constants.ts`, `src/lib/utils.ts`, Tailwind theme and styling                      |
| `backend`  | `src-tauri/src/commands/`, `src-tauri/src/system_info/`, `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/capabilities/`                                                       |
| `ml`       | `src-tauri/src/onnx_integration/`, `src-tauri/src/blind_watermark/`, `src-tauri/src/onnx_stubs.rs`, `src-models/`                                                                         |
| `release`  | `flake.nix`, `flake.lock`, `.envrc`, `.github/workflows/`, `package.json`, `pnpm-lock.yaml`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, release scripts |
| `docs`     | Root `*.md`, `.github/*.md`, `AGENTS.md`, `AGENT_DIRECTORY.md`, `SKILL.md`, `skills-lock.json`, and the agent definitions under `.opencode/`, `.codex/`, `.claude/`, and `.agents/`       |

The root agent owns orchestration and the final answer. A specialist owns its paths; cross-scope changes are handed to the owner instead of edited in the same pass.

## Handoff Contract

1. `architect` reads the request, the repository documents, and the ownership boundaries. It returns assumptions, scope, owners, dependencies, ordered slices, acceptance criteria, and the failing test or smallest failing check for each slice. It does not edit files.
2. `developer` implements one slice with a failing test first, keeps edits inside the ownership boundary, and reports changed files, behavior covered, commands run, and risks.
3. `reviewer` receives the final diff and evidence. It is read-only and reports severity-ranked findings with file and line references. Findings return to the developer; changed work gets another review.
4. `integrator` combines the plan, the developer report, and the review findings. It checks ownership, scope, required commands, and the final diff, then prepares the delivery summary. Integration does not override gates or discard findings.

No phase is complete until its output is returned. A pull request is ready only when it is assigned to its owner and carries at least one repository label.

## Skill Coverage

| Role         | Required skills                                                                                                                                                                                                                                                                      |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `architect`  | `planning-and-task-breakdown`, `code-review-and-quality`, `git-workflow-and-versioning`, `codebase-design`, `improve-codebase-architecture`, `grill-me`, `context7`                                                                                                                  |
| `developer`  | `test-driven-development`, `incremental-implementation`, `debugging-and-error-recovery`, `pragmatic-functional-programming`, `functional-programming-fundamentals`, `typescript-best-practices`, `install-anti-slop`, `context7`, plus every skill required by the owning specialist |
| `reviewer`   | `code-review-and-quality`, `thermo-nuclear-code-quality-review`, `untangle-codebase`, `security-and-hardening`, `context7`, plus the domain skill for the changed layer                                                                                                              |
| `integrator` | `git-workflow-and-versioning`, `code-review-and-quality`, `test-driven-development`, `codebase-design`, `context7`                                                                                                                                                                   |
| `frontend`   | `svelte-component`, `svelte5-best-practices`, `svelte-code-writer`, `typescript-advanced-types`, `typescript-best-practices`, `tanstack-query`, `ui-ux-pro-max`, `frontend-design`, `chrome-devtools`                                                                                |
| `backend`    | `tauri-command`, `tauri-v2`, `rust-best-practices`, `security-and-hardening`                                                                                                                                                                                                         |
| `ml`         | `onnx-rust-integration`, `onnx-export`, `protection-algorithm`, `model-distribution`                                                                                                                                                                                                 |
| `release`    | `nix-best-practices`, `git-workflow-and-versioning`, `tauri-v2`, `github-actions`                                                                                                                                                                                                    |
| `docs`       | `documentation-and-adrs`, `git-workflow-and-versioning`, `find-skills`, `context7`                                                                                                                                                                                                   |

Every role also loads `graphify` and follows the graph-first gate in [AGENTS.md](AGENTS.md). Every role also loads `orca-cli` and `orchestration` for multi-agent work, and follows the model policy and Orca contract above.

Shared modes: `ponytail` for the smallest working solution and `caveman` for compressed output. Load them only when the user asks or the task calls for them. Use `find-skills` when a task needs a capability that no installed skill covers.

## Required Checks

| Change area       | Checks                                                                                      |
| ----------------- | ------------------------------------------------------------------------------------------- |
| Codebase question | `graphify query "<question>"` before the first source read; `graphify update .` after edits |
| Behavioral change | Failing test first, then the focused test and the full suite                                |
| Documentation     | `pnpm lint`                                                                                 |
| Frontend          | `pnpm lint`, `pnpm check`                                                                   |
| Backend           | `cargo check`, `cargo clippy`, `pnpm lint` when the web surface moves                       |
| ML                | Manual notebook smoke check and an ONNX input/output parity check                           |
| Release and build | Manual `pnpm lint`, `nix flake check`, and the pre-commit run                               |

Report commands and their actual outcomes. Never claim an unrun check passed and never weaken a gate.

## Escalation

- Unclear ownership goes to `architect`; do not invent a specialist.
- Conflicting instructions resolve in this order: user request, `AGENTS.md`, `CODING_CONVENTION.md`, the owning role, then a skill default.
- A missing tool, credential, or manual step is reported to the user instead of worked around.
