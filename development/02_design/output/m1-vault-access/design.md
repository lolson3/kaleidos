# M1 vault access · design

## Inputs

[Requirements](../../../01_requirements/output/m1-vault-access/requirements.md), [check](../../../01_requirements/output/m1-vault-access/check.md) and [desktop stack](../../../../knowledge/decisions/0003-desktop-stack.md).

## Result

Use a Rust native picker and keep one directory capability in memory. Replace it only after a successful listing. Scope requests to a session number, validate each relative component and exclude Windows reparse points. Run blocking work off the UI thread. The webview receives names and note text, with no general filesystem plugin.

Use a folder sidebar and read-only Markdown pane with inert links and images. Serialize actions while busy. Limit each preview to 4 MiB to bound rendering work.

## Check

Test picker cancellation, switching and closing in React. Exercise nested browsing, file filtering, UTF-8 reads and boundary failures in Rust fixtures. Verify rendering and error recovery in React, then build and smoke-test on Windows. See [design check](check.md).
