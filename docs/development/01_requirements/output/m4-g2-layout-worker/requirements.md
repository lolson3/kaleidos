# G2 background layout - requirements

## Inputs

User request to continue G2 after the [organic trial](../../../04_validation/output/m4-organic-graph/validation.md). [M4](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria), [G2 sequence](../../../../architecture/SPATIAL-GRAPH.md#implementation-sequence-after-the-organic-trial) and [0011](../../../../decisions/0011-organic-spatial-layout.md).

## Result

1. Keep layout, routing and placement I/O off the native UI thread. A pending request must allow window commands, resizing and tab switches. Only the current session and generation may publish geometry.
2. Serialize accepted changes. Preserve pins, user selection and camera when changes overlap. Check a tracked local sample close and reopen with an isolated preference file and prevent pin conflicts from silently overwriting saved intent.
3. Keep Windows recovery, keyboard, editor and flat graph flows intact. Retain the existing projection and renderer. Shaped bounds and automatic indexing are subsequent G2 work.

## Check

[Review](check.md).
