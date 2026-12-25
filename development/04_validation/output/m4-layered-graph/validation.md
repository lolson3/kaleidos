# Layered graph projections - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-layered-graph/requirements.md), [implementation](../../../03_implementation/output/m4-layered-graph/implementation.md) and [check](../../../03_implementation/output/m4-layered-graph/check.md).

## Result

1. Reviewed [brief](../../../../PROJECT.md), [schema](../../../../ARCHITECTURE.md#graph-projections) and decision 0008. Snapshot, projection, layout and topology have no React or graphics imports. Optional z and depth belong to placement.
2. [Tests](../../../../src/graph/projection.test.tsx) conserve all input edge IDs through collapse and expansion. Five Equipment requirements point to Resources. Expanding Equipment gives three from Crystal Equipment. Focus preserves their external Shards endpoint. Reverse connections, alternate parents, internal edges, cycles, disconnected records, untracked notes, moves and independent hierarchies passed.
3. The component test exercised default Layers, detail, focus, limits, scroll restoration, contributor navigation and switching to Topology. All 38 frontend tests passed under jsdom. The Tauri debug build passed at the normal path after a transient executable lock.
4. All 77 placements were distinct and non-overlapping. Projection tests used the OSRS model and a sample Markdown edge. Native installed_fixture_round_trip read 77 tracked cards, 230 links and 95 typed relationships on both opens. The source validator passed. Rust passed 29 standard tests plus the explicit fixture run. Formatting and Clippy passed.

The native window was not visually inspected. Next review dense crossings and scrolling at desktop sizes. Custom hierarchy editing, persistent view settings and side and 3D adapters are future work.

## Workflow review

Read the stage contracts, shared graph and identity decisions, project specs, graph components, vault index and preview contracts and the OSRS fixture. Roughly tens of thousands of tokens including tool output across the run. The existing handoffs located the seed and native check. Updated stale ring-only guidance. Four stage reviews and a decision record add maintenance. Resume with the [walkthrough](../../../../fixtures/osrs/README.md#walk-the-graph). No independent timing comparison.

## Check

[Review](check.md).
