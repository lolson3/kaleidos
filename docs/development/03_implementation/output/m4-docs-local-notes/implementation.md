# m4-docs-local-notes · implementation

## Inputs

[Design](../../../02_design/output/m4-docs-local-notes/design.md) and [check](../../../02_design/output/m4-docs-local-notes/check.md).

## Result

The [map](../../../../CONTEXT.md) routes to the development workflow, decisions, architecture, guides and templates. Root [agent instructions](../../../../../AGENTS.md) and [setup](../../../../../README.md) remain entry points. [Ignore rules](../../../../../.gitignore) cover both test vaults. The original local installer read a private filename mapping. The [node lab](../../../../../src/native/src/spatial/node_lab.rs) uses standalone examples and [projection tests](../../../../../src/ui/graph/projection.test.tsx) use synthetic paths.

Verify with npm.cmd test, npm.cmd run build:desktop and cargo test --manifest-path src/native/Cargo.toml --release --features custom-protocol --locked in a copy without local notes. Use npm.cmd run vault:check and rerun the Rust tests with --lib -- --ignored when both local fixtures are available. Check git ls-files, git rev-list --objects --all and git ls-remote --heads origin. Do not repeat the history rewrite.

The [vaults directory](../../../../../vaults) replaces the earlier sample directory. Updated [commands](../../../../../package.json), the [graph test](../../../../../src/ui/graph/projection.test.tsx), the [native check](../../../../../src/native/src/vault/index.rs) and guides. The [testing guide](../../../testing.md) now covers disposable data.

## Check

[Stage review](check.md)
