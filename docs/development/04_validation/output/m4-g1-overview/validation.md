# G1 spatial overview - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-g1-overview/requirements.md), [implementation](../../../03_implementation/output/m4-g1-overview/implementation.md) and [check](../../../03_implementation/output/m4-g1-overview/check.md).

## Result

1. On Windows DX12 the local sample workspace passed with an RTX 4090 and Microsoft Basic Render Driver. The 1007 by 559 GPU capture showed eight separated cards with titles, excerpts, properties and five directed connections. At 420 by 360 logical window size the native region remained active and the graph controls passed overflow checks. Fit is for orientation there. Zoom and pan to read. The separate untracked Alpha and Beta vault passed the flat smoke with one direct reference, preview, document tab, graph return and close. Unit coverage also includes empty input.
2. The local sample list showed the parent group requiring Resources with five contributors. Disabling rollup removed the bundle. Restoring it exposed five IDs and document buttons. The projection test checks uniqueness. Geometry tests cover 77 rectangles and gutter clearance. Camera transformations operate on a separate value with immutable scene inputs.
3. Both workspace runs passed injected native wheel, drag, Fit, block and link label picks, keyboard traversal, tabs, draft protection, device reset, cancellation and rapid re-entry. A prior run lost selection during a reset with additional pointer input. Background dragging now retains the selection. The final runs kept the selected bundle. Standalone depth readback and recovery also passed. Frontend tests (39), TypeScript, Rust tests (4), formatting and strict Clippy passed.

## Limits and next step

This is a read-only workspace trial. Title length estimates reserve one or two lines. GPU shaping and ellipses bound the text. Grid placement and five routing lanes can share segments on dense graphs. Use the inspection list for obscured links. The current implementation batches all visible card reads and polls selection. Physical IME, unequal monitor scales and another hardware GPU remain open. Review the [host proposal](../../../../decisions/0010-windows-spatial-host.md) before production adoption. G2 starts with group focus and Back.

## Workflow evaluation

Stage contracts, the delivery gate, projection tests and targeted host, scene and workspace excerpts used roughly 20k tokens across the run. The projection tests located the expected five members and avoided duplicating traversal. Two rounds of frame and smoke review exposed detail thresholds and background selection loss. Updated the stale fixed-pair instructions and resume pointer. No timed comparison with a conventional workflow.

## Check

[Review](check.md).
