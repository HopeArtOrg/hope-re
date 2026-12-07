# Tests

Frontend and Rust tests follow the `tests/<category>-test/<name>_test` layout used by the sibling project tachyon.

## Frontend

Vitest discovers `tests/**/*.test.ts`. Component fixtures live beside their tests.

| Path                    | Covers                                       |
| ----------------------- | -------------------------------------------- |
| `tests/unit-test/`      | Pure functions, i18n, constants, utilities   |
| `tests/component-test/` | Svelte 5 component rendering and interaction |

Run:

```bash
pnpm test
pnpm test:watch
pnpm test:coverage
```

## Rust

Cargo integration targets are declared in `src-tauri/Cargo.toml` and stored under `src-tauri/tests/`.

| Path                                    | Covers                              |
| --------------------------------------- | ----------------------------------- |
| `src-tauri/tests/system-info-test/`     | CPU, memory, storage, platform info |
| `src-tauri/tests/blind-watermark-test/` | Embed, extract, and rejection paths |

Run from `src-tauri/`:

```bash
cargo test --tests
```
