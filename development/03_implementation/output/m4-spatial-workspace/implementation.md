# G0 workspace integration - implementation

## Inputs

[Design](../../../02_design/output/m4-spatial-workspace/design.md) and [check](../../../02_design/output/m4-spatial-workspace/check.md).

## Result

The [trial](../../../../experiments/spatial-host/README.md#workspace-trial) embeds the [desktop app](../../../../src/App.tsx) and [vault browser](../../../../src/VaultBrowser.tsx) in an opt-in read-only window. The [normal shell](../../../../src-tauri/src/main.rs) and [experiment](../../../../experiments/spatial-host/src/main.rs) use [shared commands](../../../../src-tauri/src/lib.rs). The experimental handler allows reads and denies mutations. Production has no GPU dependency.

[React](../../../../experiments/spatial-host/ui/workspace.jsx) verifies the fixture pair and reports physical bounds with sequence numbers. The [host](../../../../experiments/spatial-host/src/host.rs) positions a native child above the reserved rectangle, suspends it on tab changes, and clears selection on close. The [renderer](../../../../experiments/spatial-host/src/gpu.rs) prepares fonts and a candidate DX12 device off-thread. A headless adapter once failed presentation. Check the actual surface and fall back to compatible adapter selection.

## Check

Follow the [build and run instructions](../../../../experiments/spatial-host/README.md#reproduce), including both smoke modes. Run npm.cmd test and npm.cmd run vault:check. In src-tauri run cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked and the installed_fixture_round_trip test with --ignored --nocapture and KALEIDOS_FIXTURE set. From root build with npm.cmd run tauri build -- --debug --no-bundle. See the [review](check.md).
