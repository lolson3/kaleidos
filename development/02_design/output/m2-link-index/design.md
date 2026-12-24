# M2 link index - design

## Inputs

[Requirements](../../../01_requirements/output/m2-link-index/requirements.md), [check](../../../01_requirements/output/m2-link-index/check.md), [desktop stack](../../../../knowledge/decisions/0003-desktop-stack.md) and [constraints](../../../../PROJECT.md#7-non-functional-requirements).

## Result

1. Rust traverses the scoped directory once per snapshot, parses Markdown events with pulldown-cmark and resolves paths using M1 normalization. Return sorted vault-relative paths, distinct directed edges and counts over IPC. Test aliases, code, external and ambiguous links, isolated notes and boundary failures on disk.
2. Use a dependency-free SVG prototype with a deterministic layout, path search, zoom, pan and direction filters. Test graph controls and opening nested paths. Defer a graph library decision pending representative vaults.
3. Offer backlinks in reading mode. Reuse scoped navigation, keep draft controls locked and unmount the view on navigation. Test backlink navigation and switching.
4. Build a fresh in-memory snapshot on opening either view or selecting Rebuild. Label snapshot behavior. Clone the directory capability under lock and scan off-thread with cooperative cancellation. Test rebuilds, cancellation and stale results. Run both suites and a Windows build.

## Check

[Review](check.md).
