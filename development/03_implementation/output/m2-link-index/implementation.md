# M2 link index - implementation

## Inputs

[Design](../../../02_design/output/m2-link-index/design.md) and [check](../../../02_design/output/m2-link-index/check.md).

## Result

The [index and fixtures](../../../../src-tauri/src/vault/index.rs) use [shared link normalization](../../../../src-tauri/src/vault/links.rs), [vault sessions](../../../../src-tauri/src/vault.rs) and [Markdown dependencies](../../../../src-tauri/Cargo.toml) pinned in [Cargo.lock](../../../../src-tauri/Cargo.lock). [Commands](../../../../src-tauri/src/main.rs) expose a cancellable scan. [Graph and backlinks](../../../../src/Graph.tsx) use [browser navigation](../../../../src/VaultBrowser.tsx) and [graph styles](../../../../src/style.css). See [UI tests](../../../../src/App.test.tsx) and [usage](../../../../README.md#explore-the-graph).

From the repository root, use the [Windows toolchain setup](../../../../README.md#run-the-windows-shell) then run these checks.

```powershell
npm.cmd test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --debug --no-bundle
git diff --check
```

## Check

[Review](check.md).
