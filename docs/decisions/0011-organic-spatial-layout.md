---
status: proposed
date: 2026-12-27
---

# 0011. Arrange rectangular notes by relationship in one spatial scene

## Context

The owner requested organic topology and a minimal graph interface on 2026-12-27. [0009](0009-spatial-graph.md) establishes a single Rust GPU scene. [0010](0010-windows-spatial-host.md) still requires host review. The [Topology prototype](../../src/ui/graph/topology.ts) orders points by reference degree on rings. It has no rectangular collision model. The [G2 placement trial](../development/04_validation/output/m4-g2-placement/validation.md) coupled slots to camera bounds, routing, drag targets and keyboard movement. Changing the drawing style alone would preserve that constraint.

## Proposed decision

Keep projection and evidence separate from geometry. A Rust layout module takes measured bounds, occurrence IDs, membership, weighted neighbor pairs and prior world positions. It returns one set of centers per plane. Solve only affected regions, clip world paths to rectangle ports and share geometry between picking and drawing. Derive Z separately. The UI sends gestures and intent. A compact layer control, Settings and contextual inspection replace the persistent control rows.

Use stable vault and view identities for local preferences. Explicit node selection, pinned placements, camera history and reviewed conversation scope have distinct owners. A layout hint never creates a project edge or expands context. See the [spatial contract](../architecture/SPATIAL-GRAPH.md#workspace-behavior).

## Rationale and consequences

A bounded relationship-aware solver avoids continuous motion while preserving the original visual emphasis on connectivity. A deterministic warm start limits disruption to familiar neighborhoods. Rectangle constraints can force longer routes or unresolved crossings. Keep the complete relationship list accessible. Free dragging needs collision feedback and a reversible pin decision. A camera preset or filter must never run a new global packing pass.

The current experiment uses an incremental candidate search and an obstacle visibility graph. They are replaceable behind the same geometry contract. Profile worker scheduling, localized invalidation, shaping, parallel routes and storage recovery before choosing a production solver. No new rendering backend, project schema or secondary layout is required.

## Review

The owner specified the behavior. The solver, preference format and Windows host are implementation proposals. Compare [layout evidence](../development/04_validation/output/m4-organic-graph/validation.md) with the delivery gates before production integration.

[0013](0013-spatial-readability.md) updates parent guides, contextual emphasis and projected text thresholds for G2.
