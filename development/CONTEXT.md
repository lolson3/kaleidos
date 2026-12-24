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

[M1 vault consistency passed automated checks](04_validation/output/m1-vault-consistency/validation.md). Start [requirements](01_requirements/CONTEXT.md) for `m2-link-index` using the [milestone criteria](../PROJECT.md#9-milestones-and-initial-acceptance-criteria).

## Evaluate the experiment

During feature runs, note which files were loaded and approximate context size, whether the right material was retrieved, whether a fresh session could resume, how much review and maintenance took, and any stale documents encountered. Record evidence in the run's validation output. Compare equivalent work against a conventional repository workflow when feasible.
