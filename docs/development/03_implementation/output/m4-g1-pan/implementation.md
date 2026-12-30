# G1 middle-button pan - implementation

## Inputs

[Design](../../../02_design/output/m4-g1-pan/design.md) and [check](../../../02_design/output/m4-g1-pan/check.md).

## Result

[Native input and gesture test](../../../../../src/native/src/spatial/host.rs) share captured pointer deltas while retaining the initiating button. The [camera contract](../../../../architecture/SPATIAL-GRAPH.md#workspace-behavior) and [probe instructions](../../../../guides/windows.md) describe both gestures. Run cargo fmt --check, cargo clippy --locked --offline --all-targets -- -D warnings, cargo test --locked --offline and the local sample workspace smoke.

## Check

[Review](check.md).
