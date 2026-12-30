# m4-shaped-footprints · implementation

## Inputs

[Design](../../../02_design/output/m4-shaped-footprints/design.md) and [check](../../../02_design/output/m4-shaped-footprints/check.md).

## Result

The [reading page](../../../../../src/native/src/spatial/spatial_node/ink.rs) shares field geometry and shaping with measurement. The [content key](../../../../../src/native/src/spatial/spatial_node/mod.rs) covers the projected fields. [Worker state](../../../../../src/native/src/spatial/layout_worker.rs) caches up to 2,048 measurements per scope, clearing at capacity. [Scene assembly](../../../../../src/native/src/spatial/scene.rs) supplies the same dimensions for moves and [placement](../../../../../src/native/src/spatial/layout.rs). [Regression tests](../../../../../src/native/src/spatial/layout_worker/tests.rs) exercise changes and cancellation.

Use the [local Rust environment](../../../../../README.md). In src/native run `cargo fmt --check`, `cargo clippy --offline --release --locked --all-targets -- -D warnings` and `cargo test --offline --release --locked`. From the root run `npm.cmd run build:spatial` and the [local sample smoke](../../../../guides/windows.md) with KALEIDOS_FIXTURE set to the installed test vault.

## Check

[Stage review](check.md)
