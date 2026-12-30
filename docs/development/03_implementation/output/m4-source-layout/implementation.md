# m4-source-layout · implementation

## Inputs

[Design](../../../02_design/output/m4-source-layout/design.md) and [review](../../../02_design/output/m4-source-layout/check.md).

## Result

[UI](../../../../../src/ui) and [native package](../../../../../src/native) now share a parent. The [HTML entry](../../../../../index.html), [TypeScript scope](../../../../../tsconfig.json), [build scripts](../../../../../package.json), [Tauri configuration](../../../../../src/native/tauri.conf.json) and [ignore rules](../../../../../.gitignore) use the new locations. Updated the [projection test](../../../../../src/ui/graph/projection.test.tsx) and [native fixture check](../../../../../src/native/src/vault/index.rs) for the extra path level. Follow the [map](../../../../CONTEXT.md) for source links.

From the root use the [Windows setup](../../../../../README.md#run-the-windows-shell), npm.cmd test, npm.cmd run build:desktop and npm.cmd run tauri -- inspect wix-upgrade-code. With the [generated vault](../../../testing.md) and local Notes available, set KALEIDOS_FIXTURE to the installed vault. In src/native run cargo fmt --check, cargo test --release --locked --features custom-protocol -- --include-ignored and cargo clippy --release --locked --features custom-protocol --all-targets -- -D warnings. Launch the executable and exercise the [Windows smoke checks](../../../../guides/windows.md).

## Check

[Stage review](check.md)
