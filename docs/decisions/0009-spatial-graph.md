---
status: accepted
date: 2026-12-25
---

# 0009. One spatial graph with a Rust GPU renderer

## Context

The [previous projection decision](0008-graph-projections.md) protected canonical identity and evidence. Its implementation splits readable content from spatial topology. Separate layouts make perspective changes lose spatial correspondence and require duplicate interaction work.

## Decision

Supersede the separate interface and renderer direction in 0008. Preserve its pure projection, identity, contributor and placement rules. Use one spatial scene of informational blocks on parallel abstraction planes. Orthographic top-down is the initial camera. Side and isometric orientations reuse the same placements, routes, selection and drawing pipeline. Require a Rust GPU foundation from the first production slice. Keep React for application controls and editing under [0003](0003-desktop-stack.md).

## Rationale and consequences

Camera motion can change apparent detail without moving an entity. The project model remains usable without a GPU. Native composition, font quality and input ownership need [a Windows integration experiment](../architecture/SPATIAL-GRAPH.md#rust-integration-evaluation). No library or host is approved by this decision. Retire the two transitional graph interfaces at feature parity.

## Review

The owner directed this architectural correction on 2026-12-25. The [delivery gates](../architecture/SPATIAL-GRAPH.md#delivery-gates) and root framing convention are implementation proposals.
