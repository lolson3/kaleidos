# Spatial host prototype - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-host/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-host/implementation.md) and [check](../../../03_implementation/output/m4-spatial-host/check.md).

## Result

**Continue the native host experiment. Keep adoption open.** A sibling viewport works in a minimal Windows shell. This approach avoids paying for frame copies to React and keeps the current editor stack. It requires coordinating two native regions and currently depends on the unstable child WebView API. A separate application window would avoid that integration question without testing the required workspace.

1. Tested locked Tauri 2.13.1, Wry 0.58.2, wgpu 30.0.2 and glyphon 0.12.0 in a debug build. The NVIDIA GeForce RTX 4090 used DX12, driver 32.0.16.2124. The [captured frame](g0-frame.png) shows readable equipment and shard labels, a direction arrow and clipped connection. Pixel samples confirm occlusion under the upper block. The unit test covered both blocks, the edge and misses at three sizes plus a zero-sized viewport.
2. The final --smoke run returned 0 after 81 frames. At 150% scale the panel and child widths added up to the window width before and after resize. Hide/show, minimize/restore, synthetic native edge picks, focus leaving the child after Tab, explicit device destruction and recreation with selection retained, and explicit child teardown passed. The probe owns its own window and loads no vault.
3. Timings below use three batches of 24 frames each. Startup took 1574 ms and recreation took 1481 ms including font setup. Native click dispatch through present submission took 2.01 and 1.35 ms. These are host measurements on a tiny scene. They exclude physical input and scanout latency.

| Viewport | CPU through present p50 | p95 |
| --- | --- | --- |
| 1092 x 960 | 0.92 ms | 1.58 ms |
| 582 x 645 | 0.83 ms | 1.02 ms |
| 582 x 645 after recreation | 0.74 ms | 2.69 ms |

### Remaining G0 checks

Run the [manual protocol](../../../../experiments/spatial-host/README.md#manual-checks) for real keyboard and pointer input, dialog coverage and monitor transitions. The captured texture cannot verify desktop composition. Hiding the child approximates tab switches. Test the actual shell, moving bounds and draft preservation next. Measure asynchronous startup and error recovery on another adapter. Device destruction exercises explicit reconstruction only. Spontaneous device loss and oblique text are unverified. Hold G1 adoption until the host decision is recorded.

### Workflow review

The four stage contracts, spatial gate, lockfiles, native SDK sources and glyphon sample were relevant. Roughly 12k tokens of excerpts and diagnostics. The existing integration guide correctly flagged the child webview constraint. Added a reproduction guide, one test frame and four checked handoffs. No independent resume or time comparison.

## Check

[Review](check.md).
