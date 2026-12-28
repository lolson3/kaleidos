# G2 background layout - implementation

## Inputs

[Design](../../../02_design/output/m4-g2-layout-worker/design.md) and [check](../../../02_design/output/m4-g2-layout-worker/check.md).

## Result

The [worker](../../../../experiments/spatial-host/src/layout_worker.rs) owns the store, serializes accepted edits and cancels superseded display work. [Main](../../../../experiments/spatial-host/src/main.rs) drains the worker after the native event loop returns. The [host](../../../../experiments/spatial-host/src/host.rs) gates publication by generation and immutable plane identity and uses current bounds. [Layout](../../../../experiments/spatial-host/src/layout.rs) and [scene](../../../../experiments/spatial-host/src/scene.rs) have cancellation checks. The [workspace](../../../../experiments/spatial-host/ui/workspace.jsx) guards inspector actions by scene key. Tempfile was already in the lockfile and now supplies isolated smoke preferences as a direct dependency.

Run npm.cmd test and node_modules/.bin/tsc.cmd --noEmit at root. Follow the [guide](../../../../experiments/spatial-host/README.md) for Vite, cargo fmt --check, cargo test --locked --offline and cargo clippy --locked --offline --all-targets -- -D warnings. The previous organic host was running. In experiments/spatial-host set CARGO_BUILD_BUILD_DIR to the absolute target directory and use cargo build --locked --offline --target-dir target/g2-worker. Use the resulting debug executable for standalone, OSRS and flat [smoke](../../../../experiments/spatial-host/ui/workspace-smoke.js).

Launch from the repository root with .\experiments\spatial-host\target\g2-worker\debug\kaleidos-spatial-host.exe --workspace.

## Check

[Review](check.md).
