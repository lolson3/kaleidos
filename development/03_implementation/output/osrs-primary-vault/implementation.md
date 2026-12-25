# OSRS primary vault - implementation

## Inputs

[Design](../../../02_design/output/osrs-primary-vault/design.md) and [check](../../../02_design/output/osrs-primary-vault/check.md).

## Result

- [Canonical overview](../../../../fixtures/osrs/notes/OSRS%20Account%20Progression.md), [manifest](../../../../fixtures/osrs/model.json), [calculation metadata](../../../../fixtures/osrs/calculations.json), [scenarios](../../../../fixtures/osrs/scenarios.json) and [offline canvas template](../../../../fixtures/osrs/canvas.html) define the seed. Use the [guide](../../../../fixtures/osrs/README.md) to navigate and reset it.
- [Installer](../../../../fixtures/osrs/seed.mjs), [example checks](../../../../fixtures/osrs/verify.mjs), [canvas checks](../../../../fixtures/osrs/check-canvas.mjs) and [npm commands](../../../../package.json) materialize UUIDs, local bindings, relationships, synthetic history and portable snapshots. A generic [test-only Rust check](../../../../src-tauri/src/vault/index.rs) verifies an installed vault.
- [README](../../../../README.md#primary-test-vault), [brief](../../../../PROJECT.md#5-product-data-model-and-example-vault) and [workflow](../../../CONTEXT.md#current-work) route to this fixture. The active copy is under `.local/vault-smoke/OSRS Account Progression`. The previous working Notes directory moved intact to `.local/vault-archive/Notes-previous`. The tracked radio example is unchanged.

Use the [project environment](../../../../README.md#run-the-windows-shell) from the repository root. Run `npm.cmd run vault:seed` once on a new checkout. Test reset only on a closed disposable installation. Verify the archive retains earlier edits, ID sets match and filesystem evidence is fresh.

```powershell
npm.cmd run vault:check
$env:KALEIDOS_FIXTURE = "$PWD\.local\vault-smoke\OSRS Account Progression"
cargo test --manifest-path src-tauri/Cargo.toml --locked installed_fixture_round_trip -- --ignored --nocapture
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm.cmd test
npm.cmd run build
git diff --check
```

The installed test reads the selected vault. It exercises an edit and restoration on an isolated temporary history copy. The app itself has no OSRS runtime logic. Prior graph card and relationship changes remain in the working tree.

## Check

[Review](check.md).
