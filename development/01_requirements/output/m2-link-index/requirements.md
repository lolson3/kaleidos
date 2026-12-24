# M2 link index - requirements

## Inputs

The owner requested M2 following [M1](../../../04_validation/output/m1-vault-consistency/validation.md). Use [graph navigation](../../../../PROJECT.md#62-graph-and-navigation), [local operation](../../../../PROJECT.md#7-non-functional-requirements) and the [milestone](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria).

## Result

1. Rebuild a directed index from the selected vault without changing source files. Include isolated Markdown notes and deduplicate links. Respect vault boundaries and report skipped or unresolved items.
2. Open the graph, search paths, pan, zoom, highlight the current note and filter to its incoming, outgoing or combined neighborhood. Select a node to open its note.
3. Inspect and follow backlinks from a note, including across folders. Preserve editor guards and isolate vault switches.
4. Rebuild after external changes and reopen after saves. Keep scanning off the UI thread, allow cancellation and ignore obsolete results.

This run covers explicit local links only. Inferred relationships, durable history, agent context and a permanent rendering or storage technology choice remain outside M2.

## Check

[Review](check.md).
