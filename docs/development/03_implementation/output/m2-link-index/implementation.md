# M2 link index - implementation

## Inputs

[Design](../../../02_design/output/m2-link-index/design.md) and [check](../../../02_design/output/m2-link-index/check.md).

## Result

The [index and fixtures](../../../../../src/native/src/vault/index.rs) use [shared link normalization](../../../../../src/native/src/vault/links.rs), [vault sessions](../../../../../src/native/src/vault.rs) and [Markdown dependencies](../../../../../src/native/Cargo.toml) pinned in [Cargo.lock](../../../../../src/native/Cargo.lock). [Commands](../../../../../src/native/src/main.rs) expose a cancellable scan. [Graph and backlinks](../../../../../src/ui/Graph.tsx) use [browser navigation](../../../../../src/ui/VaultBrowser.tsx) and [graph styles](../../../../../src/ui/style.css). See [UI tests](../../../../../src/ui/App.test.tsx) and [usage](../../../../guides/desktop.md#explore-the-graph).

From the repository root, use the [Windows toolchain setup](../../../../../README.md#run-the-windows-shell) then run these checks.

```powershell
npm.cmd test
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo test --locked --manifest-path src/native/Cargo.toml
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

## Check

[Review](check.md).
