# Spatial node primitive - validation

## Inputs

[Implementation](../../../03_implementation/output/m4-spatial-node/implementation.md), [check](../../../03_implementation/output/m4-spatial-node/check.md) and [requirements](../../../01_requirements/output/m4-spatial-node/requirements.md).

## Result

Windows GPU review on NVIDIA GeForce RTX 4090. These are direct PNG readbacks from the same Rust renderer used by the native lab.

![Crystal Equipment](angled.png)

1. [Top](top.png), [angled](angled.png) and [side](side.png) use one Crystal Equipment volume. The sheet is inset in the angled view and edge-on in the side view. [Higher wall opacity](opacity.png) makes rear edges more apparent. Retain the lighter default pending review.
2. [Long title](long.png) wraps above the excerpt. [Compact](compact.png) retains a labeled property. [States](states.png) show default, hover, selected and multi from left to right. [Proposals](proposals.png) add the three small symbols. At small angular sizes the wall title is secondary and less readable than the upper title.
3. [Angled network](network.png), [overhead](network-top.png) and [side](network-side.png) exercise four requires links across two elevations. Moving top ports to the rim cleared the Bowfa title. The projected arrow fallback restores direction overhead. [Overlap](overlap.png) hides the farther sheet under Mining. Reversing submission produced byte-identical RGBA pixels. A transparent rim can still show portions of the farther title. The separated fixture does not establish correct blending for arbitrary intersections.
4. [Launcher](../../../../experiments/spatial-host/node-lab.cmd) smoke presented the preset sequence and exited. The 14 host tests include rotated ports, ray hits, compact scale and Ctrl-click membership. Formatting, strict Clippy, 42 frontend tests and TypeScript passed. No live vault writes or changes to workspace controls.

Next review the material, scale and typography with the owner. Keep adjustments in the lab. The [integration gates](../../../../SPATIAL-NODE.md#rendering-and-review-gates) remain open.

## Check

[Review](check.md).
