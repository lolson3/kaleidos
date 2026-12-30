# Spatial host prototype - design

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-host/requirements.md) and [check](../../../01_requirements/output/m4-spatial-host/check.md). Apply the [integration evaluation](../../../../architecture/SPATIAL-GRAPH.md#rust-integration-evaluation).

## Result

Use a separate Windows Cargo package sharing the locked Tauri version and React tooling. Bound WebView2 to a control strip beside a native child surface. This avoids competing with a full-window webview. Limit IPC to commands and reports. Own the surface on the window thread, destroy before child release, and handle zero size and device reset. Exercise a pure scene and hit tests, a wgpu depth pass and glyphon labels. Provide an interactive build and bounded self-test. Report host timings separately from GPU completion or end-to-end latency.

## Check

[Review](check.md).
