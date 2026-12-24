# M1 Markdown editing · requirements

## Inputs

The owner requested the [next change](../../../04_validation/output/m1-vault-access/validation.md). Follow [vault editing](../../../../PROJECT.md#61-vault-and-editing) and [safe writes](../../../../PROJECT.md#7-non-functional-requirements).

## Result

1. Create a UTF-8 Markdown note in the displayed folder without replacing a file. Edit source and preview a draft before explicitly saving.
2. Reopen saved content after restart. Preserve frontmatter, unfamiliar syntax, BOM and uniform line endings. Retain drafts on errors and guard navigation and window close.
3. Refuse stale saves when the original changed or disappeared. Offer saving a separate copy without overwriting the external edit.
4. Apply session, path, reparse point, extension and size checks to writes. Avoid partial destination files.

Automatic watching, moving, renaming, link resolution and history remain separate. This slice requires no metadata migration or editor library commitment.

## Check

[Review](check.md).
