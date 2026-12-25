# Read-only graph cards - implementation

## Inputs

[Design](../../../02_design/output/m4-node-cards/design.md) and [check](../../../02_design/output/m4-node-cards/check.md).

## Result

[Vault module](../../../../src-tauri/src/vault.rs) and [command](../../../../src-tauri/src/main.rs) expose the [bounded Markdown projection and file tests](../../../../src-tauri/src/vault/card.rs). [Identity tests](../../../../src-tauri/src/vault/identity/tests.rs) cover moves and path reuse. [Graph](../../../../src/Graph.tsx), [card](../../../../src/NodeCard.tsx), [tab visibility](../../../../src/VaultBrowser.tsx) and [styles](../../../../src/style.css) support inspection. [UI tests](../../../../src/App.test.tsx) cover the transitions.

Updated the [walkthrough](../../../../README.md#inspect-a-graph-node), [architecture](../../../../ARCHITECTURE.md#from-the-current-build) and [next step](../../../CONTEXT.md#current-work). Use the [Windows environment](../../../../README.md#run-the-windows-shell) from the repository root.

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

Check the sample walkthrough at wide and narrow window sizes during desktop review.

## Check

[Review](check.md).
