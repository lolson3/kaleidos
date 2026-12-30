# Spatial node primitive - validation

## Inputs

[Implementation](../../../03_implementation/output/m4-spatial-node/implementation.md), [check](../../../03_implementation/output/m4-spatial-node/check.md) and [requirements](../../../01_requirements/output/m4-spatial-node/requirements.md).

## Result

Windows GPU review on NVIDIA GeForce RTX 4090. The original review used locally retained PNG readbacks from the native lab renderer.

1. Top, angled and side use one group volume. The sheet is inset in the angled view and edge-on in the side view. Higher wall opacity makes rear edges more apparent. Retain the lighter default pending review.
2. Long title wraps above the excerpt. Compact retains a labeled property. States show default, hover, selected and multi from left to right. Proposals add the three small symbols. At small angular sizes the wall title is secondary and less readable than the upper title.
3. Angled network, overhead and side exercise four requires links across two elevations. Moving top ports to the rim cleared the leaf title. The projected arrow fallback restores direction overhead. Overlap hides the farther sheet under the first note. Reversing submission produced byte-identical RGBA pixels. A transparent rim can still show portions of the farther title. The separated fixture does not establish correct blending for arbitrary intersections.
4. [Launcher](../../../../../src/native/node-lab.cmd) smoke presented the preset sequence and exited. The 14 host tests include rotated ports, ray hits, compact scale and Ctrl-click membership. Formatting, strict Clippy, 42 frontend tests and TypeScript passed. No live vault writes or changes to workspace controls.

Next review the material, scale and typography with the owner. Keep adjustments in the lab. The [integration gates](../../../../architecture/SPATIAL-NODE.md#rendering-and-review-gates) remain open.

## Check

[Review](check.md).
