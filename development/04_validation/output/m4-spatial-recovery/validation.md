# G0 adapter and recovery trial - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-recovery/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-recovery/implementation.md) and [check](../../../03_implementation/output/m4-spatial-recovery/check.md).

## Result

1. Windows exposed three adapter entries on one GPU and the CPU. Standalone and workspace smoke passed on the RTX 4090 (DX12 driver 32.0.16.2124) and Microsoft Basic Render Driver (DX12 software 10.0.26100.10248). Forcing the RTX Vulkan entry returned an unsupported-surface diagnostic and exit 1. The default run selected DX12. This is a host compatibility result for this machine.
2. Each successful smoke run destroyed the device deliberately, marked it lost and rebuilt on the next draw. The host submitted one replacement frame with selection intact. The unit test caps retry at one, checks reconfiguration and propagates other errors. Real driver failure and surface loss were not induced. Both probe tests passed along with formatting, Clippy and the locked build.
3. The workspace checked native focus, injected Up and Down selection, Tab return, simulated composition start and end and WebView pixel ratios 1.0, 1.25, 1.5 and 2.0. The test verified the child rectangle and picked the edge after zoom changes. Two physical monitors both used 150% scale. Unequal physical DPI, physical keyboard and IME composition, and a second hardware GPU remain unverified.

| Debug trial | Standalone p50 / p95 | Workspace rebuild on UI thread |
| --- | --- | --- |
| RTX 4090 DX12 | 0.72 / 1.77 ms | 1421 ms |
| Microsoft software DX12 | 5.04 / 5.89 ms | 1377 ms |

Times come from the first 24 CPU-to-present submissions at 1092 by 960 with explicit adapter selection. The recovery column comes from the workspace runs at 681 by 277, using automatic hardware selection and explicit software selection respectively. These samples do not describe full-scene performance.

### Recommendation

Review [0010](../../../../knowledge/decisions/0010-windows-spatial-host.md). Continue with DX12 as the primary Windows candidate. Next move recovery work off the UI thread and verify that a tab switch or vault close during recovery cannot revive an obsolete surface. Leave production adoption open.

### Workflow review

The prior trial, gate, GPU and input sources and test commands supplied the resume path. Roughly 9k tokens of excerpts and diagnostics. The guide needed adapter and recovery instructions. Four checked handoffs and a proposed host record leave the next experiment discoverable. No independent timing comparison.

## Check

[Review](check.md).
