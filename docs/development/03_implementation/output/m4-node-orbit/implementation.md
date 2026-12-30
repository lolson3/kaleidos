# Node lab orbit - implementation

## Inputs

[Design](../../../02_design/output/m4-node-orbit/design.md) and [check](../../../02_design/output/m4-node-orbit/check.md).

## Result

[Native input](../../../../../src/native/src/spatial/node_lab/window.rs) feeds the [lab camera](../../../../../src/native/src/spatial/node_lab.rs). The [centered primitive](../../../../../src/native/src/spatial/spatial_node/mod.rs) reuses two reading densities. The [shader](../../../../../src/native/src/spatial/spatial_node/node.wgsl) masks each shell over its own sheet. See [contract](../../../../architecture/SPATIAL-NODE.md) and [0012](../../../../decisions/0012-spatial-node.md).

Repeat the [lab build, smoke and capture commands](../../../../guides/windows.md#node-lab). In src/native run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. Compare top, side, off-preset and linked views.

## Check

[Review](check.md).
