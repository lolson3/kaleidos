# WASD focus scope - implementation

## Inputs

[Design](../../../02_design/output/m4-pan-scope/design.md) and [check](../../../02_design/output/m4-pan-scope/check.md).

## Result

The [native host](../../../../../src/native/src/spatial/host.rs) tracks leave across empty space and nodes. It clears temporary focus on exit, promotes focus on click or keyboard entry and ignores stray unfocused movement keys. Updated [help](../../../../../src/ui/spatial/workspace.jsx) and [exit tests](../../../../../src/ui/spatial/workspace-smoke.js).

Repeat the [build and test commands](../m4-hover-pan/implementation.md) including workspace.cmd --smoke with the local fixture.

## Check

[Review](check.md).
