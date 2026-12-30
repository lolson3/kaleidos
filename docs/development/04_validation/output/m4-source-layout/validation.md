# m4-source-layout · validation

## Inputs

[Requirements](../../../01_requirements/output/m4-source-layout/requirements.md), [implementation](../../../03_implementation/output/m4-source-layout/implementation.md) and [review](../../../03_implementation/output/m4-source-layout/check.md).

## Result

1. The source root has only ui and native. All 73 files matched their pre-move hashes before path edits. Generated schemas, Cargo output and both local vaults remain ignored.
2. The Tauri CLI recognized Kaleidos from the root. The release built with TypeScript, Vite and Cargo. All 44 frontend and 59 Rust tests passed, including both local vault checks. Formatting, strict Clippy and vault validation passed. The editable window opened and responded. The probe and workspace reported smoke passes on DX12. The node lab completed drag and presentation. Desktop editing was outside the startup check.
3. Verified relative documentation links, checked for old source paths and ran git diff --check. Use the [root setup](../../../../../README.md#run-the-windows-shell) and [Windows guide](../../../../guides/windows.md) for launches.

## ICM review

The stage contracts, prior trial, manifests, two test imports, guides and check logs took roughly 6k tokens across stages. The previous trial located the path changes. Review and link maintenance took a few minutes. No conventional benchmark was measured. Resume G2 from the [workflow](../../../CONTEXT.md).

## Check

[Stage review](check.md)
