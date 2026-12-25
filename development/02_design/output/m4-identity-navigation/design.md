# Identity-aware navigation - design

## Inputs

[Requirements](../../../01_requirements/output/m4-identity-navigation/requirements.md) and [check](../../../01_requirements/output/m4-identity-navigation/check.md).

## Result

Use a stable ID key for tracked tabs and selections, keeping paths as labels. Return verified IDs on reads and link navigation. Reconcile a temporary path tab and an existing ID tab on assignment or reconnection. Keep the graph tab separate.

Use Rust to resolve IDs at activation and before context assembly. Keep path-only inputs supported. Check the active ID on polling and tracked saves. An unresolved binding requires the existing manual flow. Verify with moved and replaced files, simulated UI commands and existing regression suites.

## Check

[Review](check.md).
