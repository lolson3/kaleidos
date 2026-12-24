# M2 workspace tabs and wheel input - requirements

## Inputs

The owner reported no physical wheel response after [graph zoom](../../../04_validation/output/m2-graph-zoom/validation.md) and requested nondestructive tabbed navigation. See [M2 navigation](../../../../PROJECT.md#62-graph-and-navigation).

## Result

1. Zoom over the canvas and nodes with the wheel in the standard desktop build. Preserve anchoring, panning and Fit. Record native input evidence separately from simulated DOM tests.
2. Open notes from files, links, backlinks and nodes in distinct closable tabs keyed by vault-relative path. Reuse an open tab and distinguish duplicate names.
3. Keep graph state across navigation and return to it without rebuilding. Preserve draft locks, handle failed navigation and clear tabs across vaults.

Scope is one open vault. No cross-launch restoration or parallel editing.

## Check

[Review](check.md).
