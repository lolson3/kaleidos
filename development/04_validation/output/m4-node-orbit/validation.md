# Node lab orbit - validation

## Inputs

[Implementation](../../../03_implementation/output/m4-node-orbit/implementation.md), [check](../../../03_implementation/output/m4-node-orbit/check.md) and [requirements](../../../01_requirements/output/m4-node-orbit/requirements.md).

## Result

![Centered reading surface](angled.png)

- The native smoke sequence exercised right button down, move and release through the input handlers. It verified angle changes and capture release on Windows with an RTX 4090. Human assessment of sensitivity remains open.
- [Top](../m4-spatial-node/top.png), [side](side.png) and [below the horizon](orbit.png) retain upright ink. The geometry tests cover 140 orientations on a rotated volume, including both poles. All corners remain inside and the sheet stays centered.
- Compare [linked](network.png), [overhead](network-top.png) and [side](network-side.png) with the [first trial](../m4-spatial-node/validation.md). Layer separation is visible from the side while the compact labels remain legible. Tests preserve pivot, zoom multiplier, selection and ports. Reversing overlap submission still produces identical pixels.
- Fit adjusts with projected bounds. Text size can change during orbit and another node can still obscure a farther one. Orbit changes the viewing angle only. No changes to layer membership or workspace controls.

## Check

[Review](check.md).
