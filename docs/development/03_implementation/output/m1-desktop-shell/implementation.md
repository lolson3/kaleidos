# M1 desktop shell · Implementation

## Inputs

[Approved design](../../../02_design/output/m1-desktop-shell/design.md) and [check](../../../02_design/output/m1-desktop-shell/check.md).

## Result

The [Tauri host](../../../../../src/native/src/main.rs) exposes one read-only version command. The [window configuration](../../../../../src/native/tauri.conf.json) embeds the built UI. The [React view](../../../../../src/ui/App.tsx) uses a [typed adapter](../../../../../src/ui/version.ts) and keeps the empty state visible during retry. See [tests](../../../../../src/ui/App.test.tsx) and [build scripts](../../../../../package.json).

## Check

Follow the [Windows run instructions](../../../../../README.md#run-the-windows-shell) to install, test, build and launch. See [results](check.md).
