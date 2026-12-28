# Spatial node primitive - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-node/design.md) and [check](../../../02_design/output/m4-spatial-node/check.md).

## Result

- [Local frames and picking](../../../../experiments/spatial-host/src/spatial_node/mod.rs), [ink](../../../../experiments/spatial-host/src/spatial_node/ink.rs), [GPU passes](../../../../experiments/spatial-host/src/spatial_node/render.rs) and [shader](../../../../experiments/spatial-host/src/spatial_node/node.wgsl) implement the [rendering contract](../../../../SPATIAL-NODE.md).
- [Lab](../../../../experiments/spatial-host/src/node_lab.rs) and [window](../../../../experiments/spatial-host/src/node_lab/window.rs) enter through explicit [launch flags](../../../../experiments/spatial-host/src/main.rs). The sample atlas, links and placements are fixed. Existing workspace modes and project storage are outside the trial.
- [0012](../../../../knowledge/decisions/0012-spatial-node.md), [architecture](../../../../ARCHITECTURE.md), [interface and roadmap](../../../../SPATIAL-GRAPH.md) and [brief](../../../../PROJECT.md) put visual review before wider G2 work.

Repeat the [build and capture steps](../../../../experiments/spatial-host/README.md#node-lab). Run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings in experiments/spatial-host. From the repository root run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Compare the three orientations, states, compact and long text, overlap, opacity and network views.

## Check

[Review](check.md).
