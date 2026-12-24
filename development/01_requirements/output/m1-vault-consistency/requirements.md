# M1 vault consistency - requirements

## Inputs

The owner requested continuation from [Markdown editing](../../../04_validation/output/m1-markdown-editing/validation.md). Follow [M1](../../../../PROJECT.md#9-milestones-and-initial-acceptance-criteria) and [vault editing](../../../../PROJECT.md#61-vault-and-editing).

## Result

1. Automatically detect changes in the visible folder and open note, including creation, replacement and deletion. Ignore obsolete results after navigation or a vault switch.
2. Preserve an active draft, warn before saving over changed or missing content and retain copy recovery. Test replacement during a pending write.
3. Navigate local Markdown links and common wikilinks within the vault. Report missing or ambiguous targets safely. Keep external content inert.
4. After restart and manual reopen, read saved text and resolve links from disk.

Exclude graph indexing, plugin compatibility, renaming, session restoration and unsaved draft persistence.

## Check

[Review](check.md).
