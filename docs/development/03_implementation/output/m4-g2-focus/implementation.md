# G2 group navigation - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-focus/design.md) and [check](../../../02_design/output/m4-g2-focus/check.md).

## Result

[Overview](../../../../../src/ui/graph/overview.ts) projects the canonical tree. [Tests](../../../../../src/ui/graph/projection.test.tsx) cover nesting and cycles. [Workspace](../../../../../src/ui/spatial/workspace.jsx) and [styles](../../../../../src/ui/spatial/workspace.css) provide group navigation and separate document titles. The [plane](../../../../../src/native/src/spatial/scene.rs) carries a request-scoped path. The [host](../../../../../src/native/src/spatial/host.rs) retains ancestor cameras and selected IDs and tags inspection results with the scene key.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow [host instructions](../../../../guides/windows.md) for Vite, Cargo checks and both local sample and flat [workspace runs](../../../../../src/ui/spatial/workspace-smoke.js).

## Check

[Review](check.md).
