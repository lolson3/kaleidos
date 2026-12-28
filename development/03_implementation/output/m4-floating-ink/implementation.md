# Floating node text - implementation

## Inputs

[Design](../../../02_design/output/m4-floating-ink/design.md) and [check](../../../02_design/output/m4-floating-ink/check.md).

## Result

[Ink](../../../../experiments/spatial-host/src/spatial_node/ink.rs) stores filtered premultiplied color and coverage. [Renderer](../../../../experiments/spatial-host/src/spatial_node/render.rs) blends labels after walls and reduces rear opacity when labels overlap. [Shader](../../../../experiments/spatial-host/src/spatial_node/node.wgsl) skips empty texels. See [lab commands](../../../../experiments/spatial-host/README.md#node-lab) and [contract](../../../../SPATIAL-NODE.md). Run cargo test --locked --offline, cargo fmt --check and cargo clippy --locked --offline --all-targets -- -D warnings in the host directory.

The shared glass material uses 7.2% opacity per face, including the top. The O key cycles through stronger tint, clear and the default.

Removed the shader clearance fade and its per-vertex reading offsets.

## Check

[Review](check.md).
