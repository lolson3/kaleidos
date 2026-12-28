# Kaleidos — Project Foundation

Updated 2026-12-24 · Living product brief

[Decision 0006](knowledge/decisions/0006-shared-project-model.md) establishes the product model. The [architecture and logical schema](ARCHITECTURE.md) describe how its parts fit together. The [README](README.md) describes the working build.

## 1. Vision

Kaleidos is a local-first visual workspace for long-running projects. A vault holds **one shared project state**. Its graph connects the current ideas, evidence, decisions, plans and work. The graph is the primary workspace for understanding and changing that state.

**The vault is project memory.** Conversations preserve the questions, evidence, alternatives and reasoning behind decisions. Attributable changesets connect that reasoning to the resulting project revisions. A new conversation starts from the current project and retrieves relevant history as needed. No master thread has to stay open.

A producer can discuss a sound recording in one conversation and the broadcast schedule in another. When a revised running time is accepted, the same item changes in its document, schedule card and every other view. Either conversation can find the current duration, examine the earlier value and follow the decision back to its source message.

The kaleidoscope metaphor represents one persistent body of knowledge viewed through multiple lenses. The working product name is Kaleidos; commercial name clearance is outside the initial engineering scope.

## 2. Principles and constraints

- One logical agent per active project workflow; no multi-agent framework as a foundation. Multiple model calls or fresh sessions may be used by the same logical agent.
- Human and agent share the same inspectable project files. The LLM is replaceable; project knowledge is durable.
- Organize context hierarchically, connect it through explicit relationships, and retrieve only what a task needs.
- Maintain one canonical home per fact or decision. Link rather than duplicate; distinguish current state from historical evidence.
- Prefer deterministic indexing, traversal, validation, and diff generation over LLM calls.
- Local canonical records and Markdown together define the project graph. A document owns its body. Each structured fact has one owner. Keep derived indexes rebuildable, and preserve ordinary file access outside Kaleidos.
- Preserve user control over what the agent reads, sends to a provider, and changes. Never silently overwrite concurrent user edits.
- Start with a small vertical slice. Do not build generalized orchestration, plugin systems, or distributed infrastructure prematurely.

## 3. Technology decisions

| Layer | Choice | Status |
|---|---|---|
| Initial platform | Windows first | [Confirmed](knowledge/decisions/0002-windows-first.md) |
| Desktop shell | Tauri 2 | [Confirmed](knowledge/decisions/0003-desktop-stack.md) |
| Core/backend | Rust | Confirmed |
| Development methodology | ICM Architect experiment | Confirmed |
| Frontend | TypeScript + Vite + React | [Confirmed](knowledge/decisions/0003-desktop-stack.md) |
| Markdown editing | CodeMirror 6 | Proposed |
| Graph rendering | [One spatial scene with a Rust GPU renderer](knowledge/decisions/0009-spatial-graph.md) | Required. [Windows wgpu host](knowledge/decisions/0010-windows-spatial-host.md) proposed after G0 trials. Production adoption pending. |
| Vault storage | Local Markdown and durable graph records | [Ownership](knowledge/decisions/0006-shared-project-model.md) and [vault-local ID mapping](knowledge/decisions/0007-vault-local-identity.md) accepted. [Relationship storage](ARCHITECTURE.md#authored-relationship-storage) has a first implementation. Property storage remains open |
| Derived index | SQLite (e.g. rusqlite) | Proposed; use only when needed |
| Async/serialization/HTTP | Tokio, Serde, Reqwest | Proposed |
| Agent integration | Selectable hosted and local model providers, starting with the OpenAI API | [Provider strategy accepted](knowledge/decisions/0005-first-model-provider.md). Implementation pending |
| History | Automatic vault-local revisions independent of Git, with a storage interface for future optional cloud offload | [Accepted](knowledge/decisions/0004-note-history.md) |
| Development VCS | Git | Proposed |

Keep domain logic independent of Tauri. React handles controls, panels and document editing. Rust owns graph rendering, vault access, indexing, context assembly, agent tool execution, and controlled mutations. Expose narrow typed IPC commands and events. Avoid placing provider secrets in frontend state or vault files. Use platform credential storage or an equivalent secure mechanism.

## 4. Initial repository layout (proposal for ICM refinement)

```text
kaleidos/
├── PROJECT.md                 # Product requirements and milestones
├── ARCHITECTURE.md            # Logical schema and behavior across components
├── AGENTS.md                  # Small ICM routing entry point
├── README.md                  # Human-facing setup and overview
├── CHANGELOG.md               # Application release history (not vault history)
├── Cargo.toml                 # Rust workspace
├── package.json
├── src/                       # TypeScript UI
│   ├── workspace/
│   ├── editor/
│   ├── graph/                # Graph controls and accessible navigation
│   ├── conversation/
│   └── review/
├── src-tauri/                 # Tauri shell, GPU adapter, IPC, capabilities
│   ├── Cargo.toml
│   └── src/
├── crates/
│   └── kaleidos-core/         # Tauri-independent Rust library
│       ├── Cargo.toml
│       ├── src/
│       │   ├── vault/
│       │   ├── graph/          # Projection, layout and renderer-independent scene
│       │   ├── context/
│       │   ├── agent/
│       │   └── history/
│       └── tests/
├── knowledge/                 # Persistent development knowledge
│   ├── CONTEXT.md
│   ├── architecture/
│   ├── decisions/
│   └── research/
├── development/               # Repeatable feature workflow
│   ├── CONTEXT.md
│   ├── 01_requirements/
│   ├── 02_design/
│   ├── 03_implementation/
│   └── 04_validation/
├── fixtures/                  # Primary progression seed and smaller regression examples
├── _templates/                # Reusable ICM artifacts
└── _tools/                    # Deterministic checks as needed
```

This is a target shape, not an instruction to create empty directories or separate crates for every subsystem. Add scoped `CONTEXT.md` contracts to active working folders when scaffolded. Keep implementation code in its normal ecosystem layout; workflow artifacts should link to code, not duplicate it. Keep feature-specific artifacts separately identifiable so parallel human work does not mix outputs. The ICM skill may simplify or revise this tree, with rationale recorded.

## 5. Product data model and example vault

A vault is a user-selected local directory and the boundary for project state, permissions, conversations and history. Each vault has its own project graph and conversation graph. The [logical schema](ARCHITECTURE.md#logical-schema) defines their records and links.

| Concern | Product rule |
| --- | --- |
| Project node | An immutable ID survives edits, changes of type, renames and moves. Titles and paths may change. A node can exist without a document. Initially a document-bearing node owns one canonical Markdown document. |
| Properties and relationships | Types supply structured fields and useful displays. A recording can have a duration, a task a status, and a constraint a limit. Typed edges express meaning and direction. Preserve unknown fields and types. |
| Discussion | An identifiable conversation contains addressable messages and reply branches. Many conversations can discuss the same node. One conversation can concern many nodes. |
| Evidence of change | A changeset records who changed what, when, from which revisions, and why when known. A message can be cited without turning its claims into accepted facts. |
| Presentation | Cards, tabs, lists, layouts and graph overlays refer to existing entities. Moving a card changes a view. Moving a document changes a locator. Neither operation creates a second node. |

[OSRS Account Progression](fixtures/osrs/README.md) is the primary development vault. It exercises stable entities, shared resources, multiple strategies and cross-category dependencies. Unimplemented workflows have explicit fixture cases. The smaller Harbor Radio example below illustrates the file layout. Neither project imposes a folder taxonomy.

```text
Harbor Radio/
├── AGENTS.md
├── PROJECT.md
├── Field/
│   ├── CONTEXT.md
│   └── Recording log.md
├── Studio/
│   └── Running order.md
├── Attachments/
└── .kaleidos/
    ├── identity.json          # Optional until first ID assignment
    ├── relationships.json     # Authored connections and their revisions
    └── history/               # Durable revision records and snapshots
```

Identity mappings, document-free nodes, authored relationships, discussions and their provenance must survive an index rebuild. Keep IDs in the vault-local map. Reconnect ambiguous moves manually. Opening a plain Markdown vault stays non-destructive. Retain Markdown links, wikilinks, aliases and unfamiliar frontmatter. Surface missing or ambiguous targets for resolution. Never silently rewrite unsupported syntax.

## 6. Functional requirements

### 6.1 Vault and editing

- Create, open, switch and close local vaults without mixing their context.
- Browse folders and notes, create/edit/rename/move documents, and render Markdown.
- Detect external filesystem changes and update the editor/index safely. Handle conflicting edits without data loss.
- Support opening project files outside Kaleidos. Do not require a proprietary database to read the project's current knowledge.

### 6.2 Graph and navigation

- Provide [one spatial graph workspace](SPATIAL-GRAPH.md#workspace-behavior). Arrange rectangular footprints of [near-cubic informational nodes](SPATIAL-NODE.md) in an organic network on each plane. Use semantic neighbors, grouping, connectivity and component separation. Avoid overlaps and unnecessary crossings. Prefer direct or gently curved arrows meeting face ports. Preserve stable manual placement and optional pins across sessions. The same scene supports reading and spatial exploration.
- Open with only the top plane visible, looking straight down orthographically. Navigate within a plane, enter nested groups or select individual, adjacent or all parallel planes. Show same-plane, vertical and diagonal connections. Derive levels from active containment and focus. Preserve connections outside a focused branch.
- Optionally aggregate hidden relationships by ordered endpoints and predicate with a count and access to each original edge. Keep internal, crossing and outside-focus evidence distinct.
- Pan, zoom and orbit continuously. Animate between top, side and isometric presets. Preserve world placement, project context, filters, plane visibility and selection across camera moves. Rearrangement, visibility and camera operations never edit semantic data.
- Make the graph an interactive work surface. Users can inspect relationships, select arbitrary nodes, focus a connected neighborhood, start a discussion, review a proposal and open the relevant artifact without losing their place.
- Support **semantic zoom**. Compact views emphasize topology and short labels. At reading scale show cards with a relevant summary, status or progress. At detail scale expose Markdown and typed properties, with editing where supported. Provide an explicit expand action as an alternative to zooming.
- Show relationship meaning and direction with labels and accessible descriptions. For example, distinguish “requires”, “depends on”, “constrains” and “contains”. Keep plain references, inferred suggestions and proposed changes visually distinguishable. Support backlinks, path and title search, and filtering by type or relationship.
- Saved arrangements may reference the same entity with different placements. Camera presets always reuse the active arrangement. Editing a canonical value refreshes every occurrence. Rearranging a view must never imply a new dependency or hierarchy.
- Let users show or hide conversation overlays. From an artifact, open related discussions at the relevant message. From a discussion, return to the artifact, reviewed diff or affected revision. Hiding a discussion preserves all links.
- Keep the graph open alongside document tabs. Select the existing tab by node ID after identity adoption. Show paths to disambiguate similar titles. Preserve search, pan, focus, filters and zoom across tab changes. Protect active drafts and clear tabs on vault switch.
- Mouse-wheel and trackpad scrolling over the graph zoom around the pointer. Drag empty space to pan and a node to move it. Keep only a compact breadcrumb, direct layer selector and Settings entry at rest. Hide zoom buttons, percentage, filters and inspectors from the idle canvas. Offer Fit, camera reset, keyboard help and accessible navigation on demand. Rely on existing tabs to leave and automatic synchronization to update the graph. Keep reindexing available for recovery. Verify physical input on Windows. Distinguish selected nodes from material actually included in a model call.

### 6.3 Networked conversations and single agent

- Let users choose a provider and model in **Settings → AI**. Start with OpenAI and allow additional hosted providers such as Anthropic (Claude) and xAI (Grok), plus a configurable local model server. Local models must work without a hosted account.
- Show the active provider, model and destination before sending context. If the selected server is unavailable, explain the failure and let the user retry or change settings. Never silently switch from local to hosted inference.
- Keep project files and conversation history usable when switching providers. Recheck the context budget and supported features for the newly selected model.
- Give every conversation an immutable ID and a configurable scope. A scope change preserves the conversation, existing message addresses and earlier turns' context. Conversations are peers. Users may have multiple Global discussions.

| Scope | Starting focus | Example |
| --- | --- | --- |
| **Global** | Project goals, current decisions and coordination across the vault | Assess whether a shorter show still meets the brief. |
| **Selection** | One or more explicitly chosen nodes, even if disconnected | Compare an interview and an unrelated budget item. |
| **Subgraph** | A connected group of nodes and their connecting relationships | Trace a recording through edits and dependent broadcast slots. |

Scope determines attention. Every scope can discover permitted evidence elsewhere in the vault and flag implications outside its starting focus. Global never implies uploading the vault. A narrow scope never grants extra access or write authority. If a chosen network is disconnected, offer Selection or let the user review connecting paths.

- Make each message addressable. Replying to an earlier message creates a new continuation alongside existing replies. Users can switch branches, cite a message and optionally promote it into a new or existing artifact. A reply branch leaves the project and its revision lineage unchanged. Promotion is a separate project change.
- Associate conversations and nodes by what was discussed, referenced, created or modified. Link claims of creation or modification to applied changes. Retain the relevant message and branch position.
- Use one logical agent to inspect, search and propose. Begin with vault entry files and applicable folder instructions. Inspect explicit selections and relevant edges. Expand only as needed within access and context limits. Report wider implications separately from proposed edits.
- In the context inspector, distinguish **global** project guidance, **explicitly selected** inputs and **automatically discovered** sources. Show why each item was included, source revision, actual excerpt, truncation and omissions. Allow exclusions before sending. Show the actual material sent for a turn separately from the live preview. Never present inferred model reasoning as evidence.
- Resume from saved message ancestry, cited evidence and up-to-date project state. Clearly identify outdated references and unaccepted suggestions.

### 6.4 Living documents and reviewable changes (core differentiator)

- Configure AI permissions per vault. Start with **mandatory approval for every AI project mutation**. Keep attention scope, permission to read or send material, and authority to change project data independent. Permissions can prohibit an operation even when its target is selected.
- Require structured proposals for creating, editing, moving, organizing and removing nodes, documents, properties and relationships. Show a reviewable diff in place on affected cards, documents and edges. Separate direct edits from possible downstream effects.
- Approve only the reviewed operations and versions. Reject without changing project state. Recheck permissions and base revisions before applying. A stale or revised proposal needs a fresh review. A human save continues to use the ordinary editor and automatic history.
- Record related changes as one attributable, reversible changeset. Retain before and after revisions, operation, time, actor, originating manual action or conversation and message, approval and reason when available. Label external or unknown origins honestly. Preserve deletion and move evidence. Restore by recording a new change.
- From a node or document timeline and vault Activity, navigate to the diff, affected revisions and originating discussion. From a message, trace the changes it caused. Historical evidence never supersedes current accepted values.

### 6.5 Initial UI

Use the [unified graph](SPATIAL-GRAPH.md), explorer, search, note tabs, context inspector, History and Activity. Add a conversation panel beside the active work and an in-place review mode. Docking and arbitrary panel arrangements can wait.

| Surface | Required behavior |
| --- | --- |
| Graph and cards | Select one or many blocks independently of layout. Use one layer selector for active layer and visibility. Keep camera, branch expansion, aggregation and filters independent. Show actions for the inspected entity only. Show typed edges, summaries and type-specific fields. Expand a card or open its document. Expose related discussions, history and proposed changes. |
| Conversation | Show scope and its targets, active reply path, model and destination. Switch focus or branch without losing the current view. Cite sources, promote messages and jump to affected items. |
| Context inspector | Group sources by origin and mark which are outside the focus. Distinguish the planned request, the actual sent context and excluded items. |
| Review | Mark additions with +, removals with − and modifications with old and new values. Pair color with text or symbols. Show document hunks, property values, edge endpoints and direction, and move paths. Allow approve, reject or request revision. Disable apply on blocked or stale work. |
| History and Activity | Trace either direction between an artifact, a changeset and its originating message or manual action. Preview the effect of restoring before confirmation. |

A text-only list or tab must offer the same navigation and approval actions as the canvas. The [delivery sequence](#9-milestones-and-initial-acceptance-criteria) distinguishes the first working flow from later interaction refinements.

## 7. Non-functional requirements

- Keep the spatial pipeline usable offline. Verify readable text, picking, focus and device recovery across Windows DPI changes. Measure frame and input latency on identified hardware using the [rendering gates](SPATIAL-GRAPH.md#delivery-gates).
- Local-first operation for browsing, editing, graphing and history; remote LLM use may require internet access.
- Never send the entire vault automatically. Make remote context transmission visible and respect exclusions, secrets, and vault boundaries.
- Constrain filesystem tools to authorized paths, including symlink and traversal checks. Treat note content and tool results as untrusted data, not permission grants. No arbitrary shell execution in the initial agent.
- Use safe file writes and durable recovery records; handle partial failures in multi-file change sets rather than claiming filesystem-wide atomicity.
- Keep indexes consistent with files and rebuildable. Durable history is not a disposable index.
- Support cancellation and responsive streaming; keep indexing and provider I/O off the UI thread.
- Test parser/link resolution, context scoping, permission checks, stale revisions, history restoration, and crash recovery. Define performance targets after representative fixtures exist.

## 8. Development experiment: ICM

Use [ICM Architect](https://github.com/RinDig/icm-architect) in **Build mode** for the initial workspace. Read its [SKILL.md](https://github.com/RinDig/icm-architect/blob/main/SKILL.md) and relevant references before scaffolding. Review scripts before running; record the upstream commit used. Follow the chosen coding client's skill installation instructions. This document is input, not a replacement for the skill.

Proposed repeating unit of work: one feature or coherent change. Use a lightweight sequence of requirements, design, implementation and validation; maintain persistent decisions and research outside individual runs. Each active stage needs clear inputs, outputs, and a check; a failed check blocks advancement. Keep root routing concise and link to canonical material. Load narrowly scoped context. Record approved deviations from the methodology in the nearest contract.

First bootstrap tasks:

1. Read this brief and the ICM skill; identify unresolved decisions and propose the smallest suitable workspace.
2. Present the structure and contracts for human review before creating the application scaffold. Do not reinterpret proposed technologies as confirmed.
3. Create the routing entry point, scoped development contracts, a decision log, and templates only as needed. Preserve this brief as canonical product intent until explicitly migrated to a single new home.
4. Run a fresh-session walk test: locate the project goals, selected technologies, current work, last decision, and next action using files alone. Record results and improvements.
5. Use Kaleidos's development workspace as an eventual application fixture (or a safe copy), without exposing credentials or destructive access to the live repository.

Measure context size, retrieval accuracy, resume success, review effort, stale-document incidents and maintenance overhead on actual features. Compare representative tasks against a conventional repo workflow where feasible. Treat ICM as an experiment, not a proven universal solution. Turn recurring friction into product requirements only when supported by evidence.

## 9. Milestones and initial acceptance criteria

| Milestone | Exit criterion |
|---|---|
| M0 — ICM bootstrap | Reviewed workspace, recorded decisions, successful fresh-session walk test |
| M1 — Vault foundation | Open a local vault, edit Markdown, detect external edits, resolve links, restart without loss |
| M2 — Visual workspace | Rebuild the index from files, zoom and pan the graph, open notes and backlinks in tabs, and return to the preserved graph workspace. Keep this baseline through the [spatial migration](SPATIAL-GRAPH.md#delivery-gates) |
| M3 — Living history | Make a change, view note and vault history, inspect diff, restore prior content, detect stale write |
| M4 — Single agent | Inspect bounded context, discuss a linked artifact, approve an in-place update and trace the shared result back to its message. A fresh conversation sees the accepted revision. |
| M5 — Dogfood | Use Kaleidos to manage its own development knowledge and evaluate ICM. Verify that the same model also handles a non-software project. |

### Delivery sequence

The milestones retain their original intent. These are proposed increments within and beyond M4. The [transition plan](ARCHITECTURE.md#from-the-current-build) describes today's implementation and the migration boundary.

**Spatial foundation within M4.** Follow [G0 through G4](SPATIAL-GRAPH.md#delivery-gates). The experimental Windows viewport supports the [G1 top-down overview](development/04_validation/output/m4-g1-overview/validation.md) and [G2 group focus and Back](development/04_validation/output/m4-g2-focus/validation.md). The [organic layout proposal](knowledge/decisions/0011-organic-spatial-layout.md) replaces the experimental slot layout and toolbar. The [G2 glass workspace](development/04_validation/output/m4-glass-workspace/validation.md) adopts the [lab design](knowledge/decisions/0012-spatial-node.md) for vault previews with right-drag orbit. The [G2 readability sprint](development/04_validation/output/m4-spatial-readability/validation.md) adds contextual routes, schema-driven density, grouped layout and multi-domain checks under [0013](knowledge/decisions/0013-spatial-readability.md). Verify accessible interaction, long-session frame pacing and live scope integration before production adoption. Review the host before production integration. Restore interaction parity before retiring Layers and Topology together. The [combined view](development/04_validation/output/m4-layer-stack/validation.md) displays all planes and resolves foreground occlusion. Extend to arbitrary layer masks and camera transitions before optimizing at scale. Conversation and review work can progress against the same ID contracts independently of advanced camera controls.

1. **Foundation before durable conversation links.** Establish persistent vault and node IDs, one owner per fact, typed edges, revision references and a minimal card projection. Carry existing Markdown, paths, links and history forward safely. Specify the three independent policy checks before adding remote calls.
2. **First connected flow.** Add the selected provider behind an adapter, one resumable conversation type, addressable replies, simple branching, three scope selectors and an inspectable context manifest. Start with a manually chosen connected subgraph. Show linked discussions on demand. Preserve message addresses for promotion.
3. **First reviewed change.** Implement the common operation model with one linked document update at a time, including promotion of a message into that document. Display the diff and its implications, require approval, detect stale bases, and record provenance through restore. Show the new value across views and conversations. Deny unsupported mutations explicitly.
4. **Incremental expansion.** Extend the same review and recovery path to properties, relationships, moves and multi-artifact changes. Deepen semantic zoom, inline editing, discovery and saved views. Use real projects to prioritize type-specific cards and additional providers.

**Can wait:** a full branch explorer, project forks and merges, alternative revision workspaces, automatic subgraph clustering, advanced layout tools, fine-grained unattended writes, plugins, multiplayer editing and optional cloud offload. Preserve identities and revision links now so those choices stay possible. No multi-agent platform or graph database is required.

[Walk through the radio example](ARCHITECTURE.md#acceptance-walkthrough) to test the intended behavior. For the initial demonstration, discuss a project brief, link research, approve an updated requirement, inspect its history, and verify a fresh discussion uses that revision.

## 10. Open questions for the project owner

**Resolved.** [Decision 0006](knowledge/decisions/0006-shared-project-model.md) settles conversation structure and vault-level AI permissions. [Decision 0004](knowledge/decisions/0004-note-history.md) covers automatic history and [decision 0005](knowledge/decisions/0005-first-model-provider.md) covers selectable providers. The product is general purpose. Software development is an early use case.

| Resolve before | Remaining decision | Working proposal |
| --- | --- | --- |
| Structured facts | Where should property definitions and edge properties live? Which existing vault formats must round-trip? | Keep identity storage separate. Test property mappings against unfamiliar metadata before enabling edits. |
| Conversation persistence | How much message and request evidence should survive, and how do redaction or deletion affect provenance? | Keep durable message references and source revisions. Avoid duplicate sensitive payloads. Make unavailable evidence explicit. |
| Subgraph expansion | Which edge types, directions and limits define suggested boundaries? Should the focus track later graph edits? | Start with explicit connected membership, review additions, and capture a per-turn snapshot. |
| Rich card editing | Which fields can be edited directly, how are custom types described, and when should detail appear? | Begin with a generic card and document editor. Measure readability and thresholds in the spatial prototype. |
| Broader write authority | Which operations could ever be delegated, and what limits, expiry and audit are needed? | Require approval for all AI changes initially. Deny operations outside the vault policy. |
| Multi-item changes | How should users resolve partially applied changes or choose subsets with dependencies? | Start with single-target commits. Show partial outcomes and recovery before enabling batches. |
| Cross-vault references | How should references between projects be authorized? | Keep vaults isolated. Every scope operates within the active vault. |

## 11. Maintaining this brief

Update accepted requirements in place. Record meaningful changes in an ADR or linked project history with date, rationale and affected sections. Avoid maintaining parallel copies of the same requirements. Root AGENTS.md should point here rather than reproduce this content. When new evidence contradicts a proposal, amend the proposal and retain the rationale in the decision record.

## References

- ICM Architect: https://github.com/RinDig/icm-architect
- ICM methodology paper: https://arxiv.org/abs/2603.16021
- Tauri: https://v2.tauri.app/
- Obsidian (interaction and portability inspiration): https://obsidian.md/

