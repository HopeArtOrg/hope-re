---
trigger: always_on
description: Consult the graphify knowledge graph before any codebase task.
---

## graphify

This project uses Graphify as the first context source for every agent.

Before any task that reads, plans, reviews, or changes code:

1. Check whether `graphify-out/graph.json` exists.
2. If it exists, run `graphify query "<question>"` before the first grep, search, or source-file read.
3. If it is missing, build it with `graphify .` or `/graphify .` before starting.
4. Put this rule in every subagent prompt that explores code.

Use `graphify path "<A>" "<B>"` for relationships, `graphify explain "<concept>"` for a node neighborhood, and `graphify section "<heading>"` when the answer is under a Markdown heading. Read raw files only for lines the graph or an earlier read already located.

If `graphify-out/wiki/index.md` exists, use it for broad navigation. Read `graphify-out/GRAPH_REPORT.md` only for broad architecture review. After modifying code, run `graphify update .`. `graphify-out/` is a local cache and is not committed.
