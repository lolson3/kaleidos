# Pointer-targeted keyboard pan - implementation

## Inputs

[Design](../../../02_design/output/m4-hover-pan/design.md) and [check](../../../02_design/output/m4-hover-pan/check.md).

## Result

The [viewport](../../../../../src/ui/spatial/workspace.jsx) forwards [eligible keys](../../../../../src/ui/spatial/pan.js) to the [native child](../../../../../src/native/src/spatial/host.rs). Check active window, visibility and cursor hit before transferring focus. A released first key still produces a short tap. [Motion](../../../../../src/native/src/spatial/motion.rs) uses 35 ms acceleration and 25 ms braking time constants. Repaint on demand through WM_PAINT while moving. [FIFO presentation](../../../../../src/native/src/spatial/gpu.rs) limits queued frames. Mouse and keyboard share camera coordinates.

In src/native run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. Rebuild with ../../node_modules/.bin/vite.cmd build ui --outDir ../dist --emptyOutDir and cargo build --locked --offline --target-dir target/g2-worker. Use workspace.cmd --smoke with KALEIDOS_FIXTURE pointing to the local sample. See [smoke checks](../../../../../src/ui/spatial/workspace-smoke.js) and [manual steps](../../../../guides/windows.md).

## Check

[Review](check.md).
