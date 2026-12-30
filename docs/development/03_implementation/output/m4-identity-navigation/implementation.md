# Identity-aware navigation - implementation

## Inputs

[Design](../../../02_design/output/m4-identity-navigation/design.md) and [check](../../../02_design/output/m4-identity-navigation/check.md).

## Result

[Commands](../../../../../src/native/src/main.rs), [identity](../../../../../src/native/src/vault/identity.rs) and [links](../../../../../src/native/src/vault/links.rs) resolve tracked reads and return verified IDs. [Save](../../../../../src/native/src/vault.rs) and [restore](../../../../../src/native/src/vault/history.rs) check the expected node during staging. [Preview](../../../../../src/native/src/vault/context.rs) resolves explicit IDs and rechecks after assembly.

[Browser](../../../../../src/ui/VaultBrowser.tsx), [assignment](../../../../../src/ui/NodeIdentity.tsx), [graph](../../../../../src/ui/Graph.tsx) and [inspector](../../../../../src/ui/ContextInspector.tsx) share stable selection keys. See [architecture](../../../../architecture/ARCHITECTURE.md#from-the-current-build), [walkthrough](../../../../guides/desktop.md#assign-and-reconnect-node-ids) and [next run](../../../CONTEXT.md#current-work).

Use the [project Rust environment](../../../../../README.md#run-the-windows-shell). Reproduce [Rust](../../../../../src/native/src/vault/identity/tests.rs) and [UI](../../../../../src/ui/App.test.tsx) checks from the repository root.

```powershell
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --manifest-path src/native/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src/native/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Tests use real temporary files and mocked UI commands. No native walkthrough.

## Check

[Review](check.md).
