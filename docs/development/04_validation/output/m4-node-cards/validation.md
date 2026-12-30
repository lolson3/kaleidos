# Read-only graph cards - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-node-cards/requirements.md), [implementation](../../../03_implementation/output/m4-node-cards/implementation.md) and [check](../../../03_implementation/output/m4-node-cards/check.md).

## Result

1. [Rust card tests](../../../../../src/native/src/vault/card.rs) verified the First Light fixture, frontmatter separation, link labels, Unicode limits, fallback title and empty text. [UI tests](../../../../../src/ui/App.test.tsx) exercised Enter, pointer selection and directed links.
2. Following a card link kept the tab count unchanged. Open note added a tab. Returning to the graph retained the SVG view box and refreshed the excerpt. Graph, backlink, tab, filter and wheel regressions passed.
3. [Binding tests](../../../../../src/native/src/vault/identity/tests.rs) rejected a disconnected ID and a replacement at its original path, then retrieved the intended document after reconnection. Plain inspection left no metadata. Invalid sessions and paths failed. A delayed response did not replace the latest selection. Retry succeeded after a simulated reconnection.

28 Rust tests and 31 UI tests passed. Formatting, Clippy with denied warnings, TypeScript, Vite, Windows debug build and Git whitespace passed. No native window interaction or visual layout check. Cards are saved excerpts and link counts remain tied to the graph snapshot. Next proposed increment is typed relationships.

ICM review covered stage contracts, current work, scoped graph and identity code, tests and the radio fixture in several passes of roughly 10,000 tokens. Updated the transition table and workflow route. No independent resume or timed comparison.

## Check

[Review](check.md).
