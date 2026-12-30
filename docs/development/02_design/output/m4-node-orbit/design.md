# Node lab orbit - design

## Inputs

[Requirements](../../../01_requirements/output/m4-node-orbit/requirements.md) and [check](../../../01_requirements/output/m4-node-orbit/check.md).

## Result

Capture the right pointer in the Windows lab. Orbit around a stable scene center with wrapped azimuth and bounded elevation. Reuse the camera basis for the reading plane at each node center. Bound all four corners by projecting the basis onto each local axis. Suppress duplicate side text and protect reading areas from shell strokes. Keep anchors on world faces. Exercise GPU views and test orbit, fit and picking.

## Check

[Review](check.md).
