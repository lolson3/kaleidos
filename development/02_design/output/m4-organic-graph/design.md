# Organic spatial graph - design

## Inputs

[Requirements](../../../01_requirements/output/m4-organic-graph/requirements.md), [check](../../../01_requirements/output/m4-organic-graph/check.md) and [Rust direction](../../../../knowledge/decisions/0009-spatial-graph.md).

## Result

1. The original TypeScript topology orders points by reference degree on rings. The Rust trial couples grid slots to measurements, routes, drag, Fit, history and tests. Retain projection, Rust scene, wgpu, text atlas and native host. Replace slots with stable world centers. Score candidate positions around weighted neighbors with sibling affinity, collision exclusions and crossing costs. Test geometry and inspect real frames.
2. Store view-local placements by vault, focus, relative level and ID. Prefer pinned and surviving coordinates, reserve actual rectangles, and relocate only conflicts. Persist tracked layout data in app-local storage. Keep unverified keys session-local. Route and pick the same boundary-clipped segments. Verify pinning, persistence, edits and movement.
3. Use a direct layer chooser, one collapsible settings region and contextual details within existing native bounds. Exercise keyboard, selection, dialogs, filters and camera through Windows smoke. Verify idle viewport dimensions.
4. Update the brief, architecture, spatial specification, decision library and next run. Keep multiple simultaneous layers and 3D camera controls in G3. Define production gates for asynchronous solving, shaped measurement, synchronization, accessibility and density.

## Check

[Review](check.md).
