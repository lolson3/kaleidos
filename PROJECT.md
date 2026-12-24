# Kaleidos — Project Foundation

**Status:** Initial product brief, v0.1 · 2026-12-07  
**Purpose:** Input to the ICM Architect build process. Place this file at the repository root before scaffolding. This is a living product brief, not a finalized implementation specification or an agent-routing file.

## 1. Vision

Kaleidos is a local-first, visual workspace for persistent AI-assisted projects. It combines Obsidian-style vaults and linked notes with a single LLM capable of navigating, discussing, and maintaining an organized project.

Each vault represents a **networked conversation/project**: an evolving collection of ideas, requirements, research, decisions, tasks, and conversations that share a common context. A conversation is an entry point into the project, not the sole location of its knowledge. Users should be able to leave a conversation, open another part of the project, and continue without manually reconstructing its history.

The defining experience is that **the project changes in place as the conversation progresses**. When a decision is accepted, its canonical document is updated; related nodes remain connected; the prior state and reason for the change remain easy to inspect. Users should not have to sift through a long chat transcript to discover what the project currently means.

The kaleidoscope metaphor represents one persistent body of knowledge viewed through multiple lenses. The working product name is Kaleidos; commercial name clearance is outside the initial engineering scope.

## 2. Principles and constraints

- One logical agent per active project workflow; no multi-agent framework as a foundation. Multiple model calls or fresh sessions may be used by the same logical agent.
- Human and agent share the same inspectable project files. The LLM is replaceable; project knowledge is durable.
- Organize context hierarchically, connect it through explicit relationships, and retrieve only what a task needs.
- Maintain one canonical home per fact or decision. Link rather than duplicate; distinguish current state from historical evidence.
- Prefer deterministic indexing, traversal, validation, and diff generation over LLM calls.
- Local files are authoritative; derived indexes must be rebuildable. Users must retain access to project documents outside the app.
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
| Graph rendering | Cytoscape.js or Sigma.js | Evaluate with representative graph sizes; no selection yet |
| Vault storage | Markdown + YAML frontmatter, local filesystem | Proposed |
| Derived index | SQLite (e.g. rusqlite) | Proposed; use only when needed |
| Async/serialization/HTTP | Tokio, Serde, Reqwest | Proposed |
| Agent integration | Provider-neutral Rust interface, streaming and tool calls | Proposed; initial provider undecided |
| History | Application-level revision records and diffs; optional Git integration | Proposed |
| Development VCS | Git | Proposed |

Keep domain logic independent of Tauri. The webview handles presentation; Rust owns vault access, indexing, context assembly, agent tool execution, and controlled mutations. Expose narrow typed IPC commands and events. Avoid placing provider secrets in frontend state or vault files. Use platform credential storage or an equivalent secure mechanism.

## 4. Initial repository layout (proposal for ICM refinement)

```text
kaleidos/
├── PROJECT.md                 # This living foundation brief
├── AGENTS.md                  # Small ICM routing entry point
├── README.md                  # Human-facing setup and overview
├── CHANGELOG.md               # Application release history (not vault history)
├── Cargo.toml                 # Rust workspace
├── package.json
├── src/                       # TypeScript UI
│   ├── workspace/
│   ├── editor/
│   ├── graph/
│   ├── conversation/
│   └── review/
├── src-tauri/                 # Tauri shell, IPC, capabilities
│   ├── Cargo.toml
│   └── src/
├── crates/
│   └── kaleidos-core/         # Tauri-independent Rust library
│       ├── Cargo.toml
│       ├── src/
│       │   ├── vault/
│       │   ├── graph/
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
├── fixtures/                  # Small disposable example vaults
├── _templates/                # Reusable ICM artifacts
└── _tools/                    # Deterministic checks as needed
```

This is a target shape, not an instruction to create empty directories or separate crates for every subsystem. Add scoped `CONTEXT.md` contracts to active working folders when scaffolded. Keep implementation code in its normal ecosystem layout; workflow artifacts should link to code, not duplicate it. Keep feature-specific artifacts separately identifiable so parallel human work does not mix outputs. The ICM skill may simplify or revise this tree, with rationale recorded.

## 5. Product data model and example vault

A vault is a user-selected local directory and a project boundary. A project may have multiple conversations and views sharing its canonical knowledge. Separate vaults are isolated by default; cross-vault references are an open design question.

```text
ExampleVault/
├── AGENTS.md                  # Entry point for agent navigation
├── Project.md                 # Current concept, goals and scope
├── Knowledge/
│   └── Research.md
├── Decisions/
│   └── Example decision.md
├── Tasks/
│   └── Example task.md
├── Conversations/
│   └── Initial discussion.md
├── Attachments/
└── .kaleidos/                 # Proposed app-managed metadata
    ├── settings.json
    ├── history/               # Revision records; durable, not disposable
    └── index.sqlite           # Rebuildable cache; exact location TBD
```

This is a default template, not a mandatory taxonomy. Users should be able to organize notes freely; the agent must understand the declared structure. Do not require every ordinary note to have an elaborate contract.

Conceptual entities:

- **Vault:** directory, settings, project entry point and permissions.
- **Node:** a note, concept, task, decision, conversation, or other linked artifact. Start with documents as nodes; finer-grained blocks are undecided.
- **Edge:** explicit note link or typed relationship (e.g. references, depends_on, implements, supersedes). Backlinks are derived.
- **Conversation:** ordered messages with links to relevant project nodes and accepted changes. Conversation history is evidence, not automatically authoritative project state.
- **Revision/change set:** a recorded mutation to one or more nodes, with provenance, reason and recoverable previous state.
- **Context manifest:** exact document versions or excerpts selected for a model call, selection rationale, and estimated token use. Avoid unnecessarily persisting private prompt payloads.

Consider stable node identifiers independent of filenames so renames do not destroy identity. Support standard Markdown links and investigate Obsidian-compatible wikilinks, aliases and frontmatter. Handle missing or ambiguous links explicitly. Never silently rewrite unsupported Markdown syntax.

## 6. Functional requirements

### 6.1 Vault and editing

- Create, open, switch and close local vaults without mixing their context.
- Browse folders and notes, create/edit/rename/move documents, and render Markdown.
- Detect external filesystem changes and update the editor/index safely. Handle conflicting edits without data loss.
- Support opening project files outside Kaleidos. Do not require a proprietary database to read the project's current knowledge.

### 6.2 Graph and navigation

- Display notes and relationships in an interactive graph. Open Markdown files, graph nodes, local links and backlinks in separate note tabs. Focus the existing tab for the same vault-relative path. Distinguish identical filenames in different folders.
- Keep a graph tab open alongside note tabs. Preserve its zoom, pan, search, selected center and filters while switching tabs. Closing one tab leaves the others available. Clear tabs on vault change and protect active drafts.
- Within the graph canvas, mouse-wheel and trackpad scrolling zoom around the pointer without scrolling the page. Provide zoom buttons, a percentage and Fit to restore the full view. Verify wheel input in the Windows desktop build.
- Provide backlinks, local neighborhood views, search, zoom/pan and filtering by node type or relationship.
- Highlight selected nodes and, later, the agent's actual active context. The graph should help navigation, not merely decorate the workspace.
- Treat inferred relationships as suggestions until accepted; distinguish them from explicit links.

### 6.3 Networked conversations and single agent

- Start a conversation in the vault or in the context of selected nodes. Resume previous conversations and navigate between linked conversations and documents.
- Provide a single agent loop that can discover/read/search relevant files, propose changes, and execute approved operations through scoped tools.
- Begin context assembly with the vault entry point, relevant folder contracts and explicitly selected nodes. Expand through links or search only when necessary; enforce token budgets.
- Show actual context supplied to the model (including excerpts, truncation and sources), not a speculative explanation of hidden model reasoning.
- Clearly distinguish a suggestion from an accepted decision. Do not promote model guesses into canonical project facts.
- Record enough task state on disk that a fresh session can resume without relying on the previous chat window.

### 6.4 Living documents and reviewable changes (core differentiator)

- Display the latest accepted concept, requirements and decisions in their canonical documents. Do not create a new competing document for each revision.
- When a conversation proposes a change, show the affected nodes and a before/after diff. On approval, update the existing documents and refresh the graph/editor.
- Keep a per-note timeline and a vault-wide activity/changelog view; link change sets back to their originating conversation, task or user action when available.
- Record timestamp, origin (human/agent/external where known), affected paths/node IDs, operation, reason (when supplied), and previous/new revision references. Do not invent a reason for external changes.
- Group related edits into one logical change set. Support viewing old versions and restoring a prior version as a new recorded change. Deletions and renames must be reviewable and recoverable where history exists.
- Proposed MVP policy: agent writes require explicit review and approval; ordinary human edits save normally and are captured in history. Detect stale proposals using base revision/hash checks and reject or rebase with review.
- External edits should be attributed as external/unknown; the app cannot guarantee capture of changes made while it is closed. Define recovery and retention policies explicitly.
- Preserve conversation evidence separately from current project state. Historical records must never override newer accepted state merely because retrieved text mentions an old decision.

### 6.5 Initial UI

A dockable or resizable workspace is a proposed direction; start with simple panels:

- Vault explorer and search.
- Markdown document editor/preview and graph view.
- Agent conversation panel scoped to the current vault or selected node.
- Context inspector, pending change review and history panel.

The key interaction is conversation alongside the living document: a user can discuss a change, inspect a proposed diff, accept it, and see the same document and its graph relationships update immediately.

## 7. Non-functional requirements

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
| M2 — Visual workspace | Rebuild the index from files, zoom and pan the graph, open notes and backlinks in tabs, and return to the preserved graph view |
| M3 — Living history | Make a change, view note and vault history, inspect diff, restore prior content, detect stale write |
| M4 — Single agent | One conversation can inspect scoped context, propose a linked document update, obtain approval and apply a recorded change set |
| M5 — Dogfood | Use Kaleidos to inspect and manage its own development knowledge; document actual ICM benefits and limitations |

MVP demonstration: create a vault for a project, discuss its concept, link a research note, approve a revised requirement, inspect the updated requirement in place, see the change in history, and start a fresh conversation that correctly uses the new requirement rather than the old one. Demonstrate without multi-agent orchestration.

Not initial scope: cloud sync, real-time multiuser collaboration, mobile apps, a marketplace, autonomous background agents, arbitrary code execution, mandatory embeddings/vector databases, or full Obsidian plugin compatibility. Revisit after the core experience works.

## 10. Open questions for the project owner

These do not prevent M0; resolve before implementing the affected features.

1. **Conversation topology:** Should conversations be conventional threads linked to notes, or should individual messages and branching conversations themselves be first-class graph nodes? Proposed default: threads linked to notes, with message-level provenance.
2. **Change policy:** Should agent edits always require approval, or should low-risk edits apply immediately with undo? Proposed default: review all agent writes initially.
3. **Obsidian compatibility:** Should existing Obsidian vaults open directly with round-trip compatibility, or is Markdown portability sufficient for v1? Proposed default: non-destructive opening of common Markdown/wikilinks, no plugin compatibility promise.
4. **History expectations:** Should history be automatic and app-native even without Git? How granular should human editing history be? Proposed default: logical change sets and note-level revisions, independent of Git.
5. **Model access:** Which provider or coding agent should be used first? Bring-your-own API key, local models, or both? Proposed default: one provider behind an adapter, with BYOK and no required account backend.
6. **Audience:** Is the first target general knowledge projects, software development, or both? Proposed default: desktop, single-user, general project model with software development as the initial dogfood case.
7. **Vault boundaries:** Should projects link across vaults or contain subprojects? Proposed default: isolation first, explicit links inside one vault.

## 11. Maintaining this brief

Update accepted requirements in place. Record meaningful changes in an ADR or linked project history with date, rationale and affected sections. Avoid maintaining parallel copies of the same requirements. Root AGENTS.md should point here rather than reproduce this content. When new evidence contradicts a proposal, amend the proposal and retain the rationale in the decision record.

## References

- ICM Architect: https://github.com/RinDig/icm-architect
- ICM methodology paper: https://arxiv.org/abs/2603.16021
- Tauri: https://v2.tauri.app/
- Obsidian (interaction and portability inspiration): https://obsidian.md/

