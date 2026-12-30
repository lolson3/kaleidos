# M3 living history - implementation

## Inputs

[Design](../../../02_design/output/m3-note-history/design.md), [check](../../../02_design/output/m3-note-history/check.md) and [decision 0004](../../../../decisions/0004-note-history.md).

## Result

The [vault save path](../../../../../src/native/src/vault.rs) stages [revision records](../../../../../src/native/src/vault/history.rs) and [snapshot objects](../../../../../src/native/src/vault/history/storage.rs). [Commands](../../../../../src/native/src/main.rs) expose the timeline, details and guarded restore. [Rust dependencies](../../../../../src/native/Cargo.toml) are [locked](../../../../../src/native/Cargo.lock). [History](../../../../../src/ui/History.tsx) integrates with the [browser](../../../../../src/ui/VaultBrowser.tsx) and [styles](../../../../../src/ui/style.css).

Run [UI tests](../../../../../src/ui/App.test.tsx) and [storage tests](../../../../../src/native/src/vault/history/tests.rs) with the [Windows environment](../../../../../README.md#run-the-windows-shell).

```powershell
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src/native/Cargo.toml --check
cargo clippy --locked --manifest-path src/native/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src/native/Cargo.toml
git diff --check
```

With the executable closed, run `npm.cmd run tauri build -- --debug --no-bundle`. In a disposable vault, edit an existing file, inspect [History](../../../../guides/desktop.md#review-and-restore-changes), restore Before, verify the bytes and check Activity. See [storage and recovery](../../../../guides/desktop.md#storage-and-recovery).

## Check

[Review](check.md).
