# Identity-aware navigation - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-identity-navigation/requirements.md), [implementation](../../../03_implementation/output/m4-identity-navigation/implementation.md) and [check](../../../03_implementation/output/m4-identity-navigation/check.md).

## Result

1. [UI tests](../../../../../src/ui/App.test.tsx) selected an open file before assignment. Reconnecting it in a subfolder merged two tabs, retained the checked ID, refreshed the label on activation and removed the selection on close. A replacement at the same path stayed separate.
2. [Rust tests](../../../../../src/native/src/vault/identity/tests.rs) rejected disconnected and unknown IDs. After reconnection the link destination and context followed the intended note with its new folder instructions. Exclusion removed those instructions. No replacement text entered the result.
3. A stale save with matching replacement bytes and a different ID failed. The UI retained the draft after poll and save failures. Save a copy omitted the original ID. Graph, path-only and vault-switch regressions passed.

All 26 Rust and 29 UI tests passed. Formatting, Clippy with denied warnings, Git whitespace and Windows Tauri debug compilation passed. Native UI interaction was not exercised. Markdown links and automatic exclusions remain path-based. Graph labels update on rebuild. Next proposed run is a read-only graph card.

ICM review used stage contracts, prior validation, architecture and selected Rust, browser and test sections across several passes, roughly 12,000 tokens. Updated stale path-only guidance and current work. No independent resume or timing comparison.

## Check

[Review](check.md).
