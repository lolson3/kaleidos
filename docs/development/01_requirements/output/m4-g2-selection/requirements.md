# G2 multi-selection - requirements

## Inputs

User continuation of [M4](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria), [G2](../../../../architecture/SPATIAL-GRAPH.md#workspace-behavior) and [plane handoff](../../../04_validation/output/m4-g2-planes/validation.md).

## Result

1. Choose multiple blocks using Ctrl+click, keyboard, inspector or additive marquee. Indicate membership separately from inspection. Never select bundle IDs.
2. Retain the first note and the second note across navigation, document return and refresh. Show total and hidden counts and a review list with individual removal and clear.
3. Keep selections local to a vault session. Flag missing IDs without guessing replacements. No context submission, vault writes or production cutover.

## Check

[Review](check.md).
