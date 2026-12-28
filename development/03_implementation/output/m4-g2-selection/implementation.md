# G2 multi-selection - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-selection/design.md) and [check](../../../02_design/output/m4-g2-selection/check.md).

## Result

The [scene](../../../../experiments/spatial-host/src/scene.rs) stores an ordered set of block IDs. The [Windows host](../../../../experiments/spatial-host/src/host.rs) handles Ctrl-click, Ctrl-drag and Space, transfers the set between layouts within one session and returns it with inspection data via serde_json. The [GPU renderer](../../../../experiments/spatial-host/src/gpu.rs) draws blue borders and the live marquee. [Workspace controls](../../../../experiments/spatial-host/ui/workspace.jsx) and [styles](../../../../experiments/spatial-host/ui/workspace.css) show membership and review paths.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow the [host guide](../../../../experiments/spatial-host/README.md) for the Vite build, locked Cargo build, tests, fmt and strict Clippy. Run both [smoke fixtures](../../../../experiments/spatial-host/ui/workspace-smoke.js) and inspect the flat GPU capture.

## Check

[Review](check.md).
