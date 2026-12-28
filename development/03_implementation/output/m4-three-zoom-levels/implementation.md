# Three semantic zoom levels - implementation

## Inputs

[Design](../../../02_design/output/m4-three-zoom-levels/design.md) and [check](../../../02_design/output/m4-three-zoom-levels/check.md).

## Result

[Ink](../../../../experiments/spatial-host/src/spatial_node/ink.rs) exposes exactly three pages. [Rendering](../../../../experiments/spatial-host/src/spatial_node/render.rs) always submits the reading sheet and changes page at 194 and 330 projected pixels. [Node Lab](../../../../experiments/spatial-host/src/node_lab.rs) captures the same note at all three levels. See [contract](../../../../SPATIAL-NODE.md). Run cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings in experiments/spatial-host. Build both launcher targets, then run node-lab.cmd --node-captures and workspace.cmd --smoke against the OSRS fixture.

## Check

[Review](check.md).
