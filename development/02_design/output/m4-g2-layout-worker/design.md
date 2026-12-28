# G2 background layout - design

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-layout-worker/requirements.md) and [check](../../../01_requirements/output/m4-g2-layout-worker/check.md).

## Result

1. A single Rust worker owns the placement store and derives scenes from immutable planes. Separate geometry generations from the bounds sequence. Coalesce superseded read requests, guard publication on the UI thread and use latest bounds, camera and selection. Hide stale content while changing planes. Verify with delayed native requests and Rust tests.
2. Queue movement deltas, pins and reflow in order, even when a newer request supersedes presentation. Drain writes at process exit. Preserve saved conflicting coordinates until explicitly resolved and test competing pins. Use a fresh temporary preferences directory for an OSRS close and reopen.
3. Keep HWND, GPU and input on the window thread. Expose layout readiness separately from device loss. Run both Windows fixtures, Rust checks and the existing frontend suite.

## Check

[Review](check.md).
