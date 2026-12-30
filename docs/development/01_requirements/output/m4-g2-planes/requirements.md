# G2 single-plane stepping - requirements

## Inputs

User continuation of [M4](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria), [G2](../../../../architecture/SPATIAL-GRAPH.md#delivery-gates) and the [focus handoff](../../../04_validation/output/m4-g2-focus/validation.md).

## Result

1. Previous and Next display one depth of peers within the current focus. Show current and total planes, disable unavailable steps and keep the breadcrumb unchanged.
2. Draw only connections between displayed blocks. Keep contributor identities and filter behavior. Flat graphs have one plane.
3. Enter a group from a deeper plane. Back restores its parent plane, selection and camera even after stepping inside the group. Refresh returns to the first plane. Leave production and multiple-plane rendering out of scope.

## Check

[Review](check.md).
