# G0 Windows spatial host

This is a separate Tauri binary with a React WebView2 panel and a native Rust GPU viewport. It reads no vault. [Two sample blocks](src/scene.rs) illustrate the equipment plan and its resource requirement. The historical estimate and unknown balance come from the [OSRS fixture](../../fixtures/osrs/README.md).

## Reproduce

Use the [desktop prerequisites](../../README.md#run-the-windows-shell), including the optional local Rust environment if applicable. From the repository root install the existing frontend packages with `npm.cmd ci` if needed. Then run in PowerShell.

```powershell
Push-Location experiments/spatial-host
New-Item -ItemType Directory -Force icons | Out-Null
Copy-Item ../../src-tauri/icons/icon.ico icons/icon.ico
../../node_modules/.bin/vite.cmd build ui --outDir ../dist --emptyOutDir
cargo build --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
.\target\debug\kaleidos-spatial-host.exe --smoke
.\target\debug\kaleidos-spatial-host.exe
Pop-Location
```

Rebuild Vite before Cargo after UI edits. Smoke opens a temporary window and exits automatically. It requires a copyable surface for the single-frame depth check. Inspect `target/debug/g0-frame.png` for the native drawing only. The interactive run uses no readback.

## Manual checks

- Click each block and the center of the line. Check highlighting, the reported pick and keyboard focus. Press Tab, then type into the panel input. Check IME composition and keyboard navigation.
- Resize to minimum width, maximize, move between monitors with different scaling, and minimize and restore. Look for seams, blur, lost picks or a blank viewport. Check that the React panel remains usable. This sample fits the whole scene, so narrow sizes can shrink text below reading scale.
- Hide the graph. The webview should occupy the window. Show it and confirm selection survives. Open the native dialog and verify coverage and focus on return. Recreate the device and close the window normally.
- Compare CPU timing samples at a fixed size and DPI. The 24-frame loop blocks the probe UI deliberately. It includes acquisition, drawing and present submission. It cannot measure display latency. A reset explicitly destroys the probe device, then recreates resources. It does not simulate a driver crash.

## Boundaries

The [host](src/host.rs) owns one child HWND and keeps surface access on the UI thread. The [renderer](src/gpu.rs) owns the GPU resources and glyph cache. The [panel](ui/main.jsx) issues commands and displays status. Temporary polling, synchronous startup, per-frame uploads, fixed geometry, a flat text pass and Tauri's unstable child webview feature are experimental. See the [G0 evidence](../../development/04_validation/output/m4-spatial-host/validation.md) before reusing this approach.
