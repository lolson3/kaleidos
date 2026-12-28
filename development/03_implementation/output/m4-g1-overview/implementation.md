# G1 spatial overview - implementation

## Inputs

[Design](../../../02_design/output/m4-g1-overview/design.md) and [check](../../../02_design/output/m4-g1-overview/check.md).

## Result

The [overview adapter](../../../../src/graph/overview.ts) derives a frame and same-plane bundles from the existing projection. [Tests](../../../../src/graph/projection.test.tsx) cover contributor identity, filtering, flat graphs and empty input. The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) reads cards through the existing vault command, sends the visible plane and retains original members for inspection and document navigation.

The [Rust scene](../../../../experiments/spatial-host/src/scene.rs) owns geometry, routes, orthographic transforms and picking. The [host](../../../../experiments/spatial-host/src/host.rs) keeps the camera and selection across device recreation. The [GPU adapter](../../../../experiments/spatial-host/src/gpu.rs) caches shaped text until a scene change and clips each field. Serde and cosmic-text are direct dependencies of the experiment using versions already in its lockfile.

Run `npm.cmd test` and `node_modules/.bin/tsc.cmd --noEmit` at root. In experiments/spatial-host run `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, and `cargo test --locked --offline`. Use the [probe instructions](../../../../experiments/spatial-host/README.md) for Vite, Cargo and [native smoke](../../../../experiments/spatial-host/ui/workspace-smoke.js) on OSRS and the two-note flat fixture. Also run standalone for depth and recovery.

## Check

[Review](check.md).
