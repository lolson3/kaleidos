# m4-source-layout · design

## Inputs

[Requirements](../../../01_requirements/output/m4-source-layout/requirements.md) and [review](../../../01_requirements/output/m4-source-layout/check.md).

## Result

1. Inventory and hash source files before moving both trees. Retain the Cargo module structure and root npm package. Verify content before editing paths.
2. Point the HTML entry, TypeScript include, Cargo invocation, Tauri frontend output and both sample-data imports at their new relative locations. Check Tauri discovery, frontend and native suites, release startup, probe, lab and workspace smoke tests.
3. Rebase the guides and ICM references, check relative destinations, validate generated path ignores and ensure the local notes stay excluded.

## Check

[Stage review](check.md)
