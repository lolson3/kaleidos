# M3 living history - requirements

## Inputs

The owner requested M3 after [M2](../../../04_validation/output/m2-workspace-tabs/validation.md). Use the [milestone](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria), [living documents](../../../../PROJECT.md#64-living-documents-and-reviewable-changes-core-differentiator) and [recovery constraints](../../../../PROJECT.md#7-non-functional-requirements).

## Result

1. Preserve the exact previous and saved UTF-8 contents of successful note creations, edits and restores. Opening, browsing and indexing a vault must leave it unchanged. Keep Markdown authoritative, independent of Git and graph rebuilds.
2. Show chronological activity across the vault and for a single note, scoped by session and path. Include timestamp, source, operation and revision references. Distinguish known human changes from observed external differences. Never attribute an unobserved reason.
3. Inspect a readable line diff and historic content. Confirm a restore to the original path, preserving the replaced version and the selected source revision. Handle a missing file without overwriting a concurrent creation.
4. Reject stale saves and restores. Exercise failure and interruption cases, protect vault boundaries, and document storage location, retention, recovery and external edit limitations.
5. Follow [decision 0004](../../../../knowledge/decisions/0004-note-history.md). Keep all revisions locally until explicitly removed. Separate local metadata from snapshot storage so a future provider can offload content. An unavailable snapshot must never be treated as empty content.

Each current user action changes one note. Future agent approvals, multi-file operations, inferred renames, cloud transfers and Git integration are outside this run.

## Check

The project owner approved the initial policy on 2026-12-24 with future cloud offload as a condition. [Requirements review](check.md).
