# Spatial host prototype - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-host/design.md) and [check](../../../02_design/output/m4-spatial-host/check.md).

## Result

The [standalone package](../../../../guides/windows.md) contains a [Tauri entry point](../../../../../src/native/src/spatial/mod.rs), [child window](../../../../../src/native/src/spatial/host.rs), [sample and picks](../../../../../src/native/src/spatial/scene.rs), [GPU renderer](../../../../../src/native/src/spatial/gpu.rs), [shader](../../../../../src/native/src/spatial/block.wgsl) and [React controls](../../../../../src/ui/spatial/main.js). Follow its reproduction commands for Vite, locked Cargo build, formatting, Clippy, unit test and --smoke.

The first run exposed a missing display handle. A later run showed an exit-time thread-local destruction panic. Supplied the Windows display handle and explicitly released host state before destroying the child or exiting Tauri. Smoke now captures the native frame once, checks depth samples and exercises forced device recreation before teardown.

## Check

[Review](check.md).
