---
status: superseded
date: 2026-12-25
---

# 0008. Derive visual layers from the shared project graph

Superseded by [0009](0009-spatial-graph.md) for the interface and rendering direction. Its projection invariants carry forward.

## Context

The original ring joins relationships to paths, reduces them to display labels, ranks notes and draws SVG in the same component. Its edge labels cannot explain which facts a collapsed group represents. An early test fixture assigned a single parent and level for its default atlas. Neither representation is authoritative for future views. A shared resource can belong to several groups, and authored containment can cycle.

## Decision

Keep semantic IDs, directed relationships and document ownership in the [shared project](0006-shared-project-model.md). Each view chooses its hierarchy, focus, expansion, level limits, filters and detail. [Project visible representatives and their underlying connections](../architecture/ARCHITECTURE.md#graph-projections) before layout. Compute dimensions and positions per occurrence. Convert geometry to renderer primitives at the boundary. Side and perspective implementations can reuse the same evidence and choose their own camera and placement.

## Rationale and consequences

A user can change viewpoint without changing project history. Selecting one display parent per node in a given projection keeps counts unambiguous. Alternate memberships remain traversable relationships. Recompute aggregates after a change. Never write them as authored connections. An adapter must resolve an individual underlying record before any edit.

## Review

The owner directed this separation on 2026-12-25. The initial breadth-first hierarchy, session-only views, card sizes and rendering choices are implementation decisions. Persistent arrangements, simultaneous alternate placements and 3D interaction remain future work.
