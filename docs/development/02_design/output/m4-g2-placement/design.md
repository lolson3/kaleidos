# G2 placement - design

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-placement/requirements.md), [check](../../../01_requirements/output/m4-g2-placement/check.md) and [placement model](../../../../architecture/ARCHITECTURE.md#graph-projections).

## Result

1. Snap to the existing grid. Exchange occupied slots or move into a spare cell. Draw the target before release. Provide focusable directional buttons and a plane reset. Verify bounds and cancellation.
2. Keep block and link order fixed. Reposition card rectangles and labels and regenerate routes using the existing gutter solver. Check endpoint geometry and picking in tests and exercise native input in smoke.
3. Cache slot permutations by focus and plane for the session, validating the ordered IDs on reuse. Drop pending movement on capture loss, resize and plane change. Check filters, navigation and selection with the native fixtures.

## Check

[Review](check.md).
