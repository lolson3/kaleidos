# Spatial node primitive - design

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-node/requirements.md) and [check](../../../01_requirements/output/m4-spatial-node/check.md). [Rust direction](../../../../knowledge/decisions/0009-spatial-graph.md).

## Result

1. Give a cuboid an orthonormal local frame and face bases shared by geometry, UVs and anchor resolution. Use the existing Rust, wgpu and cosmic-text dependencies. Keep the reusable primitive independent of the sample host and OSRS data. Test all face orientations and transforms.
2. Generate bounded texture layers from shaped text, including compact and reading densities. Reuse glyph pixels across views. Apply subtle material and outline changes for interaction and an optional proposal marker. Inspect fit, truncation and side readability.
3. Draw depth-writing inset surfaces and connected geometry first, then depth-tested transparent faces ordered back to front without depth writes. Limit fixtures to non-intersecting volumes. Test overlapping projections with connecting lines and compare fixed orthographic views.
4. Add separate command-line launch modes for a native review window and reproducible GPU readbacks. Use checked-in OSRS notes. Report caveats and gate integration in the ICM records. Run the existing suites without introducing a new graph or camera mode.

## Check

[Review](check.md).
