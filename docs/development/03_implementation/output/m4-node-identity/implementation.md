# Durable node identity - implementation

## Inputs

[Design](../../../02_design/output/m4-node-identity/design.md), [check](../../../02_design/output/m4-node-identity/check.md) and [0007](../../../../decisions/0007-vault-local-identity.md).

## Result

- [Rust identity](../../../../../src/native/src/vault/identity.rs), [dependencies](../../../../../src/native/Cargo.toml), [lockfile](../../../../../src/native/Cargo.lock) and [command](../../../../../src/native/src/main.rs) implement explicit assignment, verification and manual reconnect.
- [Save](../../../../../src/native/src/vault.rs), [history](../../../../../src/native/src/vault/history.rs), [metadata helpers](../../../../../src/native/src/vault/history/storage.rs) and [index](../../../../../src/native/src/vault/index.rs) preserve verified bindings and block unsafe destinations.
- [Browser](../../../../../src/ui/VaultBrowser.tsx), [Node ID](../../../../../src/ui/NodeIdentity.tsx), [graph](../../../../../src/ui/Graph.tsx) and [history view](../../../../../src/ui/History.tsx) expose the workflow. [Identity tests](../../../../../src/native/src/vault/identity/tests.rs), [history tests](../../../../../src/native/src/vault/history/tests.rs) and [UI tests](../../../../../src/ui/App.test.tsx) cover the handoff.
- Updated [brief](../../../../PROJECT.md), [architecture](../../../../architecture/ARCHITECTURE.md), [decision log](../../../../decisions/CONTEXT.md), [next step](../../../CONTEXT.md) and [walkthrough](../../../../guides/desktop.md#assign-and-reconnect-node-ids).

Use the [Windows environment](../../../../../README.md#run-the-windows-shell) from the repository root.

```powershell
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --locked --manifest-path src/native/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src/native/Cargo.toml
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Check the walkthrough in a disposable vault. The native build was compiled. UI checks use mocked IPC and Rust tests use actual local files.

## Check

[Review](check.md).
