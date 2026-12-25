# Spatial host prototype - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-host/design.md) and [check](../../../02_design/output/m4-spatial-host/check.md).

## Result

The [standalone package](../../../../experiments/spatial-host/README.md) contains a [Tauri entry point](../../../../experiments/spatial-host/src/main.rs), [child window](../../../../experiments/spatial-host/src/host.rs), [sample and picks](../../../../experiments/spatial-host/src/scene.rs), [GPU renderer](../../../../experiments/spatial-host/src/gpu.rs), [shader](../../../../experiments/spatial-host/src/block.wgsl) and [React controls](../../../../experiments/spatial-host/ui/main.jsx). Follow its reproduction commands for Vite, locked Cargo build, formatting, Clippy, unit test and --smoke.

The first run exposed a missing display handle. A later run showed an exit-time thread-local destruction panic. Supplied the Windows display handle and explicitly released host state before destroying the child or exiting Tauri. Smoke now captures the native frame once, checks depth samples and exercises forced device recreation before teardown.

## Check

[Review](check.md).
