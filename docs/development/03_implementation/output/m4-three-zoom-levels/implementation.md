# Three semantic zoom levels - implementation

## Inputs

[Design](../../../02_design/output/m4-three-zoom-levels/design.md) and [check](../../../02_design/output/m4-three-zoom-levels/check.md).

## Result

[Ink](../../../../../src/native/src/spatial/spatial_node/ink.rs) exposes exactly three pages. [Rendering](../../../../../src/native/src/spatial/spatial_node/render.rs) always submits the reading sheet and changes page at 194 and 330 projected pixels. [Node Lab](../../../../../src/native/src/spatial/node_lab.rs) captures the same note at all three levels. See [contract](../../../../architecture/SPATIAL-NODE.md). Run cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings in src/native. Build both launcher targets, then run node-lab.cmd --node-captures and workspace.cmd --smoke against the local fixture.

## Check

[Review](check.md).
