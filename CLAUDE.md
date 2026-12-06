# Claude Code Guidance

`AGENTS.md` is the canonical repository guide for every coding agent, including Claude Code. Read it before acting. This file must not restate or shadow those rules; when the two disagree, `AGENTS.md` wins.

@AGENTS.md

## Claude Code Notes

- Project subagents live in `.claude/agents/`. The architect, reviewer, and integrator are read-only; the developer and domain specialists may write inside their ownership boundary.
- Write the failing test before implementing a behavior change.
- The roster, ownership map, handoff contract, and required checks are in `AGENT_DIRECTORY.md`.
- Multi-agent work runs through Orca; load `orca-cli` and `orchestration` before dispatching or accepting a worker task.
- Load project and shared skills from `.agents/skills/`. If a skill is unavailable, follow the repository documents and say so.
- Do not add comments that narrate a diff. Comments explain invariants, ownership, or a deliberate divergence.
- Do not commit, push, tag, or open a pull request unless the user explicitly asked for it.

## Graphify

Before any codebase question, plan, review, or change, check `graphify-out/graph.json`. If it exists, run `graphify query "<question>"` before any grep, search, or source read. If it is missing, build it with `graphify .` before starting. Run `graphify update .` after code changes. Pass this rule into every subagent prompt.
