# m4-source-layout · requirements

## Inputs

The owner approved the layout trial in the [local vault migration](../../../04_validation/output/m4-docs-local-notes/validation.md). Follow the [project layout](../../../../PROJECT.md#4-repository-layout).

## Result

1. Group the existing React and Tauri projects in src/ui and src/native. Preserve both entry points, uncommitted changes and local vault exclusions.
2. Run the same desktop build from the root. Verify Tauri discovery, tests, editable startup and GPU workspace behavior.
3. Update source links, setup instructions, generated output exclusions and stage commands. Check the repository for obsolete paths.

## Check

[Stage review](check.md)
