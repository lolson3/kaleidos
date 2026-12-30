# Testing with disposable vaults

Run `npm.cmd test` for UI and graph tests. Run `cargo test --locked --manifest-path src/native/Cargo.toml` for native tests. Neither command needs personal notes. See [Windows setup](../../README.md#run-the-windows-shell) for prerequisites.

## Generate a project

Run `npm.cmd run vault:seed` from the repository root. Open the printed temporary directory in Kaleidos. Every run creates a new directory, leaving existing vaults alone. To validate just the [synthetic graph](../../vaults/project.mjs) in memory, run `npm.cmd run vault:check`.

The exhibition example exercises three layers and a saved revision. In Graph, follow Components to Assembly. Compare the five requirements rolled up to Resources with the three that point to Materials from Assembly and its children. These counts are test expectations for this example only.

## Native integration checks

After building, use PowerShell to generate a fresh example and pass its location to the native tests and workspace.

```powershell
$env:KALEIDOS_FIXTURE = node vaults/seed.mjs
cargo test --manifest-path src/native/Cargo.toml --locked installed_fixture_round_trip -- --ignored
.\src\native\workspace.cmd --smoke
```

The [Windows guide](../guides/windows.md) covers controls, diagnostics and additional synthetic scenes. The older Harbor Radio walkthrough needs its own optional local example and is separate from the generated project.

Keep private notes, captures and supporting scripts out of source control. The [ignore rules](../../.gitignore) exclude new folders under `vaults/` by default.
