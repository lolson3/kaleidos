# G0 asynchronous recovery - requirements

## Inputs

Owner request to continue G0 after the [device loss trial](../../../04_validation/output/m4-spatial-recovery/validation.md). Preserve the [workspace contract](../../../../architecture/SPATIAL-GRAPH.md#rust-integration-evaluation).

## Result

1. Move expensive recovery work off the window thread. Keep HWND operations and final presentation there. Bound retries and report failures.
2. Keep selection and current layout when valid. A hidden graph, closed vault or destroyed host must reject stale recovery completions. Keep the existing two-block G0 scope.
3. Verify responsiveness with a window command during recovery. Exercise tab and vault cancellation, successful recovery on DX12 hardware and software and the standalone regression path. Record timing limits.

## Check

[Review](check.md).
