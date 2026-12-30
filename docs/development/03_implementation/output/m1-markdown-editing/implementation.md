# M1 Markdown editing · implementation

## Inputs

[Design](../../../02_design/output/m1-markdown-editing/design.md) and [passed check](../../../02_design/output/m1-markdown-editing/check.md).

## Result

The [editor](../../../../../src/ui/Editor.tsx) shares its preview with the [vault browser](../../../../../src/ui/VaultBrowser.tsx). The [styles](../../../../../src/ui/style.css) and [window permissions](../../../../../src/native/capabilities/editor.json) support draft controls and close handling. A [save command](../../../../../src/native/src/main.rs) dispatches to [scoped writes](../../../../../src/native/src/vault.rs).

## Check

Run the [Windows commands](../../../../../README.md#run-the-windows-shell) for [UI tests](../../../../../src/ui/App.test.tsx), Rust fixtures and a debug build. In a disposable folder, [edit a note](../../../../guides/desktop.md#edit-markdown), change the file externally before saving and verify both versions after Save a copy. See [check](check.md).
