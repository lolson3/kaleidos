---
status: accepted
date: 2026-12-24
---

# 0004. Capture automatic note history in the vault

## Context

[Living history](../../development/01_requirements/output/m3-note-history/requirements.md) needs a record that survives restart, graph rebuilds and a move to another computer. The [history question](../../PROJECT.md#10-open-questions-for-the-project-owner) leaves the capture policy and revision granularity open.

## Decision

Record each successful user save or restore as one change set with a revision per affected note. Keep the previous and new contents, including the original text on the first edit of an existing note. Do not create a revision for each keystroke. Keep recorded versions until explicitly removed. Never silently prune them.

Store history under the vault's `.kaleidos/history` directory, separate from the disposable graph index. Markdown remains the current state. No Git repository is required.

Keep revision metadata local and refer to snapshot contents by stable opaque IDs through a storage interface. This leaves room for optional cloud offload without changing note paths or rewriting the timeline. M3 runs offline. Future offload must be opt-in, verify a recoverable remote copy before removing local bytes, and distinguish unavailable content from a deleted note.

## Rationale and consequences

Copying the entire vault carries its history, including content that was later removed from a note. Backups, sync tools and shared archives can expose older text. The vault must be writable and storage grows over time. Keeping revisions in local app data would avoid including them in ordinary vault copies, but moving a vault would require a separate migration or backup.

Restore should create a new revision. Never silently replay an interrupted write over a newer file. Present observed external changes with unknown origin when the author is unavailable. Files may change between observations, so the record cannot guarantee every intermediate external version.

## Review

The project owner approved this initial policy on 2026-12-24 with the condition that future external cloud storage can offload history. No cloud provider or upload was approved.
