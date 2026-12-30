# m4-docs-local-notes · validation

## Inputs

[Requirements](../../../01_requirements/output/m4-docs-local-notes/requirements.md), [implementation](../../../03_implementation/output/m4-docs-local-notes/implementation.md) and [check](../../../03_implementation/output/m4-docs-local-notes/check.md).

## Result

1. Verified 450 copies before retiring old paths. The workspace map, specifications, guides, templates, decisions and all four stages are under docs. Root AGENTS and README route into them. The relative link check found no missing destinations.
2. Verified all 96 original note hashes. Both vault directories and the local path manifest are ignored. The 13 commits on main and 21 on the feature branch retain their authors and dates. Rewrote 15 distinct commits. Neither branch reaches any original note blob. Checked 506 source and documentation blobs for direct note filenames and paths. GitHub confirmed both replacement tips after one atomic update. The scope retains graph metadata, scenarios, descriptive names and review captures. Other clones and cached commits are outside the branch check.
3. A separate build without local notes passed TypeScript, Vite, the Windows release build, 44 UI and 57 Rust tests. The two local Rust checks, seed validation, formatting, Clippy and the Windows workspace smoke also passed.

## ICM review

Loaded routing files, stage contracts, fixture consumers, Git inventories, manifests and focused source excerpts across stages. Review took several minutes and roughly 15k tokens across stages. Stale input paths and references to tracked sample data were corrected. The [workflow](../../../CONTEXT.md) resumes G2. No conventional benchmark was collected.

After the rename all 105 file hashes matched. Git excluded 96 Markdown files and the local path mapping. Only eight shared files are eligible for tracking. Rebuilt the release and ran 44 UI tests, 59 Rust tests including both local checks, Clippy, formatting and vault validation. Verified the proposed source grouping separately in a temporary copy. Vite, TypeScript, Cargo check and Tauri configuration discovery worked with src/ui and src/native. The trial left the source layout unchanged.

## Check

[Stage review](check.md)
