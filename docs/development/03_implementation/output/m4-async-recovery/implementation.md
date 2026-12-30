# G0 asynchronous recovery - implementation

## Inputs

[Design](../../../02_design/output/m4-async-recovery/design.md) and [check](../../../02_design/output/m4-async-recovery/check.md).

## Result

[GPU preparation](../../../../../src/native/src/spatial/gpu.rs) matches the lost adapter on a worker. The [host](../../../../../src/native/src/spatial/host.rs) keeps the HWND, checks visibility, binds and retries once. [Recovery](../../../../../src/native/src/spatial/recovery.rs) coalesces requests, invalidates hidden work and queues a fresh attempt on rapid re-entry. Cancelled resources drop on a worker. Failure waits for explicit retry.

The [workspace](../../../../../src/ui/spatial/workspace.jsx) and [standalone panel](../../../../../src/ui/spatial/panel.jsx) share a [bounded wait](../../../../../src/ui/spatial/recovery.js). The [workspace smoke](../../../../../src/ui/spatial/workspace-smoke.js) exercises resize, switching tabs, returning and closing the vault during recovery.

Run `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings` and `cargo test --locked --offline` in src/native. Follow the [build and smoke instructions](../../../../guides/windows.md) for both modes on hardware and software DX12. Inspect Recovery lines for UI time and frame counts. The reset is deliberate device destruction on a two-block scene.

## Check

[Review](check.md).
