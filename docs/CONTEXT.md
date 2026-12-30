# Kaleidos workspace map

| Area | Purpose |
| --- | --- |
| [Project brief](PROJECT.md) | Canonical product intent, technology status, and milestone exit criteria |
| [Architecture](architecture/ARCHITECTURE.md) | Target schema, data ownership, runtime boundaries and migration |
| [Spatial graph](architecture/SPATIAL-GRAPH.md) | Graph interface, Rust rendering evaluation, delivery gates and acceptance walkthrough |
| [Spatial node](architecture/SPATIAL-NODE.md) | Rendering and interaction design |
| [Desktop guide](guides/desktop.md) | Editable workspace, vaults and history |
| [Windows guide](guides/windows.md) | GPU graph, node lab and diagnostics |
| [Frontend](../src/ui) | Shared React components and [spatial controls](../src/ui/spatial) |
| [Native application](../src/native) | [Desktop entry](../src/native/src/main.rs), [vault](../src/native/src/vault.rs) and [GPU workspace](../src/native/src/spatial) |
| [Testing](development/testing.md) | Reproducible examples and [generators](../vaults) |
| [Development workflow](development/CONTEXT.md) | One run per feature or coherent change, with requirements, design, implementation, and validation |
| [Decision log](decisions/CONTEXT.md) | Durable rationale and approval state across development runs |
| [Change record template](_templates/change-stage.md) | Blank starter for a stage output |
| [Decision record template](_templates/decision.md) | Blank starter for a durable decision |

Start at [AGENTS.md](../AGENTS.md), then follow the route for the task. Read the current stage's contract, its named handoff, and only the applicable sections of the brief and linked decisions.
