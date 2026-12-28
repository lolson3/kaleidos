---
status: proposed
date: 2026-12-27
---

# 0013. Use project relationships for placement and view context for emphasis

## Context

The [stack](../../development/04_validation/output/m4-layer-stack/validation.md) exposes competing routes and small text. Independent placement lacks alignment with known parent positions. The current context source is the workspace context selection.

## Proposed decision

Keep canonical connections and complete evidence in the snapshot. Derive separate layout inputs before display filtering and a reversible visual neighborhood after filtering. Highlight visible ancestors of hidden scope members without changing selected IDs. A filtered view has no authority over agent retrieval.

Use the [XY solver](../../experiments/spatial-host/src/layout.rs) to attract new placements toward known upper-plane centers and connected neighbors. Accept only clear footprints. Treat each saved center as stable until local repair or explicit reflow. Derive elevation solely from semantic depth. Use projected reading area to choose text density in the [one volume](../../SPATIAL-NODE.md) with sample-level clipping.

## Rationale and consequences

This refines [0011](0011-organic-spatial-layout.md) and [0012](0012-spatial-node.md). Parent guides replace isolated plane seeding when coordinates exist. [Three zoom levels](../../development/04_validation/output/m4-three-zoom-levels/validation.md) retain the title at every distance and add type and status before the full preview. A bounded force pass is reproducible and cancellable. Fixed placements can limit the improvement in edge crossings. Distant titles can become too small to read. Keep the inspector and full note accessible.

## Review

Proposed for the G2 workspace. See [validation](../../development/04_validation/output/m4-spatial-readability/validation.md) before production adoption.
