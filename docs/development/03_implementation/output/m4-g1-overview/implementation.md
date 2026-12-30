# G1 spatial overview - implementation

## Inputs

[Design](../../../02_design/output/m4-g1-overview/design.md) and [check](../../../02_design/output/m4-g1-overview/check.md).

## Result

The [overview adapter](../../../../../src/ui/graph/overview.ts) derives a frame and same-plane bundles from the existing projection. [Tests](../../../../../src/ui/graph/projection.test.tsx) cover contributor identity, filtering, flat graphs and empty input. The [workspace](../../../../../src/ui/spatial/workspace.jsx) reads cards through the existing vault command, sends the visible plane and retains original members for inspection and document navigation.

The [Rust scene](../../../../../src/native/src/spatial/scene.rs) owns geometry, routes, orthographic transforms and picking. The [host](../../../../../src/native/src/spatial/host.rs) keeps the camera and selection across device recreation. The [GPU adapter](../../../../../src/native/src/spatial/gpu.rs) caches shaped text until a scene change and clips each field. Serde and cosmic-text are direct dependencies of the experiment using versions already in its lockfile.

Run `npm.cmd test` and `node_modules/.bin/tsc.cmd --noEmit` at root. In src/native run `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, and `cargo test --locked --offline`. Use the [probe instructions](../../../../guides/windows.md) for Vite, Cargo and [native smoke](../../../../../src/ui/spatial/workspace-smoke.js) on local sample and the two-note flat fixture. Also run standalone for depth and recovery.

## Check

[Review](check.md).
