# G2 placement - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-placement/requirements.md), [implementation](../../../03_implementation/output/m4-g2-placement/implementation.md) and [check](../../../03_implementation/output/m4-g2-placement/check.md).

## Result

1. The flat Windows run injected a drag cancelled with Escape, then a completed swap. Hit testing at the destination returned Beta after cancellation and Alpha after release. The inspector reported column two. Moving left and right with the focusable controls and resetting restored column one. Automated checks activated buttons programmatically. Physical keyboard traversal remains manual.
2. The 1007 by 471 GPU readback showed Beta on the left, inspected Alpha on the right, both selected, with the reference label under Alpha and the arrow into Beta. The camera was unchanged. The 77-card test checked a swap, an empty destination and a rejected out-of-bounds slot. Card picks, label offsets, port alignment and route clearance passed.
3. Toggling References preserved the swap. The trial moved the nested group on plane two and compared its coordinates, scene key, selection and camera after Previous and Back. Both Windows workspace runs exited zero on RTX 4090 DX12. Capture loss and resize cancellation were reviewed in code.

Placements use the current grid and last until graph teardown. Changes to ordered IDs reset that arrangement. Next cover G2 search by path and title and revealing hidden matches.

## Workflow evaluation

The resume pointer, spatial behavior, placement model, scene, host, GPU and workspace excerpts used roughly 14k tokens. The prior selection capture enabled a direct visual comparison. One geometry review and two native fixtures were sufficient. Updated the resume pointer. No timed comparison.

## Check

[Review](check.md).
