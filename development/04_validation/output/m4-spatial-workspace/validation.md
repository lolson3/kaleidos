# Workspace viewport trial - validation

## Inputs

[Requirements](../../../01_requirements/output/m4-spatial-workspace/requirements.md), [implementation](../../../03_implementation/output/m4-spatial-workspace/implementation.md) and [check](../../../03_implementation/output/m4-spatial-workspace/check.md).

## Result

**Retain the native Rust viewport as the leading candidate.** The [workspace trial](../../../../experiments/spatial-host/README.md#workspace-trial) can occupy the real tab without copying frames into React or splitting the application into separate windows. Keep the production renderer unchanged until the remaining checks below.

1. The [script](../../../../experiments/spatial-host/ui/workspace-smoke.js) ran twice successfully with the final binary. It verified the active requirement, opened Crystal Equipment and Crystal Shards through the desktop tabs, retained the selected edge and cleared it on vault close. The two sample blocks still have fixed text. The installed OSRS reader independently returned 77 tracked cards, 230 links and 95 authored relationships on both opens.
2. Checked native bounds and center hit region at 1007 by 581, 999 by 487 after 125% WebView zoom, and 681 by 313 after resize. Picking worked after moving the window to the other display. Both monitors used 150% scale. The web dialog received focus with the surface hidden. A native message box received focus with its owner disabled. Simulated OK clicks stalled earlier probes. One required terminating the test process. The final check ends only the owned test dialog and includes a watchdog. A real window-close request triggered the editor's discard guard. Keep editing retained the changed textarea and the test then discarded the draft.
3. On the RTX 4090 with DX12, driver 32.0.16.2124, the final debug runs spent 1511 and 1522 ms on worker preparation and 53 and 49 ms on UI setup. A prior run preparing only instance and fonts off-thread took 510 ms for UI setup. This comparison measures blocking work, not time until a visible frame. Both runs reported using the prepared compatible device. The separate 81-frame probe passed depth readback, explicit device recreation and shutdown. Both builds and Rust format and Clippy checks passed. All 38 frontend tests, 29 default desktop tests, one opt-in installed fixture test and the probe pick test passed. The seed validator passed.

### Next decision

Repeat with different actual monitor scales and a second adapter. Check visual occlusion, physical keyboard traversal and IME composition, and failed presentation recovery. WebView zoom tests coordinate conversion only. No coverage claim for spontaneous driver loss or large scenes. Tauri's unstable child API remains a maintenance risk. Record a host decision before G1 production integration.

### Workflow review

The stage contracts, pause handoff, previous G0 evidence, host sources and desktop command boundary provided the resume path. Roughly 10k tokens of selected reference and diagnostic excerpts during resumption. Replaced the paused status and updated the standalone-only guide. No independent timing comparison of development workflows.

## Check

[Review](check.md).
