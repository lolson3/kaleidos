# Typed relationships - requirements

## Inputs

Continue from [node cards](../../../04_validation/output/m4-node-cards/validation.md), following [0006](../../../../decisions/0006-shared-project-model.md) and the [logical schema](../../../../architecture/ARCHITECTURE.md#project-graph-and-views).

## Result

1. Explicitly add a directed requires, depends on, constrains or contains relationship between two verified, distinct nodes. Keep authored meaning separate from Markdown and allow multiple predicates between a pair.
2. Show direction in both cards and the graph. Navigate to the other endpoint and include authored connections in graph filters.
3. Review additions, removals and restorations before applying. Preserve history, IDs and direction after reload, index rebuild and confirmed moves. Reject stale, disconnected and duplicate operations.
4. Keep plain vaults read-only until explicit writes. Test failure and recovery, isolate sessions, preserve untracked browsing and existing links. Defer agent proposals, transitive inference and batch edits.

## Check

[Review](check.md).
