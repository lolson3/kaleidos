# m1-desktop-shell · Design

## Inputs

[Requirements](../../../01_requirements/output/m1-desktop-shell/requirements.md), [passed check](../../../01_requirements/output/m1-desktop-shell/check.md), [Windows scope](../../../../knowledge/decisions/0002-windows-first.md) and [technology choices](../../../../PROJECT.md#3-technology-decisions).

## Result

Use the approved Tauri 2 shell in `src-tauri/` and React with TypeScript and Vite in `src/`. This follows the brief's defaults and keeps the first integration small. Use one window, one component and a typed adapter. Defer a domain crate until vault work introduces domain logic.

Show Kaleidos and “No vault open” immediately. On startup the adapter invokes a read-only Rust command, `app_version`, with no arguments. Rust returns the app version from package metadata as a string. Display it in the status area. Keep assets local and grant no vault, shell or network access.

While loading, prevent duplicate requests. On rejection or an invalid response, keep the initial view and show “Couldn’t load version” with a Retry button. Retry repeats only the version request and clears the error on success.

## Verification on Windows

1. Follow the README from a clean checkout, launch the desktop app and check the title, empty state and version against package metadata.
2. Close the app, disconnect from the internet and relaunch the built executable with no development server. Confirm the same view and version without credentials.
3. Test the adapter with a mocked IPC response using a distinct version. Assert the command name and displayed value.
4. Reject the first invocation, then resolve the second. Verify that the empty state persists, Retry triggers one request and the version replaces the error.

## Check

The project owner approved the design and [stack](../../../../knowledge/decisions/0003-desktop-stack.md) on 2026-12-23. See the [design check](check.md).
