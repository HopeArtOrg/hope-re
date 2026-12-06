---
trigger: always_on
description: Route multi-agent work through Orca.
---

## Orca

Multi-agent work runs through Orca worktrees, agent launches, and `orca orchestration`. Load `orca-cli` and `orchestration` before dispatching, accepting, or handing off work.

Every OpenCode dispatch passes `--model opencode-go/deepseek-v4.1-flash#max`. Report the worktree, agent handle, prompt outcome, and verification evidence. Use Orca mail instead of typing into another agent's terminal. Never poll; end the turn and let Orca wake you.
