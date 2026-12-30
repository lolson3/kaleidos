# G2 background layout - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-layout-worker/requirements.md), [implementation](../../../03_implementation/output/m4-g2-layout-worker/implementation.md) and [check](../../../03_implementation/output/m4-g2-layout-worker/check.md).

## Result

1. The local sample trial held the layout worker for 800 ms. After toggling requires, the window reported Arranging and confirmed stale content was hidden. Restoring the filter returned the original scene key. Unit tests canceled a solve before commit and discarded superseded display requests. Resize, modal, draft protection, tab return, layer jumps and asynchronous GPU recovery also passed.
2. The trial pinned the parent group, closed the tracked local vault and reopened it in the same process with a fresh session. The pin and exact coordinates survived. Explicit selection was empty. Smoke used temporary disk preferences. Separate Rust tests preserved three ordered moves plus a pin across session replacement, drained a pending pin at shutdown and kept conflicting pin coordinates on disk through reflow until explicit unpin.
3. Windows DX12 on RTX 4090 passed standalone, local sample and Alpha/Beta runs. All exited zero with Smoke pass. Flat checks included drag, Escape, filtering, reflow and nudge. Current-build scope is the experimental host. No production adoption or project schema change.

## Remaining evidence

Reopen is a vault session test. Full application restart and crash recovery remain separate. Cancellation is cooperative between placement candidates and routes. No large-vault latency bound has been established. Next verify shaped measurement under incremental edits.

## Workflow evaluation

The organic trial, active stage contracts, host, worker, solver and smoke excerpts used approximately 18k tokens. The resume pointer identified the correct run. Two local sample passes verified the fixture and then the scene-keyed inspector. Updated obsolete synchronous I/O and memory-only smoke instructions. No timed comparison.

## Check

[Review](check.md).
