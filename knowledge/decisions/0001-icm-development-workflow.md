---
status: accepted
date: 2026-12-07
---

# 0001. Use a four-stage ICM development workflow

## Context

The [project brief](../../PROJECT.md#8-development-experiment-icm) confirms the ICM experiment and proposes a repeatable workflow per feature or coherent change. The project needs to preserve intent and resume work from disk as features evolve.

## Decision

Use four stage contracts and one change ID across their outputs. Keep enduring rationale in this decision shelf and link code from stage handoffs. Establish the workspace in M0, then add other shelves and ecosystem-specific directories when real work needs them.

Use ICM Architect in Build mode. The installed skill entry, core and forms references, and the three contract starters used here match [upstream commit `8bc2f5610d3843b3ffa31a142effe6b6337fef3c`](https://github.com/RinDig/icm-architect/commit/8bc2f5610d3843b3ffa31a142effe6b6337fef3c), with line endings normalized for comparison.

## Rationale and consequences

Stage ownership and explicit handoffs make it possible to resume one change from a small set of files. Per-change subdirectories adapt the skill's flat stage output to keep concurrently authored feature records distinct. This adds a small amount of writing and review to each change. Evaluate that cost against the evidence collected in [validation](../../development/04_validation/CONTEXT.md).

## Review

The project owner approved the [M0 design](../../development/02_design/output/m0-icm-bootstrap/design.md) on 2026-12-23. Approval covers the workflow and workspace layout only.
