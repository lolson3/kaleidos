# Decision log

This shelf records durable development choices and their rationale. [PROJECT.md](../../PROJECT.md) remains the source for product intent and initial technology status.

## Records, newest first

- [0013. Placement and view emphasis](0013-spatial-readability.md) (proposed)

- [0012. Project one spatial node from every viewpoint](0012-spatial-node.md) (proposed)
- [0011. Organic layout and minimal controls](0011-organic-spatial-layout.md) (proposed)
- [0010. Windows spatial host](0010-windows-spatial-host.md) (proposed)
- [0009. One spatial graph with a Rust GPU renderer](0009-spatial-graph.md)
- [0008. Derive visual layers from the shared project graph](0008-graph-projections.md) (superseded by 0009)

- [0007. Keep node IDs in a vault-local mapping file](0007-vault-local-identity.md)

- [0006. One shared project per vault](0006-shared-project-model.md)

- [0005. Selectable model providers, starting with OpenAI](0005-first-model-provider.md)
- [0004. Automatic note history in the vault](0004-note-history.md)
- [0003. Desktop stack](0003-desktop-stack.md)
- [0002. Target Windows first](0002-windows-first.md)
- [0001. Use a four-stage ICM development workflow](0001-icm-development-workflow.md)

## Add or update a record

Copy the [decision template](../../_templates/decision.md) to the next available numbered kebab-case filename. Start at `proposed`, and record the approval and date when moving to `accepted`. Link a replacement from any record it supersedes. If a decision changes product intent or technology status, update the affected section of [PROJECT.md](../../PROJECT.md) and link the rationale. Keep proposals visible as proposals.
