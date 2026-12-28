# G0 adapter and recovery trial - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-recovery/design.md) and [check](../../../02_design/output/m4-spatial-recovery/check.md).

## Result

- The [entry point](../../../../experiments/spatial-host/src/main.rs) and [GPU adapter](../../../../experiments/spatial-host/src/gpu.rs) support listing and forcing adapters. Presentation results distinguish successful frames, stale configuration and loss. A callback signals device loss.
- The [host](../../../../experiments/spatial-host/src/host.rs) owns the one-retry policy and keyboard controls. The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) shows composition status. Its [script](../../../../experiments/spatial-host/ui/workspace-smoke.js) checks focus, navigation, scale changes and recovery.
- Follow the [build and adapter instructions](../../../../experiments/spatial-host/README.md#reproduce). Run default and forced smoke modes, check explicit unsupported devices, and compare reported IDs and frame timings. See [proposal 0010](../../../../knowledge/decisions/0010-windows-spatial-host.md).

## Check

[Review](check.md).
