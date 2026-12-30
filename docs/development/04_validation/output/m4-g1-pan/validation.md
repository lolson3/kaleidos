# G1 middle-button pan - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-g1-pan/requirements.md), [implementation](../../../03_implementation/output/m4-g1-pan/implementation.md) and [check](../../../03_implementation/output/m4-g1-pan/check.md).

## Result

The RTX 4090 DX12 local sample workspace smoke passed. Injected middle drag from a card moved the camera 20 pixels right and 12 down, preserved the picked edge and focus and cleared drag on release. The same path bypasses all hit testing for links and background. Left background pan, wheel zoom and graph selection passed. No physical mouse test.

An earlier run missed native focus after resizing. Restored left focus before borrowing the host. A subsequent dialog focus timeout passed on retry without changes. Watch for focus timing during interactive testing. Formatting, strict Clippy and all four probe unit tests passed.

The local contracts, camera spec and input handler supplied a few thousand tokens of context. Native focus checks required two retries. No workflow comparison.

## Check

[Review](check.md).
