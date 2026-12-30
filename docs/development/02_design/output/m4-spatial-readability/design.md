# Spatial graph readability - design

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-readability/requirements.md) and [check](../../../01_requirements/output/m4-spatial-readability/check.md).

## Result

Project visible representatives, scoped IDs and bundle provenance from immutable connections. Keep layout affinities independent of filters. Derive near and indirect visual neighborhoods in Rust from the scene without submitting placement jobs on selection. Retain source inspection in the existing menu.

Use the camera-facing sheet as the legibility metric including side views. Keep hysteresis per identity and skip atlas allocation below the reading floor. Rank metadata by display settings or schema hints, falling back to scalar fields and excerpt.

Constrain deterministic XY relaxation to newly placed rectangles. Use parent and cross-level affinities as positional guides, hard separation for final placement and the same per-plane store across views. Reflow explicitly. Test models, worker invariants, pixel clipping, desktop smoke and native captures.

## Check

[Review](check.md).
