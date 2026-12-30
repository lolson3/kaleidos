# M4 scoped context - implementation

## Inputs

[Design](../../../02_design/output/m4-scoped-context/design.md), [check](../../../02_design/output/m4-scoped-context/check.md) and [provider choice](../../../../decisions/0005-first-model-provider.md).

## Result

[Assembly](../../../../../src/native/src/vault/context.rs) uses the [vault](../../../../../src/native/src/vault.rs) through a [read-only command](../../../../../src/native/src/main.rs). The [inspector](../../../../../src/ui/ContextInspector.tsx) integrates with [browser state](../../../../../src/ui/VaultBrowser.tsx) and [styles](../../../../../src/ui/style.css). See [usage](../../../../guides/desktop.md#inspect-local-context), [Rust fixtures](../../../../../src/native/src/vault/context/tests.rs) and [UI tests](../../../../../src/ui/App.test.tsx).

In a fresh PowerShell session with the [Windows environment](../../../../../README.md#run-the-windows-shell), run these checks. The default executable was running, so the review build has its own directory.

```powershell
npm.cmd test
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --locked --manifest-path src/native/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src/native/Cargo.toml
$env:CARGO_BUILD_BUILD_DIR = "$PWD\src\native\target"
$env:CARGO_TARGET_DIR = "$PWD\src\native\target\context-inspector"
npm.cmd run tauri build -- --debug --no-bundle
```

For the desktop check, use a disposable copy of the Notes fixture with root AGENTS.md and PROJECT.md plus Field/CONTEXT.md. Open Field/Log.md and select Context inspector. Verify the four sources and exclude the entry file.

## Check

[Review](check.md).
