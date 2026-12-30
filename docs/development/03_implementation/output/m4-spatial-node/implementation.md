# Spatial node primitive - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-node/design.md) and [check](../../../02_design/output/m4-spatial-node/check.md).

## Result

- [Local frames and picking](../../../../../src/native/src/spatial/spatial_node/mod.rs), [ink](../../../../../src/native/src/spatial/spatial_node/ink.rs), [GPU passes](../../../../../src/native/src/spatial/spatial_node/render.rs) and [shader](../../../../../src/native/src/spatial/spatial_node/node.wgsl) implement the [rendering contract](../../../../architecture/SPATIAL-NODE.md).
- [Lab](../../../../../src/native/src/spatial/node_lab.rs) and [window](../../../../../src/native/src/spatial/node_lab/window.rs) enter through explicit [launch flags](../../../../../src/native/src/spatial/mod.rs). The sample atlas, links and placements are fixed. Existing workspace modes and project storage are outside the trial.
- [0012](../../../../decisions/0012-spatial-node.md), [architecture](../../../../architecture/ARCHITECTURE.md), [interface and roadmap](../../../../architecture/SPATIAL-GRAPH.md) and [brief](../../../../PROJECT.md) put visual review before wider G2 work.

Repeat the [build and capture steps](../../../../guides/windows.md#node-lab). Run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings in src/native. From the repository root run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Compare the three orientations, states, compact and long text, overlap, opacity and network views.

## Check

[Review](check.md).
