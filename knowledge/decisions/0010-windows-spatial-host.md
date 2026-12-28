---
status: proposed
date: 2026-12-25
---

# 0010. Use a native wgpu viewport for the Windows graph

## Context

[0009](0009-spatial-graph.md) requires one Rust GPU scene. The [first test](../../development/04_validation/output/m4-spatial-host/validation.md) verified sibling regions. The [workspace trial](../../development/04_validation/output/m4-spatial-workspace/validation.md) placed the native child in the graph tab. The [recovery trial](../../development/04_validation/output/m4-spatial-recovery/validation.md) checked hardware, software and unsupported adapters.

## Proposed decision

Use wgpu with DX12 as the preferred Windows backend for the G1 prototype. Keep one Rust child viewport with React controls in the existing window. Pass bounds, visibility and user intent across the bridge. Keep adapter selection, rendering and picking inside Rust. Use glyphon for initial top-down labels and test oblique text before G3. Preserve a text-accessible navigation path when presentation fails.

Prepare a candidate on a worker and verify it against the actual surface. If incompatible, request a surface-compatible adapter. Make any use of software rendering visible. Treat explicit adapter overrides as diagnostics. Do not persist enumeration indexes. Retain project state and selection on the host while reconstructing disposable graphics resources.

## Rationale and consequences

The workspace approach preserves navigation, editor locks and native focus within one window. It avoids framebuffer copies. Its risks include Tauri's unstable child webview API, geometry coordination and native stacking above HTML. Hide the child before displaying overlapping web dialogs. A standalone window fails the workspace requirement. Keep a Wasm host as a contingency only if native integration proves untenable.

The Windows trials do not establish portability to other desktop systems. The software adapter is useful for compatibility testing. The [G1 overview](../../development/04_validation/output/m4-g1-overview/validation.md) exercises eight live blocks and typed links. Dense graphs still require profiling.

## Review

Pending owner review. The [asynchronous recovery trial](../../development/04_validation/output/m4-async-recovery/validation.md) moved replacement preparation and cancellation cleanup off the UI thread. Before enabling this by default, verify physical keyboard and IME behavior, test unequal monitor scales and another hardware adapter, and review OSRS readability in the interactive workspace. The existing application remains usable during evaluation.
