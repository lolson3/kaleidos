# M2 workspace tabs and wheel input - design

## Inputs

[Requirements](../../../01_requirements/output/m2-workspace-tabs/requirements.md), [check](../../../01_requirements/output/m2-workspace-tabs/check.md) and [desktop stack](../../../../knowledge/decisions/0003-desktop-stack.md).

## Result

1. Use capture-phase non-passive wheel input on an HTML canvas wrapper with measured bounds, including events over SVG children. Build to the normal Windows path and exercise native wheel routing in the test app.
2. Store open note paths in the browser. Read from disk on activation via scoped navigation. Add a horizontally scrolling tab strip with path labels and individual close controls. Test multiple folders, tab reuse and closure.
3. Keep a single graph mounted with its own center and hide it while reading. Preserve the previous view on failed opens. Keep draft locks. Clear tabs only on successful vault changes or explicit closure. Test returning after a node click, opening from the explorer, draft guards and isolation.

## Check

[Review](check.md).
