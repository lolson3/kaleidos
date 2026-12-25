# Typed relationships - implementation

## Inputs

[Design](../../../02_design/output/m4-typed-relationships/design.md) and [check](../../../02_design/output/m4-typed-relationships/check.md).

## Result

[Vault](../../../../src-tauri/src/vault.rs), [command](../../../../src-tauri/src/main.rs), [relationship records](../../../../src-tauri/src/vault/relationships.rs) and [index](../../../../src-tauri/src/vault/index.rs) share the [identity lock](../../../../src-tauri/src/vault/identity.rs) and [storage helpers](../../../../src-tauri/src/vault/history/storage.rs). [Graph](../../../../src/Graph.tsx) renders authored edges separately. [Node cards](../../../../src/NodeCard.tsx), [relationship controls](../../../../src/Relationships.tsx) and [styles](../../../../src/style.css) support review and reversal.

See the [brief](../../../../PROJECT.md), [storage design](../../../../ARCHITECTURE.md#authored-relationship-storage), [walkthrough](../../../../README.md#connect-tracked-notes) and [next work](../../../CONTEXT.md#current-work). Reproduce the [file tests](../../../../src-tauri/src/vault/identity/tests.rs) and [UI tests](../../../../src/App.test.tsx) in the [Windows shell](../../../../README.md#run-the-windows-shell).

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

The prior node card work remains in the same working tree. Native interaction and dense graph readability need manual review.

## Check

[Review](check.md).
