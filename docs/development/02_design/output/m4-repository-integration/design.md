# m4-repository-integration · design

## Inputs

[Requirements](../../../01_requirements/output/m4-repository-integration/requirements.md) and [check](../../../01_requirements/output/m4-repository-integration/check.md).

## Result

1. Keep one executable. Dispatch Windows graph flags before desktop startup, with a separate read-only invoke handler. Reuse the desktop configuration, clear its initial window only in spatial mode and retain the placement namespace. Load the appropriate UI by webview label. Exercise desktop startup, graph, probe and lab.
2. Merge native sources into src/native/src/spatial and web files into src/ui/spatial. Compare working copies before removing originals. Consolidate manifests, lock, permissions, scripts and generated paths. Check the combined suites.
3. Move reference guides into docs. Route current work from the root, rewrite relative links across historical records and verify destinations. Keep historical evidence and local toolchains.

## Check

[Stage review](check.md)
