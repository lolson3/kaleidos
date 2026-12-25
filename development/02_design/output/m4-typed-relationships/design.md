# Typed relationships - design

## Inputs

[Requirements](../../../01_requirements/output/m4-typed-relationships/requirements.md), [check](../../../01_requirements/output/m4-typed-relationships/check.md) and [identity policy](../../../../knowledge/decisions/0007-vault-local-identity.md).

## Result

Use a versioned vault-local relationships.json separate from the identity map. Each relationship holds an immutable ordered triple, UUID and chronological human revisions. A removal appends an inactive revision. Restoration reactivates the same ID. Keep one document for atomic publication of state and history, with bounded reads and writes. This is a first implementation choice.

Use the existing writer lock. Verify the reviewed vault, relationship file fingerprint, both current paths and ID evidence before publishing. Missing endpoints remain stored. Bad data blocks edits without blocking ordinary graph reads. Index returns a separate relationship snapshot. A manual card form previews the directed sentence, updates the snapshot after success and leaves Markdown untouched.

Verify end-to-end changes with temporary vaults, stale review, reconnect, duplicates and damaged files. Test the card and graph with mocked commands and repeat the full build.

## Check

[Review](check.md).
