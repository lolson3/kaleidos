# Typed relationships - implementation

## Inputs

[Design](../../../02_design/output/m4-typed-relationships/design.md) and [check](../../../02_design/output/m4-typed-relationships/check.md).

## Result

[Vault](../../../../../src/native/src/vault.rs), [command](../../../../../src/native/src/main.rs), [relationship records](../../../../../src/native/src/vault/relationships.rs) and [index](../../../../../src/native/src/vault/index.rs) share the [identity lock](../../../../../src/native/src/vault/identity.rs) and [storage helpers](../../../../../src/native/src/vault/history/storage.rs). [Graph](../../../../../src/ui/Graph.tsx) renders authored edges separately. [Node cards](../../../../../src/ui/NodeCard.tsx), [relationship controls](../../../../../src/ui/Relationships.tsx) and [styles](../../../../../src/ui/style.css) support review and reversal.

See the [brief](../../../../PROJECT.md), [storage design](../../../../architecture/ARCHITECTURE.md#authored-relationship-storage), [walkthrough](../../../../guides/desktop.md#connect-tracked-notes) and [next work](../../../CONTEXT.md#current-work). Reproduce the [file tests](../../../../../src/native/src/vault/identity/tests.rs) and [UI tests](../../../../../src/ui/App.test.tsx) in the [Windows shell](../../../../../README.md#run-the-windows-shell).

```powershell
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --manifest-path src/native/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src/native/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

The prior node card work remains in the same working tree. Native interaction and dense graph readability need manual review.

## Check

[Review](check.md).
