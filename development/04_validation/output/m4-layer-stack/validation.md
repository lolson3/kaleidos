# Layer navigation and visibility - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-layer-stack/requirements.md), [implementation](../../../03_implementation/output/m4-layer-stack/implementation.md) and [check](../../../03_implementation/output/m4-layer-stack/check.md).

## Result

2026-12-27 on Windows with an RTX 4090. Both the OSRS and flat workspace smoke runs passed. Two half ticks enter All layers from Layer 1. The combined scene includes 76 entities across three planes (8, 29, 39). Scrolling down returns to individual layers. The flat sample disables the combined option. Holding D moved continuously and releasing stopped the motion.

22 Rust and 42 frontend tests passed. TypeScript, cargo fmt and Clippy with warnings denied passed. Tests cover motion timing, partial occlusion, picking and layer identity.

![OSRS combined view](stack.png)

[Overhead view](stack-top.png) and [controlled overlap](overlap.png) show the rear label hidden and the uncovered shell still visible. The angled overview remains dense at fit scale. Zoom for previews and rotate to reveal obscured labels. Performance above 80 visible nodes remains unmeasured.

## Check

[Review](check.md).
