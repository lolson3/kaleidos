# Read-only graph cards - implementation

## Inputs

[Design](../../../02_design/output/m4-node-cards/design.md) and [check](../../../02_design/output/m4-node-cards/check.md).

## Result

[Vault module](../../../../../src/native/src/vault.rs) and [command](../../../../../src/native/src/main.rs) expose the [bounded Markdown projection and file tests](../../../../../src/native/src/vault/card.rs). [Identity tests](../../../../../src/native/src/vault/identity/tests.rs) cover moves and path reuse. [Graph](../../../../../src/ui/Graph.tsx), [card](../../../../../src/ui/NodeCard.tsx), [tab visibility](../../../../../src/ui/VaultBrowser.tsx) and [styles](../../../../../src/ui/style.css) support inspection. [UI tests](../../../../../src/ui/App.test.tsx) cover the transitions.

Updated the [walkthrough](../../../../guides/desktop.md#inspect-a-graph-node), [architecture](../../../../architecture/ARCHITECTURE.md#from-the-current-build) and [next step](../../../CONTEXT.md#current-work). Use the [Windows environment](../../../../../README.md#run-the-windows-shell) from the repository root.

```powershell
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --manifest-path src/native/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src/native/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Check the sample walkthrough at wide and narrow window sizes during desktop review.

## Check

[Review](check.md).
