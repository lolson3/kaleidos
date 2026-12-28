---
status: proposed
date: 2026-12-27
---

# 0012. Project one spatial node from every viewpoint

## Context

[0009](0009-spatial-graph.md) calls for one Rust scene. The original [G2 experiment](../../experiments/spatial-host/src/gpu.rs) combined XY rectangles with screen-aligned glyphs. Raising the rectangles leaves those glyphs detached from the face. [0011](0011-organic-spatial-layout.md) still governs arrangement and the minimal workspace.

## Proposed decision

Give each view occurrence a six-face volume, a centered camera-facing reading plane, local UVs and named face ports. Shape bounded text once per density into surface textures and project them with geometry. Keep text upright through orbit. The owner identified navigation as the purpose of depth, so one readable identity replaces separate wall labels. Resolve ports and nearest hits against the same frame. Use [the contract](../../SPATIAL-NODE.md) in the lab and G2 workspace.

## Rationale and consequences

The overhead footprint still fits a rectangle solver. The camera basis keeps text readable while stable face coordinates preserve link endpoints. Transparent glyph coverage leaves the shell visible between letters. The [layer trial](../../development/04_validation/output/m4-layer-stack/validation.md) replaces fading with nearest-volume depth and stencil coverage and the [clipping revision](../../development/04_validation/output/m4-ink-clipping/validation.md) applies that coverage to individual glyph samples. This keeps exposed ink visible during camera movement. A sample atlas and sorted faces cost memory and have overlap limits. Require a bounded cache and broader overlap tests before general use. Preserve model identities and saved arrangement semantics.

## Review

On 2026-12-27 the owner requested adoption of the [floating ink design](../../development/04_validation/output/m4-floating-ink/validation.md) in the [G2 app](../../development/04_validation/output/m4-glass-workspace/validation.md). The production host decision remains open.

[0013](0013-spatial-readability.md) updates parent guides, contextual emphasis and projected text thresholds for G2.
