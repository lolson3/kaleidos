# Pointer-targeted keyboard pan - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-hover-pan/requirements.md), [implementation](../../../03_implementation/output/m4-hover-pan/implementation.md) and [check](../../../03_implementation/output/m4-hover-pan/check.md).

## Result

The final OSRS workspace smoke run passed on Windows with DX12 and RTX 4090. After Tab returned focus to the WebView, a simulated point outside the viewport was rejected and a point inside transferred native focus and started D movement. Two successive 160 ms intervals changed the camera with at least five frames across the hold. The camera settled after release. Routing checks excluded repeat, composition, Ctrl combinations and input, textarea and select targets. Existing pointer gestures and graph navigation passed.

All 21 Rust tests passed, including short tap handoff, ramps, braking and normalized movement at different rates. The smoke test supplies screen points without moving the desktop cursor. It does not exercise physical pointer ownership across windows or measure subjective smoothness against a mouse. Review these with the [manual steps](../../../../experiments/spatial-host/README.md).

## Check

[Review](check.md).
