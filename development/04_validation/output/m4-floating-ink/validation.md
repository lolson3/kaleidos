# Floating node text - validation

## Inputs

[Implementation](../../../03_implementation/output/m4-floating-ink/implementation.md), [check](../../../03_implementation/output/m4-floating-ink/check.md) and [requirements](../../../01_requirements/output/m4-floating-ink/requirements.md).

## Result

![Floating ink](angled.png)

Compare the [prior view](../m4-node-orbit/angled.png) with [top](top.png), [side](side.png), [linked](network.png) and [linked side](network-side.png). The cube tint and edges continue between glyphs. [Overlap](overlap.png) shows the farther label fading as reading areas coincide. This also affects exposed portions of that label. Reversing submission produced identical pixels. The trial uses pairwise overlap checks for the small sample scene.

The launcher smoke exercised orbit and presentation on the RTX 4090. The new unit check verifies clear texels at four mip levels. Owner visual review remains open.

The updated top and angled frames show consistent muted teal glass. Repeated all 16 tests, formatting, Clippy, smoke and capture checks after tuning.

The angled GPU frame shows continuous edges behind the summary. Some lines cross the text at this orientation. The tint and glyphs are unchanged.

## Check

[Review](check.md).
