# Partial text occlusion - design

## Inputs

[Requirements](../../../01_requirements/output/m4-ink-clipping/requirements.md) and [check](../../../01_requirements/output/m4-ink-clipping/check.md).

## Result

Remove the whole-label visibility test. Submit every visible cube's reading plane through the existing nearest-shell stencil in the shared renderer. Compare pixels against isolated cubes, full coverage and reverse submission in Node Lab. Review the local sample stack in the native workspace.

## Check

[Review](check.md).
