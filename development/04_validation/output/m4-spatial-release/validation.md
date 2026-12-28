# Spatial workspace release - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-release/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-release/implementation.md) and [check](../../../03_implementation/output/m4-spatial-release/check.md).

## Result

On Windows the [launcher](../../../../experiments/spatial-host/workspace.cmd) runs experiments/spatial-host/target/release/kaleidos-spatial-host.exe. The local executable is 19,577,856 bytes. It embeds the spatial UI and requires the WebView2 runtime. It retains read-only vault commands and local placement preferences.

- The release workspace passed workspace.cmd --smoke with the OSRS fixture on DX12. The direct launch path needs no --workspace flag.
- node-lab.cmd --smoke passed simulated camera drag and presentation. workspace.cmd --probe --smoke passed the diagnostic scene.
- 44 frontend, 26 spatial and 30 vault tests passed. The 30 include the separately enabled installed fixture round trip. TypeScript, both frontend builds, Rust formatting and spatial Clippy passed.
- Removed four spatial build variants, three earlier desktop test targets and the obsolete spatial debug cache. Kept the release locally and preserved vault data and source-backed review evidence. Binary outputs are ignored. Rebuild from the branch with npm.cmd run build:spatial.

The [three-level review](../m4-three-zoom-levels/validation.md) and [multi-domain results](../m4-spatial-readability/validation.md) cover the renderer. Production cutover and installer packaging remain separate.

## Check

[Review](check.md).
