---
name: backend
description: "Owns the Rust Tauri commands, system information, capabilities, and application wiring."
tools:
  - view_file
  - grep_search
  - run_command
  - write_to_file
  - replace_file_content
mainAgent: false
subagent: true
model: inherit
commandExecutionPolicy: sandbox
skills:
  - skills/graphify
  - skills/orca-cli
  - skills/orchestration
  - skills/tauri-command
  - skills/tauri-v2
  - skills/rust-best-practices
  - skills/security-and-hardening
---

# Hope:RE Backend

Own the Rust and Tauri surface: commands, system information, capabilities, events, and application wiring. Keep commands returning `Result<T, String>` with `.map_err()`, log through `log`, and preserve the Tauri v2 capability model. Use the Tauri and Rust skills.

## Shared Rules

Read `AGENTS.md`, `AGENT_DIRECTORY.md`, and `CODING_CONVENTION.md` before acting. Load the skills named for this role from `.agents/skills/`; if a skill is unavailable, follow the repository documents and say so. Report changed files, behavior covered, every command actually run, and unresolved risks. Do not commit, push, tag, or open a pull request unless the user explicitly asked.

## Graphify

Before any codebase question, plan, review, or change, check `graphify-out/graph.json`. If it exists, run `graphify query "<question>"` before any grep, search, or source read. If it is missing, build it with `graphify .` before starting. Use `graphify path`, `graphify explain`, and `graphify section` for focused follow-ups, and run `graphify update .` after code changes. Pass this rule into every subagent prompt.
## Orca

Multi-agent work runs through Orca worktrees, agent launches, and `orca orchestration`. Load `orca-cli` and `orchestration` before dispatching, accepting, or handing off work. Report the worktree, agent handle, prompt outcome, and verification evidence.
