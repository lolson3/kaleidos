# Spatial graph readability - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-readability/design.md) and [check](../../../02_design/output/m4-spatial-readability/check.md).

## Result

[0013](../../../../decisions/0013-spatial-readability.md) records the proposal. [Projection](../../../../../src/ui/graph/spatial.ts) prepares display fields, placement weights and scope representatives. [VaultBrowser](../../../../../src/ui/VaultBrowser.tsx) passes explicit context keys into [workspace controls](../../../../../src/ui/spatial/workspace.jsx). [Emphasis](../../../../../src/native/src/spatial/emphasis.rs) derives two hops from visible links. [Scene](../../../../../src/native/src/spatial/scene.rs) and [GPU](../../../../../src/native/src/spatial/gpu.rs) share label eligibility. [Worker](../../../../../src/native/src/spatial/layout_worker.rs) resolves saved guides for the [solver](../../../../../src/native/src/spatial/layout.rs). [Ink](../../../../../src/native/src/spatial/spatial_node/ink.rs) and [renderer](../../../../../src/native/src/spatial/spatial_node/render.rs) share camera-aware bands. The workspace retains density by identity.

From the repository run npm test, node_modules/.bin/tsc.cmd --noEmit and node vaults/spatial.mjs. In src/native run cargo fmt --check, cargo test --locked --offline, cargo clippy --locked --offline --all-targets -- -D warnings, ../../node_modules/.bin/vite.cmd build ui --outDir ../dist --emptyOutDir and cargo build --locked --offline --target-dir target/g2-worker. Run target/g2-worker/debug/kaleidos.exe --node-captures. Run workspace.cmd --smoke with KALEIDOS_FIXTURE set to the local sample test vault, adding --flat for the two-note fixture or --spatial for each [generated vault](../../../../../vaults/spatial.mjs). See the [test driver](../../../../../src/ui/spatial/workspace-smoke.js).

## Check

[Review](check.md).
