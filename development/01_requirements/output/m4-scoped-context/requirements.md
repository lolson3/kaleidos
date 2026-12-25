# M4 scoped context - requirements

## Inputs

The owner requested continuation from [M3](../../../04_validation/output/m3-note-history/validation.md). Follow the [project brief](../../../../PROJECT.md#6-functional-requirements), [M4](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria) and [storage boundary](../../../../knowledge/decisions/0004-note-history.md).

## Result

1. Inspect a local context preview for the vault or selected notes. Include available entry documents and folder contracts along the selected paths. Avoid automatic link expansion and unrelated notes.
2. Let the user include or remove open notes, exclude suggested files, change the budget and refresh from disk. Show exact excerpts, paths, reasons, truncation and omitted sources.
3. Bound the complete serialized context, preserve Unicode and reject unsafe paths, hidden metadata and obsolete sessions. Leave files untouched. Never send preview content or collect credentials.
4. Clear selections on vault change. Keep graph and note tabs available, guard drafts and ignore stale responses.

This first M4 run is provider independent. Conversation topology, model access, provider-specific token accounting and change approval remain separate M4 decisions.

## Check

[Review](check.md).
