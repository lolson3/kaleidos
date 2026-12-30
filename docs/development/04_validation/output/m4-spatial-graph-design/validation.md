# Unified spatial graph - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-graph-design/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-graph-design/implementation.md) and [check](../../../03_implementation/output/m4-spatial-graph-design/check.md).

## Result

1. [0009](../../../../decisions/0009-spatial-graph.md) supersedes 0008. The [schema](../../../../architecture/ARCHITECTURE.md#graph-projections) keeps camera and plane settings distinct and renders a single scene. Active product guidance no longer prescribes separate interfaces. Existing user instructions and historical ICM runs retain the old controls accurately.
2. Verified the [walkthrough](../../../../architecture/SPATIAL-GRAPH.md#graph-acceptance-walkthrough) against the source. The trial had eight overview groups, five rolled-up requirements and a subgroup of three. Additional domain associations were distinct from authored edges. The fixture check passed for 77 entities, 95 authored edges, 142 associations, 41 calculation examples and seven scopes.
3. Compared locked Windows dependencies, configuration and Tauri Window source with the [integration evaluation](../../../../architecture/SPATIAL-GRAPH.md#rust-integration-evaluation). Native child composition is unproven. G0 must measure it before backend adoption.
4. [G0 through G4](../../../../architecture/SPATIAL-GRAPH.md#delivery-gates) specify performance evidence, readable top-down interaction, parity and retirement, crossing and camera tests, and M4 integration. No new executable or GPU test belongs to this specification run. Next run is m4-spatial-host.

## Workflow review

Stage contracts, the brief, schema, decisions, current guides, dependency metadata and selected fixture records located the conflicting assumptions. Roughly 12k tokens of selected local and external reference excerpts across stages. Four check records and one supersession required maintenance. The next step is linked from the workflow. No independent resume or timing comparison.

## Check

[Review](check.md).
