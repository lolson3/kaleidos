# Spatial graph readability - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-readability/design.md) and [check](../../../02_design/output/m4-spatial-readability/check.md).

## Result

[0013](../../../../knowledge/decisions/0013-spatial-readability.md) records the proposal. [Projection](../../../../src/graph/spatial.ts) prepares display fields, placement weights and scope representatives. [VaultBrowser](../../../../src/VaultBrowser.tsx) passes explicit context keys into [workspace controls](../../../../experiments/spatial-host/ui/workspace.jsx). [Emphasis](../../../../experiments/spatial-host/src/emphasis.rs) derives two hops from visible links. [Scene](../../../../experiments/spatial-host/src/scene.rs) and [GPU](../../../../experiments/spatial-host/src/gpu.rs) share label eligibility. [Worker](../../../../experiments/spatial-host/src/layout_worker.rs) resolves saved guides for the [solver](../../../../experiments/spatial-host/src/layout.rs). [Ink](../../../../experiments/spatial-host/src/spatial_node/ink.rs) and [renderer](../../../../experiments/spatial-host/src/spatial_node/render.rs) share camera-aware bands. The workspace retains density by identity.

From the repository run npm test, node_modules/.bin/tsc.cmd --noEmit and node fixtures/spatial.mjs. In experiments/spatial-host run cargo fmt --check, cargo test --locked --offline, cargo clippy --locked --offline --all-targets -- -D warnings, ../../node_modules/.bin/vite.cmd build ui --outDir ../dist --emptyOutDir and cargo build --locked --offline --target-dir target/g2-worker. Run target/g2-worker/debug/kaleidos-spatial-host.exe --node-captures. Run workspace.cmd --smoke with KALEIDOS_FIXTURE set to the OSRS test vault, adding --flat for the two-note fixture or --spatial for each [generated vault](../../../../fixtures/spatial.mjs). See the [test driver](../../../../experiments/spatial-host/ui/workspace-smoke.js).

## Check

[Review](check.md).
