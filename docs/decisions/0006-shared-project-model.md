---
status: accepted
date: 2026-12-24
---

# 0006. One shared project per vault

## Context

The [context inspector](../development/04_validation/output/m4-scoped-context/validation.md) previews saved files. Persistent discussions and edits need a way to identify the same work across turns, moves and views. A file path can change or be reused. A transcript can contain competing conclusions.

## Decision

The vault holds current project knowledge in stable nodes, structured properties, typed relationships and optional canonical Markdown documents. Start with one document per document-bearing node. Rich cards at different zoom levels, document tabs and multiple layouts share those entities.

Adopt conversation option C. One conversation type has configurable Global, Selection or Subgraph focus. Every scope can discover relevant permitted context across the vault. Distinguish global, explicit and discovered sources. Keep addressable message branches independent of project revisions. Connect discussions and nodes many-to-many by role, support navigation in both directions and make the discussion overlay optional. Promotion is an explicit project change.

Adopt autonomy option C. Configure permissions per vault and require approval for every AI modification by default. Check reading, transmission and writing independently of focus. Review structured changes in place. Attribute reversible changesets to their source messages or actions and retain history through restoration.

## Rationale and consequences

This lets users explore alternatives safely and resume from current facts in a fresh conversation. It requires durable bindings across file moves, conflict detection and evidence of which changes actually landed. [Automatic history](0004-note-history.md) continues to protect Markdown bodies. Other authored facts need equivalent protection. [Provider choice](0005-first-model-provider.md) remains independent of vault identity and permissions.

The [brief](../PROJECT.md) defines the interactions and delivery boundaries. The [logical schema](../architecture/ARCHITECTURE.md) proposes how to preserve those guarantees without requiring project forks, a graph database or a particular serialization.

## Review

The project owner specified both option C choices and the shared model on 2026-12-24. Physical storage, detailed interaction choices and delivery order remain proposals.
