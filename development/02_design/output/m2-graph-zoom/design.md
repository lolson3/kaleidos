# M2 graph zoom - design

## Inputs

[Requirements](../../../01_requirements/output/m2-graph-zoom/requirements.md), [check](../../../01_requirements/output/m2-graph-zoom/check.md) and [desktop stack](../../../../knowledge/decisions/0003-desktop-stack.md).

## Result

1. Bind a non-passive wheel listener to the SVG. Convert pixel, line and page deltas to scale factors. Update center and scale together using the fitted SVG aspect ratio. Test cursor position and event cancellation with the Notes paths.
2. Share limits between centered buttons and wheel input. Show scale relative to Fit and reset both center and scale on Fit or filtering. Exercise limits, panning and note opening in UI tests. Build the Windows app separately if the current executable is locked.

## Check

[Review](check.md).
