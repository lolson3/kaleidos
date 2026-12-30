# Organic spatial graph - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-organic-graph/requirements.md), [implementation](../../../03_implementation/output/m4-organic-graph/implementation.md) and [check](../../../03_implementation/output/m4-organic-graph/check.md).

## Result

On 2026-12-27 the experimental Windows workspace completed the local sample and Alpha/Beta trials on an NVIDIA GeForce RTX 4090 via DX12. Both exited zero with Smoke pass. The locally retained captures are native framebuffer readbacks. They exclude the WebView controls.

1. local sample overview shows eight rectangular previews around connected neighbors. The first review with references hidden left three groups isolated. Showing actual references as light arrows connects all eight without inventing predicates. Typed routes retain color, labels and direction. the parent group to Resources still has five unique contributors. The smoke checks enforced 46 world units of rectangle clearance with rounding tolerance and checked every segment against unrelated cards with a five-unit margin. Crossings remain, especially among references. No optimal crossing count is claimed.
2. Layer two and layer three show 29 and 39 peers. Larger compact titles replaced tiny text on mostly empty rectangles. Fit is for orientation at these densities. the first note at reading scale shows the summary, child count and target property. Zooming reused the same world positions. Native checks covered direct jumps, nested focus, Back, typed filters, rollup, selection across hidden layers, contributor inspection, tabs, draft protection and device recovery.
3. The flat trial exercised free drag, Escape, keyboard-accessible nudge, pin, filter changes and reflow. The Rust tests exercised deterministic placement, changed affinities, a new note, an edited summary, reordered input, an obstructed path, picking and a versioned preference file round trip. A test originally expected the origin to move when removing edges. Comparing the whole layout correctly allows a stable origin. Smoke suppresses disk writes. Reopening a tracked vault with saved positions and resolving two incompatible pins still require integration review.
4. Idle native bounds were 1007 by 659 versus 1007 by 521 in the prior selection and placement trials. The idle height check passed the 85 percent threshold. No permanent inspection list, zoom controls, Done or Refresh. The minimum-window overflow and simulated DPI checks passed. Physical IME, keyboard-only operation, screen-reader use and unequal monitor scales still need human review.

## Limits and next gate

This validates a G2 trial and the requested design direction. One layer is visible at a time. Simultaneous visibility masks, cross-layer edges, orbit and transitions remain G3. Reindex is in Settings until automatic synchronization lands. Character estimates reserve space before glyph shaping. Layout and preference writes still run synchronously. Pin conflicts after content growth may displace a pin with a notice. Dense paths can share detours. Follow the [implementation sequence](../../../../architecture/SPATIAL-GRAPH.md#implementation-sequence-after-the-organic-trial) before production. No host approval or conversation implementation is implied.

## Workflow evaluation

The stage contracts, decisions, original ring layout, grid handoff, spatial specification and selected scene, host, renderer and UI excerpts took roughly 30k tokens. The prior smoke fixture exposed dependencies on fixed controls. Two rounds of frame review improved connectivity and title readability. Updated stale instructions on stepping, slot swaps and zoom controls. No timed conventional comparison.

## Check

[Review](check.md).
