# Partial text occlusion - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-ink-clipping/requirements.md), [implementation](../../../03_implementation/output/m4-ink-clipping/implementation.md) and [check](../../../03_implementation/output/m4-ink-clipping/check.md).

## Result

[Partial overlap](overlap.png) clips the title through the letters. Reversing draw order produced identical pixels. At [82% coverage](partial.png), the central 600 rows matched the isolated front and rear images on their respective sides outside a two-pixel boundary margin. Exposed dark ink remained. Full coverage matched the front cube alone.

The [OSRS stack](stack.png) showed partially clipped titles during native workspace validation. The smoke run passed. The pixel comparisons cover orthographic overhead rendering. The angled stack was checked visually.

## Check

[Review](check.md).
