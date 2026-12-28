# G2 single-plane stepping - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-planes/design.md) and [check](../../../02_design/output/m4-g2-planes/check.md).

## Result

[Overview](../../../../src/graph/overview.ts) computes relative depth and keeps peer links. [Projection tests](../../../../src/graph/projection.test.tsx) cover OSRS, bounds and forests. [Workspace](../../../../experiments/spatial-host/ui/workspace.jsx) and [styles](../../../../experiments/spatial-host/ui/workspace.css) expose step controls. The [host](../../../../experiments/spatial-host/src/host.rs) returns to the saved prefix on Back.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [host guide](../../../../experiments/spatial-host/README.md) for Vite, Cargo build, fmt, test, strict Clippy and both [workspace smoke](../../../../experiments/spatial-host/ui/workspace-smoke.js) fixtures.

## Check

[Review](check.md).
