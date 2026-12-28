# G2 glass nodes - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-glass-workspace/requirements.md), [implementation](../../../03_implementation/output/m4-glass-workspace/implementation.md) and [check](../../../03_implementation/output/m4-glass-workspace/check.md).

## Result

![OSRS workspace after right drag](glass-network.png)

- [Overhead](g1-frame.png), [second layer](organic-depth.png), [leaves](organic-leaves.png), [Mining](organic-reading.png) and [orbit around Mining](glass-orbit.png) show the actual GPU workspace. Preview text stays upright with continuous glass edges. The overview has eight nodes. Zoom reveals detailed saved content. The workspace still shows one layer at a time.
- On Windows DX12 with RTX 4090 both OSRS and flat launcher checks passed. Covered native drag and orbit, selection, relationship inspection, pin persistence, group navigation, layer changes, resize, tab return, drafts, modal coverage and device recovery. An initial relationship label could not fit between the enlarged nodes. Additional candidate offsets restored the existing link pick check. The standalone host depth probe passed.
- Seventeen Rust tests include projected picking, side overlap, selection state, pivot stability and motion inversion. One frontend cancellation assertion failed while suites ran concurrently. All 42 passed on an isolated rerun without modifying the test. TypeScript, formatting and strict Clippy passed.
- Near side-on, vertical movement on the XY plane is ambiguous and constrained. Fit restores top-down placement. Old positions may require spacing repair. Conflict handling keeps saved pin coordinates. Edge strokes can cross text. Small labels on crowded layers require zoom. The bounded atlas checks label overlap within each 80-node batch. Larger scenes, physical mixed DPI and full production parity remain open.

## Check

[Review](check.md).
