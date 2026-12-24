# M1 vault consistency - design

## Inputs

[Requirements](../../../01_requirements/output/m1-vault-consistency/requirements.md), [check](../../../01_requirements/output/m1-vault-consistency/check.md), [desktop stack](../../../../knowledge/decisions/0003-desktop-stack.md) and [M1](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria).

## Result

1. Poll existing session-scoped list and read commands every three seconds while idle. Cancel stale effects and avoid overlapping polls. Test changed listings, preview reload, unavailable notes and navigation races with controlled timers.
2. Compare against the editor baseline without changing it. Surface conflicts and retain the Rust save guard. Interleave a replacement after staging and before comparison in a Rust test. The comparison-to-rename race remains.
3. Render local links in the reading preview only. Resolve relative Markdown paths, root paths and unique bare wiki names through a Rust command using existing directory checks. Return folder, listing and note together or keep the current view on error. Test aliases, code, unsafe paths and duplicates.
4. Reopen a disposable vault in fresh Rust state and verify linked saved bytes. Run both suites and build the desktop app. No new storage or dependency choice.

## Check

[Review](check.md).
