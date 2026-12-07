---
description: Pre-commit validation - lint + type-check before committing
agent: build
---

Run the full pre-commit validation pipeline:

1. `pnpm lint` -- oxlint with type-aware rules (the Lefthook pre-commit hook runs this plus `pnpm test`)
2. `pnpm test` -- Vitest run
3. `pnpm check` -- SvelteKit + svelte-check for TypeScript errors
4. `cargo check` in `src-tauri/` -- Rust compilation check
5. `cargo clippy` in `src-tauri/` -- Rust linting

Fix any errors found. All checks must pass before committing.
Use Angular-style conventional commits: `<type>(<scope>): <subject>`
