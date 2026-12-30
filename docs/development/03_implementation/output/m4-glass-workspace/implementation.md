# G2 glass nodes - implementation

## Inputs

[Design](../../../02_design/output/m4-glass-workspace/design.md) and [check](../../../02_design/output/m4-glass-workspace/check.md).

## Result

The [workspace](../../../../../src/ui/spatial/workspace.jsx) supplies saved previews and typed fields. [Layout](../../../../../src/native/src/spatial/layout.rs) reserves square footprints. [Scene](../../../../../src/native/src/spatial/scene.rs) projects routes and resolves nearest volume hits. [Host](../../../../../src/native/src/spatial/host.rs) handles orbit, keyboard presets, hover and plane-relative moves. [GPU](../../../../../src/native/src/spatial/gpu.rs) shares the [renderer](../../../../../src/native/src/spatial/spatial_node/render.rs) and [ink](../../../../../src/native/src/spatial/spatial_node/ink.rs) with the lab.

Follow the [build instructions](../../../../guides/windows.md#glass-workspace-build). In the host directory run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. At repository root run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Run the standalone --smoke and [workspace.cmd](../../../../../src/native/workspace.cmd) --smoke with KALEIDOS_FIXTURE set to a generated test vault. Use the two-note fixture with --smoke --flat. The [workspace script](../../../../../src/ui/spatial/workspace-smoke.js) also captures right-drag views.

## Check

[Review](check.md).
