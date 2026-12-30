---
status: accepted
date: 2026-12-24
---

# 0007. Keep node IDs in a vault-local mapping file

## Context

[Shared project state](0006-shared-project-model.md) needs persistent identities. An embedded ID travels with a note but changes source bytes and travels with copies too. A mapping file keeps existing vaults and unfamiliar Markdown syntax intact.

## Decision

Store vault and node IDs only in vault metadata. Make external move reconciliation explicit. Never identify a document solely by path, title or matching bytes. [The implementation](../../src/native/src/vault/identity.rs) uses UUIDs and a versioned JSON map. History records may reference node IDs. Markdown contains no Kaleidos ID.

## Rationale and consequences

Filesystem evidence can detect many replacements, including copies with identical bytes. File identifiers can be recycled and are local to a filesystem. Editors that publish by replacement and vaults restored on another disk can require manual reconnection. Keep the map in backups. A missing map cannot be reconstructed from Markdown. A whole-vault copy carries the same vault ID, so independent project cloning will need an explicit workflow.

## Review

The owner chose a vault-local mapping file with manual reconnection on 2026-12-24. UUIDs, the JSON layout and per-note adoption are implementation choices.
