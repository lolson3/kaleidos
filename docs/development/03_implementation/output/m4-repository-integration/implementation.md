# m4-repository-integration · implementation

## Inputs

[Design](../../../02_design/output/m4-repository-integration/design.md) and [review](../../../02_design/output/m4-repository-integration/check.md).

## Result

The [root scripts](../../../../../package.json) build a single [frontend entry](../../../../../src/ui/main.tsx) and [Tauri package](../../../../../src/native/Cargo.toml). [Native dispatch](../../../../../src/native/src/main.rs) selects the editable desktop or [Windows GPU mode](../../../../../src/native/src/spatial/mod.rs). The [controls](../../../../../src/ui/spatial) share the desktop bundle. The [workspace map](../../../../CONTEXT.md) links the new guides and code. Original source copies matched by SHA-256 before module and import changes. Duplicate build trees and the untracked terminal log were removed.

From the root use the [Rust environment](../../../../../README.md#run-the-windows-shell), then run `npm.cmd run build:desktop`, `npm.cmd test` and `npm.cmd run vault:check`. In src/native run `cargo fmt --check`, `cargo test --locked --release --features custom-protocol` and `cargo clippy --locked --release --features custom-protocol --all-targets -- -D warnings`. Set KALEIDOS_FIXTURE per the [Windows guide](../../../../guides/windows.md), then repeat the tests with `--lib installed_fixture_round_trip -- --ignored`. Launch the release directly and run workspace.cmd --smoke, workspace.cmd --probe --smoke and node-lab.cmd --smoke.

## Check

[Stage review](check.md)
