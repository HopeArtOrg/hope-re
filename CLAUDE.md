# Claude Code Guidance

`AGENTS.md` is the canonical repository guide for every coding agent, including Claude Code. Read it before acting. This file must not restate or shadow those rules; when the two disagree, `AGENTS.md` wins.

@AGENTS.md

## Claude Code Notes

- Project subagents live in `.claude/agents/`. The architect, reviewer, and integrator are read-only; the developer and domain specialists may write inside their ownership boundary.
- The roster, ownership map, handoff contract, and required checks are in `AGENT_DIRECTORY.md`.
- Load project and shared skills from `.opencode/skills/` and `.agents/skills/`. If a skill is unavailable, follow the repository documents and say so.
- Do not add comments that narrate a diff. Comments explain invariants, ownership, or a deliberate divergence.
- Do not commit, push, tag, or open a pull request unless the user explicitly asked for it.
