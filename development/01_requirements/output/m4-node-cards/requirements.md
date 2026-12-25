# Read-only graph cards - requirements

## Inputs

The owner asked to continue from [identity-aware navigation](../../../04_validation/output/m4-identity-navigation/validation.md). Follow [graph requirements](../../../../PROJECT.md#62-graph-and-navigation) and [vault identity](../../../../knowledge/decisions/0007-vault-local-identity.md).

## Result

1. Inspect a selected graph node in place with mouse or keyboard. Show its saved title, bounded readable excerpt, path, tracking status and directed connections. Support untracked and empty notes.
2. Keep default click-to-open, zoom, search, filtering, tab state and backlinks. Allow navigation from the card and refresh after edits.
3. Resolve tracked IDs safely, handle missing notes and stale replies, and keep inspection local and read-only. Test with real temporary files and mocked UI.

Full semantic zoom, editable cards, typed properties and AI-generated summaries are deferred.

## Check

[Review](check.md).
