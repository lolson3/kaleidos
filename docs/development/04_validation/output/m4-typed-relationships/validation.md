# Typed relationships - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-typed-relationships/requirements.md), [implementation](../../../03_implementation/output/m4-typed-relationships/implementation.md) and [check](../../../03_implementation/output/m4-typed-relationships/check.md).

## Result

1. [File test](../../../../../src/native/src/vault/identity/tests.rs) saved requires and depends on between the same verified pair. The original wikilink stayed intact. Self-reference, duplicates and invalid sessions failed.
2. [UI test](../../../../../src/ui/App.test.tsx) confirmed a constrains edge to an isolated note, checked the outgoing filter and separate Markdown count, then followed the target and found the inverse label. The first test run exposed an ambiguous accessible name. Explicit directional labels fixed it.
3. Review cancellation made no write. Removing on the target retained original direction. Failed restoration left the graph unchanged. Successful restoration reused the ID. Reopening the vault and rebuilding after reconnection preserved both records. Stale and disconnected writes failed.
4. Initial scan created no relationship file. Malformed data blocked mutation while the graph remained readable. All 29 Rust and 32 UI tests, formatting, Clippy, TypeScript, Vite, Tauri debug build and whitespace checks passed. UI calls used mocks. Native layout and dense graphs remain unverified.

The [storage design](../../../../architecture/ARCHITECTURE.md#authored-relationship-storage) describes the first version's limits. Next proposed step is explaining context origins and relationship suggestions before model access.

ICM review used scoped contracts, the last run, selected model requirements and relevant vault, graph and test modules across roughly 12,000 tokens. Updated stale storage and card descriptions. No independent resumption trial or timed comparison.

## Check

[Review](check.md).
