# G2 background layout - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-layout-worker/design.md) and [check](../../../02_design/output/m4-g2-layout-worker/check.md).

## Result

The [worker](../../../../../src/native/src/spatial/layout_worker.rs) owns the store, serializes accepted edits and cancels superseded display work. [Main](../../../../../src/native/src/spatial/mod.rs) drains the worker after the native event loop returns. The [host](../../../../../src/native/src/spatial/host.rs) gates publication by generation and immutable plane identity and uses current bounds. [Layout](../../../../../src/native/src/spatial/layout.rs) and [scene](../../../../../src/native/src/spatial/scene.rs) have cancellation checks. The [workspace](../../../../../src/ui/spatial/workspace.jsx) guards inspector actions by scene key. Tempfile was already in the lockfile and now supplies isolated smoke preferences as a direct dependency.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [guide](../../../../guides/windows.md) for Vite, cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. The previous organic host was running. In src/native set CARGO_BUILD_BUILD_DIR to the absolute target directory and use cargo build --locked --offline --target-dir target/g2-worker. Use the resulting debug executable for standalone, local sample and flat [smoke](../../../../../src/ui/spatial/workspace-smoke.js).

Launch from the repository root with .\src\native\target\g2-worker\debug\kaleidos.exe --workspace.

## Check

[Review](check.md).
