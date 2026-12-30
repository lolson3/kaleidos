# G2 single-plane stepping - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-planes/design.md) and [check](../../../02_design/output/m4-g2-planes/check.md).

## Result

[Overview](../../../../../src/ui/graph/overview.ts) computes relative depth and keeps peer links. [Projection tests](../../../../../src/ui/graph/projection.test.tsx) cover local sample, bounds and forests. [Workspace](../../../../../src/ui/spatial/workspace.jsx) and [styles](../../../../../src/ui/spatial/workspace.css) expose step controls. The [host](../../../../../src/native/src/spatial/host.rs) returns to the saved prefix on Back.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [host guide](../../../../guides/windows.md) for Vite, Cargo build, fmt, test, strict Clippy and both [workspace smoke](../../../../../src/ui/spatial/workspace-smoke.js) fixtures.

## Check

[Review](check.md).
