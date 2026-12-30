# G0 asynchronous recovery - design

## Inputs

[Requirements](../../../01_requirements/output/m4-async-recovery/requirements.md) and [check](../../../01_requirements/output/m4-async-recovery/check.md).

## Result

Prepare replacement graphics resources in a blocking worker with only adapter metadata. Keep the surface inside the host. A single active recovery ticket coalesces drawing. Hiding or disposing invalidates the ticket. On completion check ownership before binding, then use current size and selection for one retry. Exercise close and tab interleavings with the actual workspace smoke and assert that a late worker cannot draw while hidden. Compare UI preparation with the previous synchronous timings.

## Check

[Review](check.md).
