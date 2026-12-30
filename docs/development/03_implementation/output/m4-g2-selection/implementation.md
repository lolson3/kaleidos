# G2 multi-selection - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-selection/design.md) and [check](../../../02_design/output/m4-g2-selection/check.md).

## Result

The [scene](../../../../../src/native/src/spatial/scene.rs) stores an ordered set of block IDs. The [Windows host](../../../../../src/native/src/spatial/host.rs) handles Ctrl-click, Ctrl-drag and Space, transfers the set between layouts within one session and returns it with inspection data via serde_json. The [GPU renderer](../../../../../src/native/src/spatial/gpu.rs) draws blue borders and the live marquee. [Workspace controls](../../../../../src/ui/spatial/workspace.jsx) and [styles](../../../../../src/ui/spatial/workspace.css) show membership and review paths.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow the [host guide](../../../../guides/windows.md) for the Vite build, locked Cargo build, tests, fmt and strict Clippy. Run both [smoke fixtures](../../../../../src/ui/spatial/workspace-smoke.js) and inspect the flat GPU capture.

## Check

[Review](check.md).
