# Organic spatial graph - implementation

## Inputs

[Design](../../../02_design/output/m4-organic-graph/design.md) and [check](../../../02_design/output/m4-organic-graph/check.md).

## Result

The [brief](../../../../PROJECT.md), [architecture](../../../../architecture/ARCHITECTURE.md), [spatial contract](../../../../architecture/SPATIAL-GRAPH.md), [proposal](../../../../decisions/0011-organic-spatial-layout.md) and [workflow](../../../CONTEXT.md) distinguish the required UI from the proposed implementation and production gates.

The experimental [layout](../../../../../src/native/src/spatial/layout.rs) and [scene](../../../../../src/native/src/spatial/scene.rs) compute world bounds, centers, clipped routes and picks. [Placement storage](../../../../../src/native/src/spatial/placements.rs) saves tracked view preferences. [Host](../../../../../src/native/src/spatial/host.rs) owns gestures and [GPU drawing](../../../../../src/native/src/spatial/gpu.rs) uses the shared segments. The [workspace](../../../../../src/ui/spatial/workspace.jsx) and [styles](../../../../../src/ui/spatial/workspace.css) use a single row with contextual actions.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [guide](../../../../guides/windows.md) for Vite, locked offline Cargo build, fmt, test, strict Clippy and [Windows trials](../../../../../src/ui/spatial/workspace-smoke.js). An existing process held the default executable. Used CARGO_BUILD_BUILD_DIR set to the host target directory and cargo build --locked --offline --target-dir target/organic. Run that copy for both fixtures.

## Check

[Review](check.md).
