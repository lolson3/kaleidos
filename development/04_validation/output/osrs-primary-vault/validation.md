# OSRS primary vault - validation

## Inputs

[Requirements](../../../01_requirements/output/osrs-primary-vault/requirements.md), [implementation](../../../03_implementation/output/osrs-primary-vault/implementation.md) and [check](../../../03_implementation/output/osrs-primary-vault/check.md).

## Result

1. The primary test directory now contains only OSRS Account Progression. The former working Notes copy was archived with all 24 files. A fresh install and reset in a separate trial retained a sentinel edit in the archive and preserved all logical IDs with new local evidence. A Windows lock prevented renaming the open primary directory. Backed it up and synchronized only verified seed differences in place.
2. The [native check](../../../../src-tauri/src/vault/index.rs) resolved all 77 bindings, read every card and followed every path across two opens. The final index had 230 Markdown links, 95 authored relationships, zero unresolved targets, zero skipped files and zero disconnected IDs. Adjacent opening brackets in roadmap metadata initially produced a false wikilink. Whitespace and a guard in the source checker fixed it.
3. [Source checks](../../../../fixtures/osrs/verify.mjs) covered all twelve types, containment, labeled associations, field references, connected subgraph scopes and selected arithmetic examples. The 41 computation specifications and four counterfactual proposals keep unknowns distinct from zero. The timeline test checked the synthetic diff, chronological insertion and a restore in a temporary copy. The seed change key uses the native nanosecond prefix so later saves sort first.
4. [Canvas DOM checks](../../../../fixtures/osrs/check-canvas.mjs) passed for hierarchy traversal, grouping, search and full and scoped exports. Seven synthetic prompts and fourteen scenarios are labeled in [the fixture](../../../../fixtures/osrs/scenarios.json). No model access or game verification took place. The [coverage table](../../../../fixtures/osrs/README.md#development-coverage) distinguishes snapshot features from native ones. No pixel-level desktop review was performed.

All 29 standard Rust tests and 32 UI tests passed. The optional installed-vault test passed separately. Formatting, Clippy, TypeScript, Vite, link and whitespace checks passed. No new application executable is needed for data and tests.

ICM review included selected workflow contracts, preceding handoffs, identity and history formats, graph parsing, card and context code and fixture checks across multiple passes, roughly 16,000 reference tokens. Updated prior primary-vault guidance and retained historical runs. No independent resume or timing comparison. The next proposed run can use the Mining and Sailing selection and crystal-plan subgraph for context origins.

## Check

[Review](check.md).
