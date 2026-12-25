# OSRS primary vault - design

## Inputs

[Requirements](../../../01_requirements/output/osrs-primary-vault/requirements.md) and [check](../../../01_requirements/output/osrs-primary-vault/check.md). Use existing version 1 JSON schemas and native Markdown cards.

## Result

Keep canonical seed Markdown and a portable manifest in fixtures/osrs. A Node script materializes an isolated working copy with deterministic IDs, local file evidence and relationship history. Archive earlier working folders without deleting them. Keep the reset restricted to a marked fixture. Verify with a fresh generation and the actual Rust vault reader.

Map categories to contains edges. Reserve requires and constrains for actual dependencies and restrictions. Use labeled Markdown links for other associations. Separate field dependencies, presentation levels, scoped prompts and synthetic proposals in metadata. Provide an offline navigable canvas and JSON exports for fixture review outside the app. Test arithmetic, closure of references, vault reads, index rebuild, re-open and history without adding a computation or conversation engine.

## Check

[Review](check.md).
