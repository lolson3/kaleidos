# M2 Notes fixture - implementation

## Inputs

[Design](../../../02_design/output/m2-notes-fixture/design.md) and [check](../../../02_design/output/m2-notes-fixture/check.md).

## Result

The **walkthrough** starts the 19-file fixture. The local copy at `.local/vault-smoke/Notes` is ignored by Git. [Reset instructions](../../../../guides/desktop.md#try-the-sample-vault) create a new copy. The [Rust fixture test](../../../../../src/native/src/vault/index.rs) checks the graph, resolves every path and exercises editing in a temporary folder.

Use the [Windows environment](../../../../../README.md#run-the-windows-shell) and run `cargo test --locked --manifest-path src/native/Cargo.toml`. Before manual edits, compare file counts and Get-FileHash results by relative path across both trees.

## Check

[Review](check.md).
