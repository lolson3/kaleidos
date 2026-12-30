# Shared project model - validation

## Inputs

[Requirements](../../../01_requirements/output/shared-project-model/requirements.md), [implementation](../../../03_implementation/output/shared-project-model/implementation.md) and [implementation check](../../../03_implementation/output/shared-project-model/check.md).

## Result

Reviewed the [brief](../../../../PROJECT.md) against the [architecture](../../../../architecture/ARCHITECTURE.md) and traced the [Harbor Radio example](../../../../architecture/ARCHITECTURE.md#acceptance-walkthrough) on paper.

1. The recording keeps its identity across two views, a file move and index rebuild. The rights constraint needs no file. Authored relationships and structured fields survive rebuilding. Ambiguous moves require repair.
2. Selection includes an unrelated budget item. Subgraph includes the constraint and running order via the recording. A sibling reply leaves both views unchanged. Promotion links the applied revision back to the message. A Global conversation can inspect that revision.
3. The request flow retains all three source labels, screens discoveries before reading and before sending, and checks destination and model limits. Selecting a restricted item confers no rights.
4. Sections 6.2–6.5 connect topology, expanded card, document tab, discussion overlay and review. Placements reference shared IDs. Accepted changes refresh both views while preserving drafts.
5. Rejection leaves the schedule intact. A concurrent edit invalidates approval. Partial outcomes are explicit. Restore appends a revision. Message ancestry and project revision ancestry remain separate.
6. The transition table accounts for path-based tabs and history, geometric zoom and local preview. Sections 9–10 preserve earlier milestones and separate foundational work, later capabilities and unresolved choices. The next proposed run compares identity storage and safe adoption in existing vaults.

ICM review used routing, stage contracts, templates, brief, decisions, previous handoffs and selected source sections. The brief and architecture together cover roughly 9,000 tokens. The old workflow pointer still awaited the two decisions and now routes to the next action. Maintenance involved one brief, one technical reference, decision records and short routing edits. Followed the routes in-session. No independent resume trial, timed comparison or application tests were performed for this documentation change.

## Check

[Review](check.md).
