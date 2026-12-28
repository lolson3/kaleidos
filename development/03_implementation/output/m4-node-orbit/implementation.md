# Node lab orbit - implementation

## Inputs

[Design](../../../02_design/output/m4-node-orbit/design.md) and [check](../../../02_design/output/m4-node-orbit/check.md).

## Result

[Native input](../../../../experiments/spatial-host/src/node_lab/window.rs) feeds the [lab camera](../../../../experiments/spatial-host/src/node_lab.rs). The [centered primitive](../../../../experiments/spatial-host/src/spatial_node/mod.rs) reuses two reading densities. The [shader](../../../../experiments/spatial-host/src/spatial_node/node.wgsl) masks each shell over its own sheet. See [contract](../../../../SPATIAL-NODE.md) and [0012](../../../../knowledge/decisions/0012-spatial-node.md).

Repeat the [lab build, smoke and capture commands](../../../../experiments/spatial-host/README.md#node-lab). In experiments/spatial-host run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. Compare top, side, off-preset and linked views.

## Check

[Review](check.md).
