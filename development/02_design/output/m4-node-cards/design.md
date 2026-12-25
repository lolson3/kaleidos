# Read-only graph cards - design

## Inputs

[Requirements](../../../01_requirements/output/m4-node-cards/requirements.md) and [check](../../../01_requirements/output/m4-node-cards/check.md).

## Result

1. Add an explicit inspection mode with one responsive detail card beside the SVG. Use full snapshot edges for navigation and label the direction. Keep the canvas and its transforms mounted.
2. Fetch one saved document on demand via a Rust command using the existing session and identity checks. Extract the first heading and prose paragraph as bounded text using the existing Markdown parser. Keep fallback labels and clear failures.
3. Discard outdated results on selection or tab changes. Re-read on return and on explicit refresh. Test parsing, replacement and disconnection, session boundaries, keyboard and pointer selection, graph preservation and stale promises. Run the existing Rust, React and build checks.

## Check

[Review](check.md).
