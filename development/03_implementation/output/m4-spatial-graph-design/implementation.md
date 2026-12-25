# Unified spatial graph - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-graph-design/design.md) and [check](../../../02_design/output/m4-spatial-graph-design/check.md).

## Result

- Revised [product requirements and sequencing](../../../../PROJECT.md), [logical schema and IPC](../../../../ARCHITECTURE.md) and the [workspace map](../../../../CONTEXT.md). [0009](../../../../knowledge/decisions/0009-spatial-graph.md) replaces the interface direction of [0008](../../../../knowledge/decisions/0008-graph-projections.md) in the [decision log](../../../../knowledge/decisions/CONTEXT.md).
- Added [spatial interface, evaluation and delivery gates](../../../../SPATIAL-GRAPH.md). Updated the [current build guide](../../../../README.md#explore-the-graph), [fixture guide](../../../../fixtures/osrs/README.md#walk-the-graph) and [next run](../../../CONTEXT.md#current-work).
- Run npm.cmd run vault:check and git diff --check. In [model.json](../../../../fixtures/osrs/model.json) count account children and recursively count requires edges between equipment and resources, then crystal equipment and shards. Compare references to authored roles. Check relative links, headings and supersession. No application or dependency changes.

## Check

[Review](check.md).
