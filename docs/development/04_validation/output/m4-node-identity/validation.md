# Durable node identity - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-node-identity/requirements.md), [implementation](../../../03_implementation/output/m4-node-identity/implementation.md) and [check](../../../03_implementation/output/m4-node-identity/check.md).

## Result

1. [0007](../../../../decisions/0007-vault-local-identity.md) records the owner's choice. The [file tests](../../../../../src/native/src/vault/identity/tests.rs) verify no metadata after inspection and indexing, byte-for-byte adoption with BOM, CRLF and custom frontmatter, and readable legacy evidence in Activity.
2. A copy received its own ID. A note moved to Field/Log.md retained its original ID and history through explicit reconnection, restore, in-place external edit, fresh Vault instance and graph rebuild.
3. Matching text at the old path did not authorize save or restore. Reconnection redirected restore only to the moved note. Duplicate bindings, corrupt JSON, writer contention, obsolete review and same-byte replacement during save were rejected.
4. The [UI suite](../../../../../src/ui/App.test.tsx) checked explicit assignment and confirmation before reconnecting. All 26 UI and 25 Rust tests passed. Rust formatting, Clippy with warnings denied, debug Tauri build with TypeScript and Vite, and Git whitespace checks passed. The [walkthrough](../../../../guides/desktop.md#assign-and-reconnect-node-ids) covers manual desktop verification. No native click-through or Unix run.

File evidence can be recycled. Replacing editors and copied vaults may require reconnection. The note and metadata have separate publication steps. Back up both. Tabs, links and context still use paths. Next proposed change is ID-aware navigation and explicit selection.

ICM review loaded workflow contracts, prior handoffs, relevant brief and schema sections, templates, and scoped Rust and UI files in several passes totaling roughly 20,000 tokens. The storage question and path-only history description needed updates. Routing now points to the next run. No independent resume or timed comparison.

## Check

[Review](check.md).
