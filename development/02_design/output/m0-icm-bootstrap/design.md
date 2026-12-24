# M0 ICM bootstrap · Design

## Inputs

[M0 requirements](../../../01_requirements/output/m0-icm-bootstrap/requirements.md) and the [proposed repository layout](../../../../PROJECT.md#4-initial-repository-layout-proposal-for-icm-refinement).

## Result

Use a small [root router](../../../../AGENTS.md), four [numbered development contracts](../../../CONTEXT.md), and a [decision shelf](../../../../knowledge/decisions/CONTEXT.md). Place the same change ID beneath each stage's output directory. Use [one blank stage record](../../../../_templates/change-stage.md) across the workflow. Create architecture and research shelves, app code, and fixtures when they have concrete content.

The [technology table](../../../../PROJECT.md#3-technology-decisions) and [open questions](../../../../PROJECT.md#10-open-questions-for-the-project-owner) retain their existing statuses. For M1, resolve the parts of the platform, frontend, and vault-format questions that affect its first implementation. The remaining choices can be resolved in their affected milestones.

## Check

Use the [M0 validation contract](../../../04_validation/CONTEXT.md) to walk the routes, verify the handoffs, and record review. The project owner approved this design on 2026-12-23. See [decision 0001](../../../../knowledge/decisions/0001-icm-development-workflow.md).
