# Layered graph projections - implementation

## Inputs

[Design](../../../02_design/output/m4-layered-graph/design.md) and [check](../../../02_design/output/m4-layered-graph/check.md). See the [projection specification](../../../../architecture/ARCHITECTURE.md#graph-projections) and [decision](../../../../decisions/0008-graph-projections.md).

## Result

- [Normalize index facts](../../../../../src/ui/graph/model.ts), [derive visibility and directional bundles](../../../../../src/ui/graph/projection.ts), then [place rectangles](../../../../../src/ui/graph/layout.ts). View settings can replace containment for traversal. The UI uses authored containment.
- [Graph](../../../../../src/ui/Graph.tsx) offers [topology](../../../../../src/ui/graph/topology.ts) and a [layer adapter](../../../../../src/ui/graph/Layers.tsx) with [isolated styling](../../../../../src/ui/graph/layers.css). The latter reads visible previews through the same verified command as [inspection](../../../../../src/ui/NodeCard.tsx). The [relationship editor](../../../../../src/ui/Relationships.tsx) retains tracked-only targets.
- Reproduce with the [guide](../../../../guides/desktop.md#layers) and [testing guide](../../../testing.md). Run npm.cmd run vault:check, npm.cmd test including [projection tests](../../../../../src/ui/graph/projection.test.tsx), cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings and cargo test --locked in src/native. Set KALEIDOS_FIXTURE to a generated test vault and run cargo test --locked installed_fixture_round_trip -- --ignored --nocapture. From the repo run npm.cmd run tauri build -- --debug --no-bundle with the default executable closed.

View settings live until rebuild or close. No storage migration. Native window appearance still needs visual review.

## Check

[Review](check.md).
