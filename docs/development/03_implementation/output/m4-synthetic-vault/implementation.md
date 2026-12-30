# m4-synthetic-vault · implementation

## Inputs

[Design](../../../02_design/output/m4-synthetic-vault/design.md) and [check](../../../02_design/output/m4-synthetic-vault/check.md).

## Result

The [synthetic project](../../../../../vaults/project.mjs) supplies the [projection tests](../../../../../src/ui/graph/projection.test.tsx) and [generator](../../../../../vaults/seed.mjs). Updated the [workspace checks](../../../../../src/ui/spatial/workspace-smoke.js), [panel](../../../../../src/ui/spatial/panel.jsx), [probe](../../../../../src/native/src/spatial/scene.rs) and [lab](../../../../../src/native/src/spatial/node_lab.rs). [Ignore rules](../../../../../.gitignore) allow three shared scripts under vaults. The [brief](../../../../PROJECT.md) and [testing instructions](../../../testing.md) separate the product from the demonstration.

Run npm.cmd run vault:check, npm.cmd test and npm.cmd run build:desktop. Set KALEIDOS_FIXTURE with node vaults/seed.mjs. From src/native run cargo test --locked --release --features custom-protocol -- --include-ignored when the separate optional radio example is also installed. Use the [workspace smoke](../../../../guides/windows.md#workspace-trial).

## Check

[Stage review](check.md)
