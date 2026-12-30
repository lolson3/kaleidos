# G2 single-plane stepping - design

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-planes/requirements.md) and [check](../../../01_requirements/output/m4-g2-planes/check.md).

## Result

1. Compute relative depths in canonical breadth-first parent order and clamp the requested index. Use accessible step buttons. Verify counts and limits on local sample and flat fixtures.
2. Project to the chosen depth and restrict both endpoints to that level. Test same-plane evidence and filters.
3. Save the previous depth with each entered group. Encode plane steps separately from group IDs in the native history path. Restore the matching ancestor on a shorter prefix and discard skipped entries. Exercise camera, selection, previous, Back and refresh in Windows smoke.

## Check

[Review](check.md).
