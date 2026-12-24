# m1-desktop-shell · Requirements

## Inputs

The owner requested next steps and approved [M0](../../../04_validation/output/m0-icm-bootstrap/validation.md) on 2026-12-23. This proposed first slice of [M1](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria) follows the [technology constraints](../../../../PROJECT.md#3-technology-decisions) and [local-first requirements](../../../../PROJECT.md#7-non-functional-requirements).

## Result

Give a developer a reproducible way to launch Kaleidos and verify that the desktop UI can communicate with Rust before connecting a vault.

1. On [Windows](../../../../knowledge/decisions/0002-windows-first.md), follow documented setup and launch steps from a clean checkout. A Tauri window opens with the Kaleidos name and a visible indication that no vault is open.
2. With dependencies installed and internet access disabled, close and reopen the app. The same initial view loads without credentials or a vault.
3. Verify that the UI displays the application version returned by a typed, read-only Rust command. In a test, substitute a different version and confirm the display follows the response.
4. Simulate a rejected command. The window remains usable, reports the failure and can display the version after a successful retry.

Later M1 changes cover vault access, Markdown editing, external edits, link resolution and persistence across restarts. This shell needs no user file access, index or model provider.

## Check

The owner selected Windows first on 2026-12-23. See the [requirements check](check.md).
