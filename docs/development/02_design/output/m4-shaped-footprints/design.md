# m4-shaped-footprints · design

## Inputs

[Requirements](../../../01_requirements/output/m4-shaped-footprints/requirements.md) and [check](../../../01_requirements/output/m4-shaped-footprints/check.md). Follow [0011](../../../../decisions/0011-organic-spatial-layout.md) and [0013](../../../../decisions/0013-spatial-readability.md).

## Result

1. Share the reading page’s cosmic-text shaping function, styles, wrapping and ellipsis limits. Use occupied line widths at the 768 reference size to distribute the available 124 world units among title, preview and properties. Test narrow, wide, multiline, empty and multilingual fields.
2. Project each block to reading content once. Pass one ordered size vector to move checks and the solver, slicing by layer in combined views. Retain existing pin conflict handling. Test a content revision and moves near the measured boundary.
3. Keep a font system and bounded content cache in worker state. Drop cached text on scope changes. Check cancellation before each note. Test interruption and run the release suite and workspace smoke. No new persistence or camera inputs.

## Check

[Stage review](check.md)
