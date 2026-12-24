# M1 vault access · implementation

## Inputs

[Design](../../../02_design/output/m1-vault-access/design.md) and [passed check](../../../02_design/output/m1-vault-access/check.md).

## Result

The [Tauri commands](../../../../src-tauri/src/main.rs) connect the native picker and [scoped Rust vault](../../../../src-tauri/src/vault.rs) to the [vault browser](../../../../src/VaultBrowser.tsx). The [shell](../../../../src/App.tsx) keeps the version footer. [Styles](../../../../src/style.css) provide separate scrolling for navigation and preview. See [Rust dependencies](../../../../src-tauri/Cargo.toml) and [frontend dependencies](../../../../package.json).

## Check

Run the [Windows commands](../../../../README.md#run-the-windows-shell) and [browse a vault](../../../../README.md#browse-a-vault). See [UI tests](../../../../src/App.test.tsx), Rust tests in the vault module and [check](check.md).
