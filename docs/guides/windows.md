# Windows spatial workspace

This Tauri executable combines the React WebView2 panel with a native Rust GPU viewport. Launch Kaleidos with `--workspace` for the read-only vault workspace. The default launch opens the editable desktop. The same executable supports the node lab with `--node-lab` and the isolated two-block diagnostic with `--probe`. Neither diagnostic needs a vault.

## Glass workspace build

Open [workspace.cmd](../../src/native/workspace.cmd) or `src\native\target\release\kaleidos.exe --workspace`, choose a vault and select Graph. See the [three zoom levels](../development/04_validation/output/m4-three-zoom-levels/validation.md) and [layout review](../development/04_validation/output/m4-spatial-readability/validation.md). Build using the instructions under [Reproduce](#reproduce).

The graph opens overhead. Shift + wheel moves through the layer selector. Scroll down for deeper layers and up from Layer 1 for **All layers**. The combined view opens angled. Each occurrence keeps its own plane coordinates. Nearer cubes mask only the geometry and text directly behind their silhouettes. Hover over the graph and hold WASD to pan. Leaving the graph stops hover-based movement. Left-click the graph or choose Settings > Keyboard to keep panning outside its bounds until focus changes. Text fields and selectors retain their keys. Right-drag orbits around the inspected node or viewport center. In keyboard mode press 1, 2 or 3 for top, angled or side. F or Settings > Fit frames the current view, overhead for individual layers and angled for All layers. Wheel zoom and middle-drag pan are unchanged. Near side-on, vertical dragging cannot resolve depth on the plane. Return overhead for precise placement. Square footprints can require local spacing repairs for old arrangements. Existing conflict handling retains stored pin coordinates.

## Reading the graph

Select a note or inspect a line to emphasize immediate neighbors and see quieter second-hop connections. Ctrl-click to combine neighborhoods. The context selection and links crossing a focused group also contribute. Violet lines include rolled members. Use **Settings > Inspect graph** for coincident paths and the inspector for each original connection. **Context emphasis** toggles the effect. Filters leave the vault and context discovery untouched.

In **Settings > Layout** choose session spacing and relationship weights. Apply, then use **Reflow unpinned** for an existing arrangement. Increasing the minimum gap can repair local conflicts. Valid prior positions stay stable during ordinary navigation.

Zoom through three levels. The title stays visible at every distance. The intermediate view adds type and status when available. The close view shows the full preview. Optional frontmatter can rank scalar fields and identify a status. For example:

~~~yaml
type: Component
data: {"owner":"Platform","state":"Review","replicas":3}
display: {"properties":["data.state","data.owner"],"status":"data.state"}
~~~

The preview reader supports simple key lines and inline JSON objects. It does not interpret arbitrary YAML. For the two generated fixtures run `node vaults/spatial.mjs` at the repo root. For each returned folder set KALEIDOS_FIXTURE to that path and run `.\src\native\workspace.cmd --smoke --spatial` from the root. The [review record](../development/04_validation/output/m4-spatial-readability/validation.md) includes the camera captures.

## Node lab

Open [node-lab.cmd](../../src/native/node-lab.cmd) after building. It launches a standalone Windows GPU scene. The title bar lists the controls. No project is opened. The [fixture adapter](../../src/native/src/spatial/node_lab.rs) uses six built-in examples, with four requires links. No vault files are embedded. The two fixed elevations are test placements.

| Input | Effect |
| --- | --- |
| Hold the right button and drag / arrow keys | Orbit about the scene center. Horizontal motion turns around the layers. Vertical motion tilts between overhead, side and underside. |
| 1 / 2 / 3 | Top, angled or side orthographic view |
| N | Next note in single mode |
| L / S | Toggle linked scene or show default, hover, selected and multi examples |
| O / D | Cycle tint opacity or volume depth |
| P | Cycle add, edit, remove and clear |
| Wheel or + / - | Zoom about scene center |
| Hover / click / Ctrl-click | Inspect feedback, select or toggle membership |
| 0 / Escape | Reset to one sample or exit |

Run `.\src\native\node-lab.cmd --smoke` to test a simulated right drag and present a short preset sequence and exit. Run `.\src\native\target\release\kaleidos.exe --node-captures` to write PNGs under the executable's node-captures directory and compare reversed overlap pixels. See [rendering contract](../architecture/SPATIAL-NODE.md) and [review frames](../development/04_validation/output/m4-floating-ink/validation.md).

## Reproduce

Use the [desktop prerequisites](../../README.md#run-the-windows-shell), including the optional local Rust environment if applicable. From the repository root install the existing frontend packages with `npm.cmd ci` if needed. Then run in PowerShell.

```powershell
npm.cmd run build:desktop
Push-Location src/native
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
.\workspace.cmd --probe --smoke
.\workspace.cmd --probe
Pop-Location
```

Rebuild with the same npm command after UI or Rust changes. Smoke opens a temporary window and exits automatically. It requires a copyable surface for the single-frame depth check. Inspect `target/release/g0-frame.png` for the native drawing only. The interactive run uses no readback.

## Workspace trial

After building above, run from the repository root. Use the workspace flag on the desktop executable.

```powershell
.\src\native\target\release\kaleidos.exe --workspace
```

Choose the [generated exhibition vault](../development/testing.md), then Graph. The breadcrumb opens the frame document. Inspect Components and choose **Enter group**, then repeat with Assembly. Back restores the parent camera and inspection. Close with the normal tab controls.

Use the layer selector to jump directly among the 8, 29 and 39 peers in this vault. Entering a group starts a new count at its children. All layers shows all 76 occurrences together. Settings lets you hide containment lines in this view. Settings contains the accessible inspection list, Fit, keyboard help, predicate filters, References, Roll up, Reindex and diagnostics. References start enabled and appear lighter than typed connections. Select a route or its list entry to inspect contributing IDs. Zoom to note centers a preview at reading scale.

### Arrange a plane

Drag a note to a clear position. An outline previews a valid destination. Escape cancels. The inspector has focusable nudge arrows, Pin and Unpin. Reflow unpinned in Settings repacks the current plane. Fit changes only the camera. The Rust solver sizes content, places weighted neighbors with a spacing constraint and clips directed paths to the rectangles.

For tracked vaults, a manual move, pin change or reflow saves centers and pins by focus and depth in the app-local views-v1 file. Untracked path keys stay in memory. Smoke runs use an isolated temporary preference directory that is removed on normal exit. No vault writes are involved. Closing the graph clears transient selection.

The [layout worker](../../src/native/src/spatial/layout_worker.rs) serializes moves, pin changes, reflow and preference I/O. Display changes supersede older layout requests. While switching planes the host hides stale geometry and disables the accessible inspector until the requested scene is ready. Same-plane edits retain the previous frame during computation. When saved pins overlap, the scene shows a temporary repair and a warning. Unpin a conflicting note to settle the arrangement. Reflow preserves the saved pin coordinates.

The exhibition smoke test adds an 800 ms worker delay while switching a relationship filter. It checks the window can acknowledge the pending layout, restores the original filter and rejects stale geometry. It also pins Components, closes and reopens the vault and checks the saved position and cleared selection. Run the flat fixture separately for drag, nudge, pin and reflow checks.

### Select multiple notes

Inspect a block with a click or the inspection list. **Select** toggles membership independently of the orange inspection highlight. Selected blocks have blue outlines. Ctrl-click toggles one block. Ctrl-drag from empty space adds intersecting blocks. Choose Keyboard, use Up or Down to inspect, Space to toggle and Tab to return. Connections stay available for inspection only.

On plane two, select Interviews and Surveys. Enter Assembly and expand the selection count to review both hidden paths. Back makes them visible again. Hidden means outside the current plane or group, including unavailable IDs. Panning does not affect the count. Remove individual entries or clear the set. Reindex retains selection IDs, with path-based keys for untracked notes. Closing the graph or vault ends the selection. No selection is sent to a model or written to the vault.

The exhibition smoke test checks both paths across focus, plane changes, a document tab and refresh. The flat trial captures both selected blocks with Alpha inspected in `target/release/g2-selection.png`.

Left-drag the background or middle-drag anywhere to pan. Middle-drag preserves selection and keyboard focus. Use the wheel over the viewport to zoom around the pointer, or use the zoom buttons and Fit. More detail appears at reading scale. Choose the first list option to clear selection. Settings → Diagnostics contains the device reset diagnostic. Editing tests use in-memory drafts. The native host rejects save, restore, identity and relationship changes. Do not use the probe for real editing.

To run the scripted trial, use the following commands. It opens its own window, can move that window between displays and exits automatically. Check for both exit code zero and the final smoke pass line.

```powershell
$env:KALEIDOS_FIXTURE = node vaults/seed.mjs
.\src\native\target\release\kaleidos.exe --workspace --smoke
```

The [workspace entry](../../src/ui/spatial/workspace.jsx) uses the desktop React components. [Shared vault commands](../../src/native/src/lib.rs) supply the index and document reads. The [script](../../src/ui/spatial/workspace-smoke.js) saves `g1-frame.png`, `organic-depth.png`, `organic-leaves.png` and `organic-reading.png` beside the executable and checks the native hit region, tabs, editor and modal behavior. Check text legibility, physical keyboard and IME, native dialog coverage and mixed-DPI moves manually as well.

To check an untracked flat vault, point `KALEIDOS_FIXTURE` at a directory containing only Alpha.md and Beta.md. Give Alpha a first paragraph of `Flat preview for [[Beta]].` and Beta a plain paragraph. Run the same command with `--flat` appended. It checks the direct reference, preview, document tab and close. Restore the exhibition path for subsequent runs.

## Adapters and recovery

From the repository root list the adapters for this machine. For a forced run, append `--adapter=N` to either smoke command with the current index. Indexes can change. An explicit device that cannot present fails the run. The ordinary launch chooses a compatible adapter automatically.

```powershell
$probe = ".\src\native\target\release\kaleidos.exe"
& $probe --list-adapters
& $probe --workspace --smoke
```

The workspace smoke command uses KALEIDOS_FIXTURE from the previous section. Look for the adapter name, device type, a single frame retry after reset and a successful exit. Both modes deliberately destroy the device, signal loss and request a frame. The probe tries once to rebuild and redraw. An outdated surface gets one reconfiguration attempt. In the workspace choose Settings → Diagnostics first. Use Recreate device to test manually. Replacement preparation runs on a worker. The window thread binds the surface and presents with current selection and bounds. The workspace smoke checks resize, cancellation on tab switch and vault close, and rapid return. Look for Bind, Discard and StartFresh in the log. See the [baseline](../development/04_validation/output/m4-spatial-recovery/validation.md) and [asynchronous timings](../development/04_validation/output/m4-async-recovery/validation.md).

## Manual checks

In workspace mode, choose **Settings → Keyboard**. Use Up and Down to inspect, Space to select, hold WASD to pan, F to fit and plus or minus to zoom. Tab back, hover over empty graph space and press D without clicking. Verify immediate focus and smooth motion, then try W+D and release both keys. Tab away while moving and check that motion stops. Repeat from outside the graph and in an editor to verify focus stays put. Tab should return focus to the webview. Choose **Settings → Diagnostics** and try an actual IME. Verify composition can start, update and commit without dropping focus. The status reports composition events without storing the input. Move the window between displays set to different scales and check the edges and center of visible blocks. The automated ratios of 100%, 125%, 150% and 200% are WebView simulations.

In standalone mode use these checks.


- Click each block and the center of the line. Check highlighting, the reported pick and keyboard focus. Press Tab, then type into the panel input. Check IME composition and keyboard navigation.
- Resize to minimum width, maximize, move between monitors with different scaling, and minimize and restore. Look for seams, blur, lost picks or a blank viewport. Check that the React panel remains usable. This sample fits the whole scene, so narrow sizes can shrink text below reading scale.
- Hide the graph. The webview should occupy the window. Show it and confirm selection survives. Open the native dialog and verify coverage and focus on return. Recreate the device and close the window normally.
- Compare CPU timing samples at a fixed size and DPI. The 24-frame loop blocks the probe UI deliberately. It includes acquisition, drawing and present submission. It cannot measure display latency. A reset explicitly destroys the probe device, then recreates resources. It does not simulate a driver crash.

## Boundaries

The [host](../../src/native/src/spatial/host.rs) owns one child HWND and keeps surface access on the UI thread. The [renderer](../../src/native/src/spatial/gpu.rs) owns the GPU resources and glyph cache. The [panel](../../src/ui/spatial/panel.jsx) issues commands and displays status. The workspace prepares a candidate device and fonts on a worker, verifies surface compatibility on the UI thread and falls back to surface-specific selection. The standalone mode initializes synchronously. Temporary polling, per-frame uploads, a flat text pass and Tauri's unstable child webview feature are experimental. See the [workspace results](../development/04_validation/output/m4-spatial-workspace/validation.md) and [initial G0 evidence](../development/04_validation/output/m4-spatial-host/validation.md) before reusing this approach.
