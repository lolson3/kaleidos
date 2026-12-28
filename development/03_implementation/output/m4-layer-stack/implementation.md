# Layer navigation and visibility - implementation

## Inputs

[Design](../../../02_design/output/m4-layer-stack/design.md) and [check](../../../02_design/output/m4-layer-stack/check.md).

## Result

The [projection](../../../../src/graph/overview.ts) and [selector](../../../../experiments/spatial-host/ui/workspace.jsx) combine meaningful levels while retaining each plane's saved layout. Shift-wheel steps through All layers and individual layers. Ordinary scrolling zooms. The [native host](../../../../experiments/spatial-host/src/host.rs) accumulates partial wheel ticks and drives [smooth movement](../../../../experiments/spatial-host/src/motion.rs) from held keys and elapsed time.

The [scene](../../../../experiments/spatial-host/src/scene.rs) shares world positions for fit, orbit, routing and nearest picking. The [renderer](../../../../experiments/spatial-host/src/spatial_node/render.rs) uses depth and stencil to isolate the nearest glass volume and suppresses a rear label when a nearer volume intersects its projected reading area. Distant cubes show titles only. The [workspace smoke test](../../../../experiments/spatial-host/ui/workspace-smoke.js) exercises the native input path.

## Check

[Review](check.md).
