# Unified spatial graph - requirements

## Inputs

Owner correction on 2026-12-25 to [the layered graph](../../../04_validation/output/m4-layered-graph/validation.md), [brief](../../../../PROJECT.md#62-graph-and-navigation) and [decision 0008](../../../../knowledge/decisions/0008-graph-projections.md).

## Result

Revise specifications and delivery gates in this run. Runtime migration and GPU experiments follow separately.

1. Replace the dual interface target with one Rust GPU scene, spatial blocks, semantic zoom, independent camera, visibility and filters. Verify consistency across the brief, schema and decisions.
2. Specify top-plane selection, nested focus, arbitrary visible planes, optional aggregation, stable placement and same-plane and crossing links. Walk the OSRS fixture including missing semantics.
3. Evaluate a Rust GPU stack against the Windows Tauri host. Specify a test before library adoption, frame ownership, failure recovery, picking, depth, text and scaling.
4. Preserve current navigation and validated edits. Specify multi-selection, scopes and proposal overlays. Publish ordered implementation gates with observable checks, starting with readable orthographic interaction. Distinguish shipped behavior from target requirements.

## Check

[Review](check.md).
