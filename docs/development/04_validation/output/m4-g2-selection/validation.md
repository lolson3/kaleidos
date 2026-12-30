# G2 multi-selection - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-selection/requirements.md), [implementation](../../../03_implementation/output/m4-g2-selection/implementation.md) and [check](../../../03_implementation/output/m4-g2-selection/check.md).

## Result

1. Ctrl-click selected the first note and Space added the second note. Inspector toggles removed and restored the second note. The flat trial added both cards by Ctrl-drag and cleared them. A Rust test excluded a route and checked reversed rectangle corners. The first capture partly covered the arrowhead. After adjusting the border the 1007 by 471 readback showed two blue outlines, orange inspection on Alpha and a visible arrow into Beta.
2. The trial reported two selected, zero hidden on plane two and two hidden on plane three and inside the nested group. Both paths survived tab return and graph refresh. Removing the first note left one hidden item. Vault close returned an empty set.
3. Both final Windows workspace runs exited zero on RTX 4090 DX12. Five Rust tests passed after adjustment, along with fmt, strict Clippy and build. Session guard and unavailable labels reviewed in code. No live fixture deletion performed. Untracked note keys depend on path. The set lasts until graph teardown and is not handed to context services.

Next address G2 placement adjustments by pointer and keyboard, preserving route and pick geometry.

## Workflow evaluation

The prior handoff, spatial behavior, host input, GPU geometry and workspace excerpts took roughly 12k tokens. The existing smoke was reusable. Two frame reviews caught and verified the arrow clearance fix. Updated the resume pointer. No timed comparison.

## Check

[Review](check.md).
