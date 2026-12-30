# G0 adapter and recovery trial - design

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-recovery/requirements.md) and [check](../../../01_requirements/output/m4-spatial-recovery/check.md). Follow the [host evaluation](../../../../architecture/SPATIAL-GRAPH.md#rust-integration-evaluation).

## Result

Enumerate wgpu devices in the probe. Allow explicit adapter selection and reject unsupported requests. Keep one drawing path. Route recoverable presentation failures through a single retry and test by invalidating resources in the probe. Keep selection outside the GPU. Add smoke assertions for coordinate scaling, keyboard return and composition. Recheck test and interactive entry points and distinguish synthetic tests from native coverage.

## Check

[Review](check.md).
