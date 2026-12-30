# G2 glass nodes - design

## Inputs

[Requirements](../../../01_requirements/output/m4-glass-workspace/requirements.md) and [check](../../../01_requirements/output/m4-glass-workspace/check.md).

## Result

Map the existing scene occurrences to shared Rust nodes and pass bounded saved preview fields through the worker. Use near-square footprints for routing and collision checks. Batch visible ink in a bounded per-device cache. Reuse the lab shader and geometry. Project world routes and pick volumes with the same camera. Preserve the orthographic overview, add right-drag orbit and retain Fit. Validate with workspace smoke, capture readbacks and unit tests.

## Check

[Review](check.md).
