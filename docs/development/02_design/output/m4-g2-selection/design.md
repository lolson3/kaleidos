# G2 multi-selection - design

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-selection/requirements.md) and [check](../../../01_requirements/output/m4-g2-selection/check.md).

## Result

1. Maintain a Rust set of block IDs apart from the inspection cursor. Draw a persistent outline and a Ctrl-drag rectangle. Test rectangle intersection, toggle, link exclusion and injected native input.
2. Return sorted IDs with the existing inspection poll. React joins against all nodes and visible cards for review. Exercise hidden counts, removal and restoration in workspace smoke.
3. Carry the set through layouts for the same session only. Clear on teardown and mark absent bindings unavailable. Check close and flat vault behavior. Use the locked JSON serializer for the internal inspection response.

## Check

[Review](check.md).
