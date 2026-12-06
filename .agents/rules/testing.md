---
trigger: always_on
description: Write tests before implementing anything.
---

## Test-First Gate

Always write tests before implementing anything.

1. Write the failing test that describes the behavior.
2. Run it and confirm it fails for the expected reason.
3. Write the smallest implementation that passes.
4. Run the focused test, then the full suite.
5. Refactor only with the suite green.

If the changed layer has no test harness, add the harness as part of the first change. A bug fix starts with a test that reproduces the bug. A behavior-preserving refactor keeps the existing tests green and adds characterization coverage when the behavior is not already covered.

Never claim a test passed unless the command was run. Report the command and its result.
