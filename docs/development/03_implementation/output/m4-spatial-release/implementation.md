# Spatial workspace release - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-release/design.md) and [check](../../../02_design/output/m4-spatial-release/check.md).

## Result

The [build command](../../../../../package.json) compiles the embedded UI and optimized Rust host. [Workspace](../../../../../src/native/workspace.cmd) and [lab](../../../../../src/native/node-lab.cmd) now use one executable. The original release opened the read-only workspace by default. Use --workspace for the [integrated host](../../../../../src/native/src/spatial/mod.rs). Use --probe for the isolated G0 diagnostic. The [configuration](../../../../../src/native/tauri.conf.json) uses the existing desktop icon.

Build with npm.cmd run build:spatial after installing the [prerequisites](../../../../../README.md#run-the-windows-shell). Run npm.cmd test, npm.cmd run build and cargo test --locked --manifest-path src/native/Cargo.toml. Set KALEIDOS_FIXTURE to a generated test vault and repeat the Rust vault tests with -- --ignored. Use the [host checks](../../../../guides/windows.md#reproduce) and smoke modes in validation.

## Check

[Review](check.md).
