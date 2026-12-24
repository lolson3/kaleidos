# M1 vault consistency - implementation

## Inputs

[Design](../../../02_design/output/m1-vault-consistency/design.md) and [check](../../../02_design/output/m1-vault-consistency/check.md).

## Result

[Vault browser](../../../../src/VaultBrowser.tsx) polls and navigates from the [preview](../../../../src/Editor.tsx) with [inline link styles](../../../../src/style.css). The [Tauri command](../../../../src-tauri/src/main.rs) delegates to the [resolver and reopen test](../../../../src-tauri/src/vault/links.rs). [Vault tests](../../../../src-tauri/src/vault.rs) simulate replacement after staging. [UI tests](../../../../src/App.test.tsx) control poll timing.

Use the [Windows environment](../../../../README.md#run-the-windows-shell) and run from the repository root. A running app locked the usual binary, so use a separate output directory in a fresh PowerShell session.

```powershell
npm.cmd test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml
$env:CARGO_BUILD_BUILD_DIR = "$PWD\src-tauri\target"
$env:CARGO_TARGET_DIR = "$PWD\src-tauri\target\consistency"
npm.cmd run tauri build -- --debug --no-bundle
```

## Check

[Review](check.md).
