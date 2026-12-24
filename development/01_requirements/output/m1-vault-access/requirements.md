# M1 vault access · requirements

## Inputs

The owner requested the [next change](../../../04_validation/output/m1-desktop-shell/validation.md) under [vault and editing](../../../../PROJECT.md#61-vault-and-editing) and [local-first constraints](../../../../PROJECT.md#7-non-functional-requirements).

## Result

1. Choose an existing Windows folder with a native picker. Cancel preserves the current view. Switching or closing clears prior content.
2. Browse one directory at a time, navigate back to the root, and distinguish empty folders. Show folders and Markdown files, including uppercase extensions.
3. Read UTF-8 Markdown offline without writing files or loading external resources. Handle missing or unreadable notes visibly and allow another selection.
4. Refuse traversal, linked paths outside the vault, non-Markdown reads and requests from a prior vault.

Editing, indexing, watching, link resolution and cross-vault support are deferred. Opening a folder makes no compatibility or migration changes.

## Check

[Requirements check](check.md).
