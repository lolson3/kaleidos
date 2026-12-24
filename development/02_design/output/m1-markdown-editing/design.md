# M1 Markdown editing · design

## Inputs

[Requirements](../../../01_requirements/output/m1-markdown-editing/requirements.md) and [check](../../../01_requirements/output/m1-markdown-editing/check.md).

## Result

Use a native text area for Markdown source and reuse the inert renderer. Keep the original text and draft separate. Block navigation during editing, confirm discards, and intercept native close. Save a copy by entering a fresh name.

Pass the original text or a new-file marker to one serialized Rust command. Stage UTF-8 in an exclusively created sibling, sync it, compare existing bytes immediately before replacement, and publish new names using a non-overwriting hard link. Remove staging files after ordinary failures. A final check and rename cannot exclude every simultaneous external replacement.

## Check

Test editing, preview, recovery and navigation in React. Test persistence, conflicts, failure cleanup and path boundaries with temporary Rust fixtures. Exercise the Windows app on disposable files. See [review](check.md).
