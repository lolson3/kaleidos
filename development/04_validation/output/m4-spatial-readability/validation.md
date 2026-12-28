# Spatial graph readability - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-readability/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-readability/implementation.md) and [check](../../../03_implementation/output/m4-spatial-readability/check.md).

## Result

## Camera and performance review

2026-12-27 Windows debug build, RTX 4090, DX12. The native host timed 12 repeated warm draws and 12 draws panning three pixels each after loading each combined scene. These are arithmetic means of host draw calls including presentation submission. They exclude initial layout and shaping. They are not GPU timestamp measurements or percentile budgets.

| Vault | Planes | Nodes | Routes | Warm ms | Pan ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| OSRS Account Progression | 3 | 76 | 306 | 6.93 | 8.63 |
| Software architecture | 2 | 104 | 304 | 8.43 | 8.68 |
| Research and exhibition | 3 | 12 | 15 | 6.30 | 4.45 |

The initial 80-page implementation measured 248.41 ms on the software fixture. Partitioning the same texel budget by density reduced it to 7.12 ms on repeat before final status and control changes. The final values above include those changes. Repeated movement beyond 160 small or 40 detailed active pages still needs profiling.

| View | OSRS | Software | Research and exhibition |
| --- | --- | --- | --- |
| Plane | [Overhead](g1-frame.png), [orbit](glass-network.png), [detail](organic-reading.png) | [Overhead](software-g1-frame.png), [orbit](software-glass-network.png), [side](software-plane-side.png) | [Overhead](general-g1-frame.png), [orbit](general-glass-network.png), [side](general-plane-side.png) |
| Stack | [Angle](stack.png), [top](stack-top.png), [side](stack-side.png) | [Angle](software-stack.png), [top](software-stack-top.png), [side](software-stack-side.png) | [Angle](general-stack.png), [top](general-stack-top.png), [side](general-stack-side.png) |
| Context | [Selected](stack-focus.png) | [Selected](software-stack-focus.png) | [Selected](general-stack-focus.png) |

## Findings

- The overview retained eight readable OSRS titles. The focused capture shows a stronger neighborhood with surrounding shells and routes still visible. Member inspection and rollup toggles passed. Tests covered a hidden scope member, multiple seeds, two-hop distances and filter independence. The current app exposes explicit Context Inspector selections. Live agent conversation services are pending.
- The node lab passed partial and full overlap and reverse submission comparisons. Density tests cover each transition in both directions. Screen captures show upright side identities, an angled overview and a readable close preview. Abbreviations can coincide and side projections can cover most of a layer. Rotate or inspect for full identities.
- Native checks found no same-plane footprint violations or routed segments through unrelated same-plane bodies at the checked layouts. Crossings and projected overlaps remain possible. Stored positions and pins, local insertion, cyclic dependencies, shared parent anchoring, changing gap and weights, unequal depths and disconnected regions were exercised. An unseen parent without a stored position supplies no positional guide until that plane has been solved. Reflow the combined view to realign saved unpinned positions.
- The flat smoke covered dragging, pinning, reflow and clear selection. All four vault runs passed. Next check larger working sets, cold layout and font shaping, and interactive readability on other DPI settings.

## Check

[Review](check.md).
