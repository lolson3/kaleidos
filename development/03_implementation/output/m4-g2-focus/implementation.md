# G2 group navigation - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-focus/design.md) and [check](../../../02_design/output/m4-g2-focus/check.md).

## Result

[Overview](../../../../src/graph/overview.ts) projects the canonical tree. [Tests](../../../../src/graph/projection.test.tsx) cover nesting and cycles. [Workspace](../../../../experiments/spatial-host/ui/workspace.jsx) and [styles](../../../../experiments/spatial-host/ui/workspace.css) provide group navigation and separate document titles. The [plane](../../../../experiments/spatial-host/src/scene.rs) carries a request-scoped path. The [host](../../../../experiments/spatial-host/src/host.rs) retains ancestor cameras and selected IDs and tags inspection results with the scene key.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow [host instructions](../../../../experiments/spatial-host/README.md) for Vite, Cargo checks and both OSRS and flat [workspace runs](../../../../experiments/spatial-host/ui/workspace-smoke.js).

## Check

[Review](check.md).
