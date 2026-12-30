# G2 placement - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-placement/design.md) and [check](../../../02_design/output/m4-g2-placement/check.md).

## Result

[Scene geometry](../../../../../src/native/src/spatial/scene.rs) uses grid slots for card positions before routing. The [host](../../../../../src/native/src/spatial/host.rs) manages drag capture, placement history, commands and inspection. [GPU drawing](../../../../../src/native/src/spatial/gpu.rs) adds a destination outline. The [inspector](../../../../../src/ui/spatial/workspace.jsx) and [styles](../../../../../src/ui/spatial/workspace.css) provide row and column feedback, directional buttons and reset.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Follow the [host guide](../../../../guides/windows.md) for Vite, locked Cargo build, fmt, test, strict Clippy and the [local sample and flat workspace smoke](../../../../../src/ui/spatial/workspace-smoke.js). Check target/debug/g2-placement.png after the flat run.

## Check

[Review](check.md).
