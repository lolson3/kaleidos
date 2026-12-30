# M2 workspace tabs and wheel input - implementation

## Inputs

[Design](../../../02_design/output/m2-workspace-tabs/design.md) and [check](../../../02_design/output/m2-workspace-tabs/check.md).

## Result

Updated the [M2 brief](../../../../PROJECT.md#62-graph-and-navigation), [tab behavior](../../../../guides/desktop.md#work-with-tabs), [browser](../../../../../src/ui/VaultBrowser.tsx), [wheel handling](../../../../../src/ui/Graph.tsx), [styles](../../../../../src/ui/style.css) and [UI tests](../../../../../src/ui/App.test.tsx).

Use the [Windows setup](../../../../../README.md#run-the-windows-shell) and run `npm.cmd test`, `npm.cmd run build`, `cargo test --locked --manifest-path src/native/Cargo.toml` and `git diff --check`. Build the default executable with `npm.cmd run tauri build -- --debug --no-bundle` while it is closed. Open the **sample** in that build. Scroll over the graph background and nodes. Check direction, pointer position and percentage. Open a node and switch back to Graph.

## Check

[Review](check.md).
