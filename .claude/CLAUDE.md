# Claude Code Project Instructions

`AGENTS.md` is the canonical guide. The project subagents are defined in `.claude/agents/`; the roster, ownership, and handoff contract are in `AGENT_DIRECTORY.md`.

## graphify

Before any codebase question, plan, review, or change, check `graphify-out/graph.json`. If it exists, run `graphify query "<question>"` before the first grep, search, or source read. If it is missing, build it with `graphify .` before starting. Run `graphify update .` after code changes. `graphify-out/` is a local cache and is not committed.
