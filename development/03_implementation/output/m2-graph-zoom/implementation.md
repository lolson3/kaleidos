# M2 graph zoom - implementation

## Inputs

[Design](../../../02_design/output/m2-graph-zoom/design.md) and [check](../../../02_design/output/m2-graph-zoom/check.md).

## Result

[Graph viewport](../../../../src/Graph.tsx), [controls](../../../../src/style.css), [UI tests](../../../../src/App.test.tsx) and [usage](../../../../README.md#explore-the-graph). Use the [Windows environment](../../../../README.md#run-the-windows-shell) in a fresh PowerShell session. A running app occupied the default build path.

```powershell
npm.cmd test
cargo test --locked --manifest-path src-tauri/Cargo.toml
$env:CARGO_BUILD_BUILD_DIR = "$PWD\src-tauri\target"
$env:CARGO_TARGET_DIR = "$PWD\src-tauri\target\graph-zoom"
npm.cmd run tauri build -- --debug --no-bundle
```

## Check

[Review](check.md).
