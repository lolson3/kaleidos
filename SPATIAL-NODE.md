# Spatial node rendering contract

[Decision 0012](knowledge/decisions/0012-spatial-node.md) proposes this primitive for [one spatial scene](SPATIAL-GRAPH.md). The [G2 workspace](experiments/spatial-host/README.md#glass-workspace-build) and [isolated Windows lab](experiments/spatial-host/README.md#node-lab) share this primitive. Numeric defaults below are tuning values.

## Geometry and interface

- A placement supplies a world center, local width, height and depth, and orientation. Keep the existing XY footprint for collision checks. Separate parallel planes by more than the maximum intervening thickness. The fixture uses 1 × 1 × 0.92 and yaw about +Z. Geometry stays fixed as the view changes.
- Each outward face has an origin at its center and full-span right and down vectors. Map UV to center + (u − ½) right + (v − ½) down. Down crossed with right gives the outward normal after normalization. The upper face reads along +X with −Y down. Walls read with −Z down. Share this transform across shell triangles and ports. Give the centered text its own camera-facing basis. Pick the nearest visible cuboid by intersecting the view ray in its local frame.
- A port names a placed occurrence, face and normalized UV. Start and finish along outward normals. Use opposing walls for peers, top and bottom margins for cross-plane paths. Keep arrowheads clear of the text area. When an end segment projects to a point, derive the arrow from the incoming projected segment. Mark only connected ports on active nodes. Retain semantic direction and edge IDs independently of geometry.
- The lab uses array indices local to one immutable sample set. Workspace adoption must resolve occurrence and content revision from the existing scene. Selection, conversation scope, pins, filters and proposals continue to reference their original keys. A render state never edits a note.

## Reading hierarchy and material

| Element | Trial behavior |
| --- | --- |
| Shell | Square corners, 1.2 px nominal stroke, uniform muted teal glass at 7.2% opacity per face, quieter rear edges. No shadows, reflection, glow or gradient. |
| Reading surface | Place glyphs at the world center of the volume. Leave the spaces between them transparent. Use camera right and negative camera up for its axes. Divide each local dimension by the sum of the absolute projections of these axes onto that dimension. Take the smallest limit and inset 3.3% per side. |
| Reading density | On a 768-unit square, use a 56-unit margin, small type key, 66-unit semibold title up to two lines, 36-unit excerpt and a separated pair of labeled fields. Left-align and clip each bounded region with end ellipsis. Preserve unknown values. |
| Screen area | Use the square root of the projected sheet area in physical pixels. The local inscribed square accounts for orientation. Keep volume dimensions fixed. |
| Distant | Always draw the title, even when the reading square becomes too small to read. Preserve ordinary wrapping and clipping. Never replace it with initials or a blank shell. |
| Intermediate | At 194 px show type, title and declared status. Leave the status area empty when unavailable. |
| Close | At 330 px show the full preview. Keep inspection, pinning and opening in the contextual controls. |
| Stability | In the workspace release each band at 92% of its entry size. Retain density by occurrence ID independently of atlas eviction. |
| Identity | Keep the same text upright at every angle. Keep each edge continuous at the same opacity as it passes behind text. Omit duplicate wall labels. |
| Feedback | Default muted ink, brighter teal hover, thicker saturated teal selection, blue multi-selection. Reserve the upper right for a plus, slash or minus for proposed addition, edit or removal. The lab illustrates these states only. Keep accessible names and eventual diff inspection in the host. |

## Rendering and review gates

Shape text with cosmic-text into reusable face pages. Filter four mip levels in the shader. Project vertex positions once using the camera basis. Use the depth and stencil buffer to identify the nearest volume at each sample. Draw its silhouette with the workspace clear color, then allow only its glass and ink through the stencil. Preserve depth across batches and reset local stencil IDs. Preserve the rear edges of the same cube. Clip rear ink at the front silhouette, including individual glyphs. Every exposed part stays in its original position regardless of the fraction covered. Filter premultiplied coverage through four mip levels. Reversing submission must preserve the overlap fixture.

Review [captures](development/04_validation/output/m4-floating-ink/validation.md) for type hierarchy, empty volume, edge weight, identity contrast and link clearance. In the lab, right-drag or use arrow keys to orbit around the sample center. Orthographic presets remain available. Keep the graph model, plane visibility, ports and selection independent of the camera. Perspective projection remains outside this trial.

## G2 workspace

The [workspace adapter](experiments/spatial-host/ui/workspace.jsx) sends verified titles, excerpts, types and up to two schema-ranked scalar properties including a nested count where applicable. The [metadata adapter](src/graph/spatial.ts) accepts ordered display.properties field paths and a display.status field path, defaults to the status key and falls back to available scalar fields. No per-domain renderer is needed. The worker keeps occurrence IDs and solves square footprints. The [camera](experiments/spatial-host/src/scene.rs) projects the existing world routes, transforms picks into local volume hits and maps drag deltas back to the XY plane. Right-drag orbits about an inspected note or the current view center. Keep projected relationship labels clear of nodes. Fit returns overhead for individual layers. All layers fits projected volume bounds at an angle. Keyboard mode offers 1, 2 and 3 for overhead, angle and side.

## Combined view

[Layer validation](development/04_validation/output/m4-layer-stack/validation.md) covers the full OSRS stack. The visibility selector and Shift-wheel share a focus-relative depth. Use the same layout keys, XY coordinates and pin semantics with one or all layers visible. Project cross-layer connections between the facing horizontal surfaces. Hide occluded route segments and pick visible volumes before links. Resolve drag deltas on the original plane. Keep orbit centered on the selected volume including its elevation.

The [renderer](experiments/spatial-host/src/spatial_node/render.rs) reuses the geometry, shader and typography of the lab. It culls offscreen volumes, shares the host font system and batches up to 40 visible occurrences. Each device caches 160 small 192 px pages and 40 detailed 384 px pages by displayed content and density, roughly 60 MiB including mips. Every visible cube uses a text page. Submit each batch before overwriting its pages. Clear the cache on vault close and rebuild after device replacement. The host composites over its existing projected links with single-sample rendering. The lab uses four samples and 768 px pages. See [workspace evidence](development/04_validation/output/m4-glass-workspace/validation.md).

Before larger-scale use, profile page eviction above both capacities, variable aspect ratios, cold shaping, fallback fonts and DPI. Compare picking against occlusion and verify accessible interaction parity before replacing the shipped graph views.
