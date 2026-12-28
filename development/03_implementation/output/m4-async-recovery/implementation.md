# G0 asynchronous recovery - implementation

## Inputs

[Design](../../../02_design/output/m4-async-recovery/design.md) and [check](../../../02_design/output/m4-async-recovery/check.md).

## Result

[GPU preparation](../../../../experiments/spatial-host/src/gpu.rs) matches the lost adapter on a worker. The [host](../../../../experiments/spatial-host/src/host.rs) keeps the HWND, checks visibility, binds and retries once. [Recovery](../../../../experiments/spatial-host/src/recovery.rs) coalesces requests, invalidates hidden work and queues a fresh attempt on rapid re-entry. Cancelled resources drop on a worker. Failure waits for explicit retry.

The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) and [standalone panel](../../../../experiments/spatial-host/ui/panel.jsx) share a [bounded wait](../../../../experiments/spatial-host/ui/recovery.js). The [workspace smoke](../../../../experiments/spatial-host/ui/workspace-smoke.js) exercises resize, switching tabs, returning and closing the vault during recovery.

Run `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings` and `cargo test --locked --offline` in experiments/spatial-host. Follow the [build and smoke instructions](../../../../experiments/spatial-host/README.md) for both modes on hardware and software DX12. Inspect Recovery lines for UI time and frame counts. The reset is deliberate device destruction on a two-block scene.

## Check

[Review](check.md).
