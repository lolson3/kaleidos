# Durable node identity - implementation

## Inputs

[Design](../../../02_design/output/m4-node-identity/design.md), [check](../../../02_design/output/m4-node-identity/check.md) and [0007](../../../../knowledge/decisions/0007-vault-local-identity.md).

## Result

- [Rust identity](../../../../src-tauri/src/vault/identity.rs), [dependencies](../../../../src-tauri/Cargo.toml), [lockfile](../../../../src-tauri/Cargo.lock) and [command](../../../../src-tauri/src/main.rs) implement explicit assignment, verification and manual reconnect.
- [Save](../../../../src-tauri/src/vault.rs), [history](../../../../src-tauri/src/vault/history.rs), [metadata helpers](../../../../src-tauri/src/vault/history/storage.rs) and [index](../../../../src-tauri/src/vault/index.rs) preserve verified bindings and block unsafe destinations.
- [Browser](../../../../src/VaultBrowser.tsx), [Node ID](../../../../src/NodeIdentity.tsx), [graph](../../../../src/Graph.tsx) and [history view](../../../../src/History.tsx) expose the workflow. [Identity tests](../../../../src-tauri/src/vault/identity/tests.rs), [history tests](../../../../src-tauri/src/vault/history/tests.rs) and [UI tests](../../../../src/App.test.tsx) cover the handoff.
- Updated [brief](../../../../PROJECT.md), [architecture](../../../../ARCHITECTURE.md), [decision log](../../../../knowledge/decisions/CONTEXT.md), [next step](../../../CONTEXT.md) and [walkthrough](../../../../README.md#assign-and-reconnect-node-ids).

Use the [Windows environment](../../../../README.md#run-the-windows-shell) from the repository root.

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Check the walkthrough in a disposable vault. The native build was compiled. UI checks use mocked IPC and Rust tests use actual local files.

## Check

[Review](check.md).
