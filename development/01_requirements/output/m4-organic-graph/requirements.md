# Organic spatial graph - requirements

## Inputs

Owner request of 2026-12-27 to correct topology and simplify the interface. [M4](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria), [0009](../../../../knowledge/decisions/0009-spatial-graph.md), [0010](../../../../knowledge/decisions/0010-windows-spatial-host.md) and [placement trial](../../../04_validation/output/m4-g2-placement/validation.md).

## Result

1. Replace fixed slots with a deterministic relationship-aware rectangle layout per plane. Size previews from title, summary and properties. Separate components, honor padding, favor short direct edges, avoid intervening content and reduce crossings. Show honest isolates. Validate with actual OSRS frames and geometry tests.
2. Drag or nudge in world units, persist tracked placements locally and optionally pin. Keep unaffected positions stable through edits, additions, filters, reveal and camera changes. Preserve IDs, scope, selection and evidence.
3. Give the idle viewport most of the graph tab. Provide direct layer selection, contextual inspection, compact settings, keyboard alternatives and gesture navigation. Remove persistent zoom controls, counts of zoom percentage, completion and refresh. Keep recovery and accessible inspection reachable.
4. Document model boundaries, UI behavior, migration and test gates. Verify OSRS first meaningful plane and deeper exploration. Preserve one scene. Multi-plane visibility, cross-plane rendering, orbit, full synchronization and production adoption remain explicitly gated work.

## Check

[Review](check.md).
