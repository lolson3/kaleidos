# Organic spatial graph - implementation

## Inputs

[Design](../../../02_design/output/m4-organic-graph/design.md) and [check](../../../02_design/output/m4-organic-graph/check.md).

## Result

The [brief](../../../../PROJECT.md), [architecture](../../../../ARCHITECTURE.md), [spatial contract](../../../../SPATIAL-GRAPH.md), [proposal](../../../../knowledge/decisions/0011-organic-spatial-layout.md) and [workflow](../../../CONTEXT.md) distinguish the required UI from the proposed implementation and production gates.

The experimental [layout](../../../../experiments/spatial-host/src/layout.rs) and [scene](../../../../experiments/spatial-host/src/scene.rs) compute world bounds, centers, clipped routes and picks. [Placement storage](../../../../experiments/spatial-host/src/placements.rs) saves tracked view preferences. [Host](../../../../experiments/spatial-host/src/host.rs) owns gestures and [GPU drawing](../../../../experiments/spatial-host/src/gpu.rs) uses the shared segments. The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) and [styles](../../../../experiments/spatial-host/ui/workspace.css) use a single row with contextual actions.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [guide](../../../../experiments/spatial-host/README.md) for Vite, locked offline Cargo build, fmt, test, strict Clippy and [Windows trials](../../../../experiments/spatial-host/ui/workspace-smoke.js). An existing process held the default executable. Used CARGO_BUILD_BUILD_DIR set to the host target directory and cargo build --locked --offline --target-dir target/organic. Run that copy for both fixtures.

## Check

[Review](check.md).
