# m4-shaped-footprints · validation

## Inputs

[Requirements](../../../01_requirements/output/m4-shaped-footprints/requirements.md), [implementation](../../../03_implementation/output/m4-shaped-footprints/implementation.md) and [check](../../../03_implementation/output/m4-shaped-footprints/check.md).

## Result

1. The shaped fields test distinguished eight narrow and eight wide letters, measured preview and property growth, ignored a third property and bounded empty and long mixed-script content. This checks geometry only. Glyph coverage depends on installed fonts.
2. The revision test kept both centers and a pin after shrinking a title. A move one unit outside the required gap succeeded and a move one unit inside failed. Existing competing-pin and stack tests passed.
3. Cancellation stopped before measuring the second note. Source review located the cache and measurement on the layout worker with no camera, selection or vault writes. Formatting, Clippy and 29 release tests passed on rerun. The spatial release build passed. With KALEIDOS_FIXTURE pointing to the local test vault, `src\native\workspace.cmd --smoke` exited 0 with `Smoke: pass` on RTX 4090 DX12. The [script](../../../../../src/ui/spatial/workspace-smoke.js) checked selection, navigation and pin restoration on reopen.

Next measure cold and warm layout and cancellation latency on dense scenes, including cache overflow. Full process restart, visual typography review and host adoption remain open.

## ICM review

The workflow, release handoff, stage contracts, brief and G2 excerpts, decisions 0011 and 0013, README and focused Rust excerpts took roughly 15k tokens across stages. The release supplied a clear restart point. The older worker paragraph still recommended character counts be replaced and was updated. Review and handoff maintenance took a few minutes. No conventional timing baseline was collected.

## Check

[Stage review](check.md)
