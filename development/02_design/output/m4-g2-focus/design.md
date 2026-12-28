# G2 group navigation - design

## Inputs

[Requirements](../../../01_requirements/output/m4-g2-focus/requirements.md) and [check](../../../01_requirements/output/m4-g2-focus/check.md). [Proposed host](../../../../knowledge/decisions/0010-windows-spatial-host.md).

## Result

1. Use the overview's canonical parent tree to scope projection to one group, avoiding loops. Test OSRS and cyclic input. Fetch visible previews in cancellable batches. Keep note opening separate from Enter group.
2. Pass the index request and focus path to Rust. Save camera and selected ID for ancestors only and restore on return. Keep filters local to React. Exercise nested navigation and tabs in Windows smoke.
3. Start a fresh path on refresh and clear history on teardown. Reuse the existing flat tests and run the frontend and host suites. No new permissions or writes.

## Check

[Review](check.md).
