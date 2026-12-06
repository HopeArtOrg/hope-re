# Codex Agent Team

Codex custom agents in `.codex/agents/` mirror the roles in `.opencode/agents/`, `.claude/agents/`, and `.agents/agents/`. Root instructions stay in `AGENTS.md`; ownership stays in `AGENT_DIRECTORY.md`.

## Procedure

1. `architect` reads the request, the relevant documents, and the ownership boundaries. It returns assumptions, a scoped plan, dependencies, acceptance criteria, and the failing test each slice needs. It does not edit files.
2. `developer` implements the assigned slice with a failing test first and stays inside the owner boundary. Independent slices may run in parallel only when they do not edit the same files.
3. `reviewer` receives the final diff and verification evidence. It is read-only and reports severity-ranked findings with file and line references. Findings return to the developer; changed work gets another review.
4. `integrator` combines the plan, the developer report, and the review findings. It checks ownership, scope, required commands, and the final diff, then prepares the delivery summary. Every opened or updated pull request is assigned to its owner and carries at least one repository label.

The root agent owns orchestration and the final response. No phase is complete until its output is returned. Apply the skills named in `AGENT_DIRECTORY.md` and report commands with their actual outcomes; never claim checks that were not run.

## Graphify

When `graphify-out/graph.json` exists, each phase starts codebase questions with `graphify query "<question>"` before broad grep or source reads. Use `graphify path` and `graphify explain` for relationships and concepts. The architect passes this rule into every worker prompt. The developer runs `graphify update .` after code changes. The reviewer confirms graph use and freshness before reporting ready for integration. If the graph is missing, build it with `graphify .`; if it is stale, say so and rebuild before relying on it.
## Orca

Multi-agent work runs through Orca worktrees, agent launches, and `orca orchestration`. Load `orca-cli` and `orchestration` before dispatching, accepting, or handing off work. Every OpenCode dispatch passes `--model opencode-go/deepseek-v4.1-flash#max`. Report the worktree, agent handle, prompt outcome, and verification evidence; use Orca mail instead of typing into another agent's terminal.

## Required Checks

| Change area       | Checks                                                                |
| ----------------- | --------------------------------------------------------------------- |
| Documentation     | `pnpm lint`                                                           |
| Frontend          | `pnpm lint`, `pnpm check`                                             |
| Backend           | `cargo check`, `cargo clippy`, `pnpm lint` when the web surface moves |
| ML                | Notebook smoke check and ONNX input/output parity                     |
| Release and build | `pnpm lint`, `nix flake check`, and the pre-commit run                |
