# Pointer-targeted keyboard pan - implementation

## Inputs

[Design](../../../02_design/output/m4-hover-pan/design.md) and [check](../../../02_design/output/m4-hover-pan/check.md).

## Result

The [viewport](../../../../experiments/spatial-host/ui/workspace.jsx) forwards [eligible keys](../../../../experiments/spatial-host/ui/pan.js) to the [native child](../../../../experiments/spatial-host/src/host.rs). Check active window, visibility and cursor hit before transferring focus. A released first key still produces a short tap. [Motion](../../../../experiments/spatial-host/src/motion.rs) uses 35 ms acceleration and 25 ms braking time constants. Repaint on demand through WM_PAINT while moving. [FIFO presentation](../../../../experiments/spatial-host/src/gpu.rs) limits queued frames. Mouse and keyboard share camera coordinates.

In experiments/spatial-host run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. Rebuild with ../../node_modules/.bin/vite.cmd build ui --outDir ../dist --emptyOutDir and cargo build --locked --offline --target-dir target/g2-worker. Use workspace.cmd --smoke with KALEIDOS_FIXTURE pointing to the OSRS sample. See [smoke checks](../../../../experiments/spatial-host/ui/workspace-smoke.js) and [manual steps](../../../../experiments/spatial-host/README.md).

## Check

[Review](check.md).
