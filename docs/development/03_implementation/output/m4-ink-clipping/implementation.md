# Partial text occlusion - implementation

## Inputs

[Design](../../../02_design/output/m4-ink-clipping/design.md) and [check](../../../02_design/output/m4-ink-clipping/check.md).

## Result

The [renderer](../../../../../src/native/src/spatial/spatial_node/render.rs) submits ink for every cube in view. The nearest shell stencil masks each sample. [Node Lab](../../../../../src/native/src/spatial/node_lab.rs) replaces the two whole-label policy tests with GPU comparisons. See the [specification](../../../../architecture/SPATIAL-NODE.md) and [decision](../../../../decisions/0012-spatial-node.md).

From src/native run cargo fmt --check, cargo test --locked --offline, cargo clippy --locked --offline --all-targets -- -D warnings and cargo build --locked --offline --target-dir target/g2-worker. Run target/g2-worker/debug/kaleidos.exe --node-captures and workspace.cmd --smoke with KALEIDOS_FIXTURE pointing to the local fixture.

## Check

[Review](check.md).
