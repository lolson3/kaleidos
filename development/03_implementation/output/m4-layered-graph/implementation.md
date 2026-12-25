# Layered graph projections - implementation

## Inputs

[Design](../../../02_design/output/m4-layered-graph/design.md) and [check](../../../02_design/output/m4-layered-graph/check.md). See the [projection specification](../../../../ARCHITECTURE.md#graph-projections) and [decision](../../../../knowledge/decisions/0008-graph-projections.md).

## Result

- [Normalize index facts](../../../../src/graph/model.ts), [derive visibility and directional bundles](../../../../src/graph/projection.ts), then [place rectangles](../../../../src/graph/layout.ts). View settings can replace containment for traversal. The UI uses authored containment.
- [Graph](../../../../src/Graph.tsx) offers [topology](../../../../src/graph/topology.ts) and a [layer adapter](../../../../src/graph/Layers.tsx) with [isolated styling](../../../../src/graph/layers.css). The latter reads visible previews through the same verified command as [inspection](../../../../src/NodeCard.tsx). The [relationship editor](../../../../src/Relationships.tsx) retains tracked-only targets.
- Reproduce with the [guide](../../../../README.md#layers) and [fixture walkthrough](../../../../fixtures/osrs/README.md). Run npm.cmd run vault:check, npm.cmd test including [projection tests](../../../../src/graph/projection.test.tsx), cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings and cargo test --locked in src-tauri. Set KALEIDOS_FIXTURE to the installed OSRS folder and run cargo test --locked installed_fixture_round_trip -- --ignored --nocapture. From the repo run npm.cmd run tauri build -- --debug --no-bundle with the default executable closed.

View settings live until rebuild or close. No storage migration. Native window appearance still needs visual review.

## Check

[Review](check.md).
