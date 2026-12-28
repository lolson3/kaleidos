# G2 placement - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-placement/design.md) and [check](../../../02_design/output/m4-g2-placement/check.md).

## Result

[Scene geometry](../../../../experiments/spatial-host/src/scene.rs) uses grid slots for card positions before routing. The [host](../../../../experiments/spatial-host/src/host.rs) manages drag capture, placement history, commands and inspection. [GPU drawing](../../../../experiments/spatial-host/src/gpu.rs) adds a destination outline. The [inspector](../../../../experiments/spatial-host/ui/workspace.jsx) and [styles](../../../../experiments/spatial-host/ui/workspace.css) provide row and column feedback, directional buttons and reset.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow the [host guide](../../../../experiments/spatial-host/README.md) for Vite, locked Cargo build, fmt, test, strict Clippy and the [OSRS and flat workspace smoke](../../../../experiments/spatial-host/ui/workspace-smoke.js). Check target/debug/g2-placement.png after the flat run.

## Check

[Review](check.md).
