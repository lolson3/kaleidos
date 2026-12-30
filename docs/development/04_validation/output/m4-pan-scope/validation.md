# WASD focus scope - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-pan-scope/requirements.md), [implementation](../../../03_implementation/output/m4-pan-scope/implementation.md) and [check](../../../03_implementation/output/m4-pan-scope/check.md).

## Result

The local smoke passed. A simulated leave during held hover movement returned focus to the panel and camera coordinates stayed fixed. Explicit keyboard entry retained navigation after leave. The native left click path also clears temporary mode. Automated tests use supplied points and leave messages. Physical pointer behavior remains a manual check.

## Check

[Review](check.md).
