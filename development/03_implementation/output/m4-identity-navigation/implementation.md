# Identity-aware navigation - implementation

## Inputs

[Design](../../../02_design/output/m4-identity-navigation/design.md) and [check](../../../02_design/output/m4-identity-navigation/check.md).

## Result

[Commands](../../../../src-tauri/src/main.rs), [identity](../../../../src-tauri/src/vault/identity.rs) and [links](../../../../src-tauri/src/vault/links.rs) resolve tracked reads and return verified IDs. [Save](../../../../src-tauri/src/vault.rs) and [restore](../../../../src-tauri/src/vault/history.rs) check the expected node during staging. [Preview](../../../../src-tauri/src/vault/context.rs) resolves explicit IDs and rechecks after assembly.

[Browser](../../../../src/VaultBrowser.tsx), [assignment](../../../../src/NodeIdentity.tsx), [graph](../../../../src/Graph.tsx) and [inspector](../../../../src/ContextInspector.tsx) share stable selection keys. See [architecture](../../../../ARCHITECTURE.md#from-the-current-build), [walkthrough](../../../../README.md#assign-and-reconnect-node-ids) and [next run](../../../CONTEXT.md#current-work).

Use the [project Rust environment](../../../../README.md#run-the-windows-shell). Reproduce [Rust](../../../../src-tauri/src/vault/identity/tests.rs) and [UI](../../../../src/App.test.tsx) checks from the repository root.

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Tests use real temporary files and mocked UI commands. No native walkthrough.

## Check

[Review](check.md).
