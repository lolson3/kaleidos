# G0 asynchronous recovery - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-async-recovery/requirements.md), [implementation](../../../03_implementation/output/m4-async-recovery/implementation.md) and [check](../../../03_implementation/output/m4-async-recovery/check.md).

## Result

All four Windows debug smoke runs exited successfully. The table measures the first reset per run in milliseconds. Worker time includes dispatch. UI time covers the completion callback through presentation, excluding initial device teardown.

| DX12 device | Mode | Worker and dispatch | UI | Frames before and after |
| --- | --- | ---: | ---: | --- |
| RTX 4090 | Workspace | 1428 | 88 | 25 to 26 |
| Microsoft Basic Render Driver | Workspace | 1369 | 72 | 25 to 26 |
| RTX 4090 | Standalone | 1342 | 63 | 54 to 55 |
| Microsoft Basic Render Driver | Standalone | 1343 | 55 | 54 to 55 |

1. Both workspace runs handled a resize while preparing. The [synchronous trial](../m4-spatial-recovery/validation.md) spent about 1.4 seconds on window setup. Preparation still takes over a second. Binding still spans several frame intervals. Source review confirmed a single frame retry and an explicit failure state. No forced replacement failure or real driver reset was tested.
2. Each workspace retained selection and latest geometry. Switching to a note discarded work at frame 26. Returning presented frame 27. Rapid re-entry rejected the old result at 27 and a fresh job presented frame 28. Closing the vault discarded the pending result at 28. Discards logged 0 ms at integer resolution after moving disposal to a worker. Draft checks passed. A missing host is guarded by inspection only.
3. Both standalone resets presented once. Formatting, strict Clippy and three Rust tests passed. The two-block trial leaves full OSRS layout, physical keyboard and IME, mixed monitor scales and additional hardware open. Review [0010](../../../../knowledge/decisions/0010-windows-spatial-host.md) before production integration.

## Workflow evaluation

The four stage contracts, prior recovery record, spatial specification, decision and targeted host and UI sources provided roughly tens of thousands of tokens of context. The prior record supplied a direct baseline. Two smoke iterations exposed disposal cost and checked its correction. Updated the stale synchronous recovery description and resume pointer. No timed conventional comparison.

## Check

[Review](check.md).
