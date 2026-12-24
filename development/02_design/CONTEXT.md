# 02 Design

Describe the smallest design that satisfies the accepted requirements.

## Inputs

- Working: `../01_requirements/output/<change-id>/requirements.md` and its recorded check.
- Reference: `../../PROJECT.md` for relevant constraints and technology status. Follow affected decisions via `../../knowledge/decisions/CONTEXT.md`.

## Process

Specify the touched boundaries, the data or workflow that crosses them, relevant failure behavior, and how each acceptance criterion will be verified. Surface open choices where they affect this change. Use the [stage template](../../_templates/change-stage.md) and link any durable decision record from the handoff.

## Outputs

Write `output/<change-id>/design.md`. The [M0 design](output/m0-icm-bootstrap/design.md) is the proposed workspace structure for human review.

## Check

Trace each criterion to the design and a verification method. Obtain owner review for choices that require it. M0 implementation here is the development workspace itself. The [brief's review gate](../../PROJECT.md#8-development-experiment-icm) applies before creating the application scaffold.
