# G2 glass nodes - implementation

## Inputs

[Design](../../../02_design/output/m4-glass-workspace/design.md) and [check](../../../02_design/output/m4-glass-workspace/check.md).

## Result

The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) supplies saved previews and typed fields. [Layout](../../../../experiments/spatial-host/src/layout.rs) reserves square footprints. [Scene](../../../../experiments/spatial-host/src/scene.rs) projects routes and resolves nearest volume hits. [Host](../../../../experiments/spatial-host/src/host.rs) handles orbit, keyboard presets, hover and plane-relative moves. [GPU](../../../../experiments/spatial-host/src/gpu.rs) shares the [renderer](../../../../experiments/spatial-host/src/spatial_node/render.rs) and [ink](../../../../experiments/spatial-host/src/spatial_node/ink.rs) with the lab.

Follow the [build instructions](../../../../experiments/spatial-host/README.md#glass-workspace-build). In the host directory run cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. At repository root run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit. Run the standalone --smoke and [workspace.cmd](../../../../experiments/spatial-host/workspace.cmd) --smoke with KALEIDOS_FIXTURE set to the installed OSRS directory. Use the two-note fixture with --smoke --flat. The [workspace script](../../../../experiments/spatial-host/ui/workspace-smoke.js) also captures right-drag views.

## Check

[Review](check.md).
