# G0 adapter and recovery trial - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-recovery/design.md) and [check](../../../02_design/output/m4-spatial-recovery/check.md).

## Result

- The [entry point](../../../../../src/native/src/spatial/mod.rs) and [GPU adapter](../../../../../src/native/src/spatial/gpu.rs) support listing and forcing adapters. Presentation results distinguish successful frames, stale configuration and loss. A callback signals device loss.
- The [host](../../../../../src/native/src/spatial/host.rs) owns the one-retry policy and keyboard controls. The [workspace](../../../../../src/ui/spatial/workspace.jsx) shows composition status. Its [script](../../../../../src/ui/spatial/workspace-smoke.js) checks focus, navigation, scale changes and recovery.
- Follow the [build and adapter instructions](../../../../guides/windows.md#reproduce). Run default and forced smoke modes, check explicit unsupported devices, and compare reported IDs and frame timings. See [proposal 0010](../../../../decisions/0010-windows-spatial-host.md).

## Check

[Review](check.md).
