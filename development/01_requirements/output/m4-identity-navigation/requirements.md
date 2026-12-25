# Identity-aware navigation - requirements

## Inputs

The owner asked to proceed with [identity-aware navigation](../../../04_validation/output/m4-node-identity/validation.md). Preserve [manual reconnection](../../../../knowledge/decisions/0007-vault-local-identity.md).

## Result

1. Adopt an open tab without losing its explicit selection. Reconnect a moved note and merge duplicate tabs by ID, retaining order, selection and current folder.
2. Resolve tracked activations and preview inputs against current verified bindings. Reject disconnected IDs even if another file now occupies the original location. Use the new folder for guidance.
3. Keep drafts intact and reject stale tracked saves. Maintain path-only notes, tab close, graph state, exclusions and vault isolation.

Scope is session navigation and local previews. No automatic reconnect, persistent tabs, link rewriting or model calls.

## Check

[Review](check.md).
