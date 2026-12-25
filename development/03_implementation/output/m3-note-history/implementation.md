# M3 living history - implementation

## Inputs

[Design](../../../02_design/output/m3-note-history/design.md), [check](../../../02_design/output/m3-note-history/check.md) and [decision 0004](../../../../knowledge/decisions/0004-note-history.md).

## Result

The [vault save path](../../../../src-tauri/src/vault.rs) stages [revision records](../../../../src-tauri/src/vault/history.rs) and [snapshot objects](../../../../src-tauri/src/vault/history/storage.rs). [Commands](../../../../src-tauri/src/main.rs) expose the timeline, details and guarded restore. [Rust dependencies](../../../../src-tauri/Cargo.toml) are [locked](../../../../src-tauri/Cargo.lock). [History](../../../../src/History.tsx) integrates with the [browser](../../../../src/VaultBrowser.tsx) and [styles](../../../../src/style.css).

Run [UI tests](../../../../src/App.test.tsx) and [storage tests](../../../../src-tauri/src/vault/history/tests.rs) with the [Windows environment](../../../../README.md#run-the-windows-shell).

```powershell
npm.cmd test
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
git diff --check
```

With the executable closed, run `npm.cmd run tauri build -- --debug --no-bundle`. In a disposable vault, edit an existing file, inspect [History](../../../../README.md#review-and-restore-changes), restore Before, verify the bytes and check Activity. See [storage and recovery](../../../../README.md#storage-and-recovery).

## Check

[Review](check.md).
