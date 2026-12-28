# Development workflow

One run delivers one feature or coherent change. Use a unique kebab-case change ID across all four stages.

| Stage | Handoff |
| --- | --- |
| [01 Requirements](01_requirements/CONTEXT.md) | Outcome, scope, and observable acceptance criteria |
| [02 Design](02_design/CONTEXT.md) | Boundaries, design choices, and verification plan |
| [03 Implementation](03_implementation/CONTEXT.md) | Links to changed files and reproducible check commands |
| [04 Validation](04_validation/CONTEXT.md) | Acceptance evidence and remaining work |

## Start or resume

Start a run by copying the [stage template](../_templates/change-stage.md) to `01_requirements/output/<change-id>/requirements.md`. Create each output directory as its stage starts. Keep `<change-id>` identical across stages. Keep implementation in the repository and link to it from the run record. Put lasting rationale in the [decision log](../knowledge/decisions/CONTEXT.md).

For a given change ID, walk the stages in order. A missing output means that stage has yet to produce a handoff. A handoff advances only after its contract's check passes. Record a human review with reviewer and date in the handoff. For an automated or model check, write `check.md` beside the output with first line `pass` or `fail: <why>`, followed by evidence. If a checked input or output changes, rerun the affected check before continuing. A failed check sends the change back to the stage that owns the correction.

## Current work

The [Windows release](04_validation/output/m4-spatial-release/validation.md) starts the read-only graph workspace by default. Run `npm.cmd run build:spatial` from the root, then open [workspace.cmd](../experiments/spatial-host/workspace.cmd). The release build and launch instructions supersede older per-trial build directories.

[Three semantic zoom levels](04_validation/output/m4-three-zoom-levels/validation.md) supersede the initial readability bands. The workspace and lab retain titles at every distance.

The [readability sprint](04_validation/output/m4-spatial-readability/validation.md) adds contextual emphasis, projected density bands, a split text cache and weighted parent guides to the [native workspace](../experiments/spatial-host/workspace.cmd). Review [0013](../knowledge/decisions/0013-spatial-readability.md), cold layout, cache pressure beyond 160 small or 40 large pages, dense projections and live scope binding before cutover.

The [focus revision](04_validation/output/m4-pan-scope/validation.md) limits hover panning to the graph until explicit focus. The [WASD update](04_validation/output/m4-hover-pan/validation.md) focuses the graph under the pointer and paces motion at display refresh. The [clipping revision](04_validation/output/m4-ink-clipping/validation.md) keeps exposed rear glyphs visible through partial overlaps. The [layer stack](04_validation/output/m4-layer-stack/validation.md) adds Shift-wheel navigation, All layers, nearest-volume masking and smooth WASD to the [glass workspace](04_validation/output/m4-glass-workspace/validation.md). Launch [workspace.cmd](../experiments/spatial-host/workspace.cmd). Arbitrary layer masks remain planned. Keep production adoption separate.

The [organic graph](04_validation/output/m4-organic-graph/validation.md) now uses a [background layout worker](04_validation/output/m4-g2-layout-worker/validation.md). The Windows workspace passed delayed navigation and a tracked OSRS close and reopen with isolated preferences. After review replace character-count sizing with shaped text bounds and test incremental revisions, long titles, multilingual text and competing pins. Preserve stable centers, selection and camera. Profile cancellation on dense scenes and verify full application restart. Follow the [G2 hardening sequence](../SPATIAL-GRAPH.md#implementation-sequence-after-the-organic-trial) through search, reveal, neighborhoods, backlinks and relationship actions. Review [0011](../knowledge/decisions/0011-organic-spatial-layout.md) and the [Windows host](../knowledge/decisions/0010-windows-spatial-host.md) before production integration.

Start with [the spatial design](../SPATIAL-GRAPH.md#delivery-gates). The [G0 host probe](../experiments/spatial-host/README.md) runs on Windows. Host adoption remains open. Preserve the existing desktop flows until G2. The parallel context backlog starts with `m4-context-origins`. Distinguish global guidance, explicit selection and discovered evidence in the local inspector. Show why a typed relationship suggests another note and let the user decide whether to include it. [Provider selection](../knowledge/decisions/0005-first-model-provider.md), conversations and reviewed edits remain in [M4](../PROJECT.md#9-milestones-and-initial-acceptance-criteria).

Use [OSRS Account Progression](../fixtures/osrs/README.md) for primary development. For the next context run compare Mining and Sailing, then follow the crystal equipment branch. Keep the [Notes fixture](04_validation/output/m2-notes-fixture/validation.md) for its two intentional unresolved links and small graph regressions.

## Evaluate the experiment

During feature runs, note which files were loaded and approximate context size, whether the right material was retrieved, whether a fresh session could resume, how much review and maintenance took, and any stale documents encountered. Record evidence in the run's validation output. Compare equivalent work against a conventional repository workflow when feasible.
