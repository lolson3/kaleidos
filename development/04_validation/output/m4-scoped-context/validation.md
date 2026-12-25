# M4 scoped context - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-scoped-context/requirements.md), [implementation](../../../03_implementation/output/m4-scoped-context/implementation.md) and [check](../../../03_implementation/output/m4-scoped-context/check.md).

## Result

The local inspector passed. The owner selected [OpenAI with a locally stored key](../../../../knowledge/decisions/0005-first-model-provider.md) and deferred conversation structure and write policy until after reviewing the inspector. M4 remains in progress. This build has no model connection, key setup or send action. The byte budget is for local context JSON. Future integration still needs model token limits and a review of the complete outbound request.

The owner authorized edits to the ignored working vault at `.local/vault-smoke/Notes`. Its Readme.MD includes a walkthrough with Field and Studio logs. The [tracked baseline](../../../../fixtures/Notes/Readme.MD) stays at 19 notes for M2 tests. The review build is under `src-tauri/target/context-inspector/debug` because the normal debug executable was open.

Workflow, project excerpts, M3 handoff, contracts and scoped vault and UI files used roughly 9,000 tokens. The brief and decision log needed a provider update. Review included repeated test suites and native checks on two local vaults. No independent resume or timed comparison was performed.

## Check

[Review](check.md).
