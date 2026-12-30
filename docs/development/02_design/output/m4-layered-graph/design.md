# Layered graph projections - design

## Inputs

[Requirements](../../../01_requirements/output/m4-layered-graph/requirements.md) and [check](../../../01_requirements/output/m4-layered-graph/check.md). Review PROJECT.md §6.2, ARCHITECTURE.md, the graph component and the sample model.

## Result

The current ring mixes path lookup, edge grouping, filtering and layout in React. It discards edge IDs. The offline canvas has one fixed parent and level. Existing containment permits cycles. Revise specs first, then normalize index facts into a renderer-free snapshot. Derive an acyclic display forest per root and hierarchy policy while retaining all underlying relationships.

Map each hidden endpoint to one visible ancestor. Partition filtered edges by directed endpoints and kind with source evidence. Keep internal and outside-focus edges distinct. Place measured rectangles in independent bands and adapt to HTML cards and SVG links. Reuse verified card reads. Preserve the separate topology view. Keep per-root view settings in memory. Verify with projection, geometry, UI and installed fixture tests.

## Check

[Review](check.md).
