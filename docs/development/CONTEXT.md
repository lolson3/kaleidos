# Development workflow

One run delivers one feature or coherent change. Use a unique kebab-case change ID across all four stages.

| Stage | Handoff |
| --- | --- |
| [01 Requirements](01_requirements/CONTEXT.md) | Outcome, scope, and observable acceptance criteria |
| [02 Design](02_design/CONTEXT.md) | Boundaries, design choices, and verification plan |
| [03 Implementation](03_implementation/CONTEXT.md) | Links to changed files and reproducible check commands |
| [04 Validation](04_validation/CONTEXT.md) | Acceptance evidence and remaining work |

## Start or resume

Start a run by copying the [stage template](../_templates/change-stage.md) to `01_requirements/output/<change-id>/requirements.md`. Create each output directory as its stage starts. Keep `<change-id>` identical across stages. Keep implementation in the repository and link to it from the run record. Put lasting rationale in the [decision log](../decisions/CONTEXT.md).

For a given change ID, walk the stages in order. A missing output means that stage has yet to produce a handoff. A handoff advances only after its contract's check passes. Record a human review with reviewer and date in the handoff. For an automated or model check, write `check.md` beside the output with first line `pass` or `fail: <why>`, followed by evidence. If a checked input or output changes, rerun the affected check before continuing. A failed check sends the change back to the stage that owns the correction.

## Current work

The [source layout](04_validation/output/m4-source-layout/validation.md) groups [React](../../src/ui) and [Tauri](../../src/native) under src. Keep build commands rooted at the repository.

The [documentation and local vault migration](04_validation/output/m4-docs-local-notes/validation.md) records the layout and Git history changes. Keep note sources local under [vaults](../../vaults).

The [repository integration](04_validation/output/m4-repository-integration/validation.md) brings both interfaces into one executable. [Build Kaleidos](../../README.md#run-the-windows-shell) from the root. Launch the executable for the editable desktop or [workspace.cmd](../../src/native/workspace.cmd) for the read-only GPU graph. The [Windows guide](../guides/windows.md) supersedes trial build paths in earlier records.

The [shaped footprint run](04_validation/output/m4-shaped-footprints/validation.md) covers revisions, long and multilingual titles, pin conflicts and drag clearance. Next profile cold and warm layout and cancellation on dense scenes, including measurement cache overflow. Verify full application restart. Follow [G2 hardening](../architecture/SPATIAL-GRAPH.md#implementation-sequence-after-the-organic-trial) and [readability validation](04_validation/output/m4-spatial-readability/validation.md) before interaction parity and host adoption. Keep desktop editing available.

The parallel context backlog starts with `m4-context-origins`. Distinguish global guidance, explicit selection and discovered evidence in the local inspector. Show why a typed relationship suggests another note and let the user decide whether to include it. [Provider selection](../decisions/0005-first-model-provider.md), conversations and reviewed edits remain in [M4](../PROJECT.md#9-milestones-and-initial-acceptance-criteria).

Use [generated examples](testing.md) for reproducible checks. Keep personal vaults, supporting files and captures local. Historical runs describe the data used at the time. Private examples are anonymous and their captures stay outside shared documentation.

## Evaluate the experiment

During feature runs, note which files were loaded and approximate context size, whether the right material was retrieved, whether a fresh session could resume, how much review and maintenance took, and any stale documents encountered. Record evidence in the run's validation output. Compare equivalent work against a conventional repository workflow when feasible.
