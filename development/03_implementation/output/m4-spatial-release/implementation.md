# Spatial workspace release - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-release/design.md) and [check](../../../02_design/output/m4-spatial-release/check.md).

## Result

The [build command](../../../../package.json) compiles the embedded UI and optimized Rust host. [Workspace](../../../../experiments/spatial-host/workspace.cmd) and [lab](../../../../experiments/spatial-host/node-lab.cmd) now use one executable. The [entry point](../../../../experiments/spatial-host/src/main.rs) opens the read-only workspace by default. Use --probe for the isolated G0 diagnostic. The [configuration](../../../../experiments/spatial-host/tauri.conf.json) uses the existing desktop icon.

Build with npm.cmd run build:spatial after installing the [prerequisites](../../../../README.md#run-the-windows-shell). Run npm.cmd test, npm.cmd run build and cargo test --locked --manifest-path src-tauri/Cargo.toml. Set KALEIDOS_FIXTURE to the installed disposable OSRS example and repeat the Rust vault tests with -- --ignored. Use the [host checks](../../../../experiments/spatial-host/README.md#reproduce) and smoke modes in validation.

## Check

[Review](check.md).
