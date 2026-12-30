# 04 Validation

Verify the actual result against the agreed acceptance criteria.

## Inputs

- Working: `../03_implementation/output/<change-id>/implementation.md` and its recorded check, and `../01_requirements/output/<change-id>/requirements.md`.
- Reference: the specific design checks, files, or fixtures linked by the handoff.

## Process

Run the listed checks against the current files. Record observed results against each acceptance criterion, including failures, limitations, and the next action. Use the [stage template](../../_templates/change-stage.md). For M0, start at [AGENTS.md](../../../AGENTS.md) and use the repository files alone to locate goals, technology status, current work, the latest decision, and the next action.

## Outputs

Write `output/<change-id>/validation.md` with supporting evidence as needed. The [M0 record](output/m0-icm-bootstrap/validation.md) tracks the bootstrap review and walk.

## Check

Pass only when each acceptance criterion has evidence and any required human review is recorded. Return failures to the stage that owns the correction.
