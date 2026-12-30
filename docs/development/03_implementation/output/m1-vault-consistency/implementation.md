# M1 vault consistency - implementation

## Inputs

[Design](../../../02_design/output/m1-vault-consistency/design.md) and [check](../../../02_design/output/m1-vault-consistency/check.md).

## Result

[Vault browser](../../../../../src/ui/VaultBrowser.tsx) polls and navigates from the [preview](../../../../../src/ui/Editor.tsx) with [inline link styles](../../../../../src/ui/style.css). The [Tauri command](../../../../../src/native/src/main.rs) delegates to the [resolver and reopen test](../../../../../src/native/src/vault/links.rs). [Vault tests](../../../../../src/native/src/vault.rs) simulate replacement after staging. [UI tests](../../../../../src/ui/App.test.tsx) control poll timing.

Use the [Windows environment](../../../../../README.md#run-the-windows-shell) and run from the repository root. A running app locked the usual binary, so use a separate output directory in a fresh PowerShell session.

```powershell
npm.cmd test
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo test --locked --manifest-path src/native/Cargo.toml
$env:CARGO_BUILD_BUILD_DIR = "$PWD\src\native\target"
$env:CARGO_TARGET_DIR = "$PWD\src\native\target\consistency"
npm.cmd run tauri build -- --debug --no-bundle
```

## Check

[Review](check.md).
