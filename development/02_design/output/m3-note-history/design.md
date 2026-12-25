# M3 living history - design

## Inputs

[Requirements](../../../01_requirements/output/m3-note-history/requirements.md), [check](../../../01_requirements/output/m3-note-history/check.md), [decision 0004](../../../../knowledge/decisions/0004-note-history.md) and [recovery constraints](../../../../PROJECT.md#7-non-functional-requirements).

## Result

1. Lazily create .kaleidos/history through the root capability. Exclude the reserved metadata directory from navigation. Sync immutable before and after snapshots and a pending JSON record before publishing Markdown. Recheck the destination, then mark the record complete. Test byte preservation, restart, index isolation and first edits.
2. Return local metadata newest first. Offer Activity and per-note History with an operation, source, time, path and IDs. Flag gaps between recorded contents and the next observed version as external or unknown. Never modify a file on read. Test scope and differences.
3. Resolve a selected record on demand. Show a bounded line diff and both versions. Restore only after confirmation with expected path, snapshot ID and reviewed disk contents. Reuse save protections and record the source reference. Exercise restore after changes and deletion.
4. Abort before publication on storage failures. Leave interrupted pending records explicitly unconfirmed for manual review. Never replay automatically. Test stale bases, incomplete records, links and invalid paths.
5. Store complete text separately via a Rust snapshot interface keyed by SHA-256 content IDs. Check bytes on read. Metadata stays local and listable without snapshot access. Test missing or corrupt content and storage substitution. No upload or remote dependency.

Use disposable Rust fixtures, mocked IPC UI tests, TypeScript build, Rust formatting and a Windows debug build.

## Check

[Review](check.md).
