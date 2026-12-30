# M1 vault access · implementation

## Inputs

[Design](../../../02_design/output/m1-vault-access/design.md) and [passed check](../../../02_design/output/m1-vault-access/check.md).

## Result

The [Tauri commands](../../../../../src/native/src/main.rs) connect the native picker and [scoped Rust vault](../../../../../src/native/src/vault.rs) to the [vault browser](../../../../../src/ui/VaultBrowser.tsx). The [shell](../../../../../src/ui/App.tsx) keeps the version footer. [Styles](../../../../../src/ui/style.css) provide separate scrolling for navigation and preview. See [Rust dependencies](../../../../../src/native/Cargo.toml) and [frontend dependencies](../../../../../package.json).

## Check

Run the [Windows commands](../../../../../README.md#run-the-windows-shell) and [browse a vault](../../../../guides/desktop.md#browse-a-vault). See [UI tests](../../../../../src/ui/App.test.tsx), Rust tests in the vault module and [check](check.md).
