# Kaleidos architecture and logical schema

[Product requirements](PROJECT.md#6-functional-requirements) · [Decision 0006](knowledge/decisions/0006-shared-project-model.md) · [Current implementation](#from-the-current-build)

This is a target design. The owner approved the behavioral requirements. The record names, field layout and implementation sequence below are proposals. They describe relationships that must survive a restart without prescribing tables, a graph database or a new file format.

## What owns each fact

| Question | Authoritative record | Derived or presentational data |
| --- | --- | --- |
| What is true now? | Current vault entities, their canonical documents and accepted relationships | Cards, search results, resolved links, backlinks and graph indexes |
| Why was it discussed? | Addressable conversations, messages, citations and discussion links | A discussion overlay or a filtered list of relevant threads |
| What actually changed? | Applied changesets and recoverable revisions, with origin and review evidence | Timelines, activity feeds and rendered diffs |
| How should it look here? | View settings and placements referencing existing IDs | Rendered geometry, collapsed labels and transient selection |

A vault can be understood without replaying a transcript. Conversation text can explain a decision, contradict it or propose an alternative. Only an applied change updates the shared project. An external edit is an observed change to the authoritative file, even if Kaleidos missed the event.

## Logical schema

All references resolve within one vault. IDs are immutable, opaque and independent of paths, titles, content hashes and provider IDs. A missing reference stays visibly unresolved until repaired. Never silently attach it to a new item at a reused path. In the tables, `?` means optional and `[]` means a collection.

### Project graph and views

| Record | Essential fields | Invariant |
| --- | --- | --- |
| Vault | `id, entryNodeIds[], policy` | One current project state shared by every scope and view. A session handle only guards access while open. |
| Node | `id, type, title, properties, revisionId, document?` | May exist without a file. Start with zero or one owned document. A document has one owning node. |
| Document binding | `nodeId, relativePath, contentRevisionId` | The file at the validated path owns the Markdown body. An in-app move updates the binding and keeps the ID. |
| Relationship | `id, predicate, fromNodeId, toNodeId, properties, revisionId` | Both endpoints belong to the vault. Multiple predicates can connect the same pair. Preserve direction and meaning. |
| View | `id, name, filters, layout, showConversations` | A saved arrangement can be recreated without changing project semantics. |
| Placement | `viewId, entityRef, position, size, detail, collapsed` | An entity reference identifies a node or an optional discussion overlay. Many views can place the same entity. |

Start with named types and a map of structured values such as text, numbers, dates, booleans and lists. A type can supply labels, validation and default card fields. Validate known values, preserve unknown ones and render a generic card for an unfamiliar type. For example, a recording has a duration and a rights status, while a field observation may have only properties. No class hierarchy or plugin registry is needed.

Give each editable field one durable owner. If a field is mapped to frontmatter, both the property editor and the card edit that same field. Otherwise the canonical node record owns it. Preserve unrelated Markdown and unknown metadata. Treat generated summaries and progress calculations as derived values with source revisions. A user-authored summary can instead be an explicit property.

Keep authored semantic edges separate from links inferred by parsing Markdown. A resolved link can produce a derived `references` edge. Its source text owns that link. A typed edge such as `A depends_on B`, `A requires B`, `B constrains A` or `A contains C` has its own authored meaning. An inverse label is a view of the same edge. Editing a label or moving a card cannot silently reverse an edge. Machine suggestions stay proposals until accepted. Index rebuilding must preserve all authored records.

### Conversation graph and its connections

| Record | Essential fields | Invariant |
| --- | --- | --- |
| Conversation | `id, title, scope, activeMessageId?` | Independent of any node or provider thread. Changing focus preserves its ID, messages and earlier scope snapshots. |
| Scope | `kind, nodeIds[], relationshipIds[]` | One configuration per conversation. Multiple conversations can use the same configuration. |
| Message | `id, conversationId, parentMessageId?, author, createdAt, content, manifestId?` | Address by conversation and message ID. A parent belongs to the same conversation. Reply ancestry is acyclic. |
| Discussion link | `conversationId, nodeId, role, messageId?, changesetId?` | Many-to-many. Roles include `discussed`, `referenced`, `created` and `modified`. A cited message belongs to the linked conversation. |
| Context manifest | `id, conversationId, turnId, scopeSnapshot, provider, model, destination, budget, items[]` | Captures one turn's actual inputs. A preview is provisional until dispatch. |
| Context item | `sourceRef, revisionId, origins[], reason, excerptRef?, truncation, disposition` | Record source and inclusion rationale. Keep omissions and access decisions local, subject to visibility policy. |

A new reply to an earlier message creates a sibling continuation. Selecting a tip chooses its ancestry. Unrelated sibling text is not silently included in a model call. A user can cite another branch by message ID. A conversation branch never forks, rolls back or updates the project. When an older branch resumes, resolve current revisions and mark historical references with their original versions.

A discussion link can carry more than one role through separate records. Browsing a reference can establish discussion evidence. Only an applied changeset can establish `created` or `modified` for its actual targets. Derive both “Discussions about this item” and “Items affected by this conversation” from these links. Filtering or hiding the overlay changes neither graph.

**Promote message** lets the user select text and choose a new artifact or an existing target. Preview the resulting operations and preserve the source message address. A successful promotion creates or updates the artifact and records the corresponding link. The original message remains historical evidence. Later edits to the artifact do not rewrite it.

### Change and revision records

| Record | Essential fields | Invariant |
| --- | --- | --- |
| Vault policy | `revision, readRules, transmissionRules, writeRules` | A user-controlled vault setting. No model output or file instruction may grant permission. |
| Proposal | `id, origin, reason?, operations[], baseRevisions, reviewState` | A proposed change has no effect on accepted state. Review binds to the exact targets, operations, versions and applicable policy. |
| Operation | `kind, targetRef, expectedRevisionOrAbsence, beforeRef?, afterRef?` | Typed operation with enough information to validate, show the diff and reverse the effect. |
| Changeset | `id, time, actor, origin, reason?, proposalId?, review?, outcomes[], restoresId?` | One logical action, including any partial outcome. Each applied operation records its before and after revision references. |
| Revision | `id, entityRef, previousRevisionId?, snapshotRef, changesetId` | Immutable state of a specific entity, including an explicit deletion marker when applicable. |

The origin identifies a manual action, an agent turn with conversation and message IDs, or an observed external change with unknown details where necessary. Keep the human approver distinct from the proposer. Cite the accepted rationale or recorded discussion when available. Never manufacture a reason or require private model reasoning.

Content IDs identify bytes. Two revisions with identical bytes can have different authors and causes. Preserve those revisions even when sharing snapshot storage. Keep the [local history and optional offload boundary](knowledge/decisions/0004-note-history.md). A missing snapshot is an availability problem, never a deletion instruction.

Start with a single current revision per entity and explicit predecessor links. A future project branch could select an alternative set of revision heads. Do not encode a message branch as a project branch or build a merge engine now.

## Runtime boundaries

| Component | Responsibility |
| --- | --- |
| Rust vault and project model | Resolve IDs and paths, enforce the vault boundary, read canonical records, reconcile external changes and expose typed queries. |
| Rust context assembly and agent | Compose a bounded request, enforce policy on each retrieval and tool call, and validate structured proposals. One logical agent serves all scopes. |
| Provider adapter | Translate a reviewed request to the chosen model, enforce model limits, stream and cancel. Keep credentials in the platform store. No automatic hosted fallback. |
| Mutation and history code | Validate operations, stage recovery evidence, apply accepted changes and publish outcomes. Use the same path for edits, promotions and restores. |
| React workspace | Render projections and previews. Send user intent through narrow Tauri commands. Reflect committed revisions in every open view and preserve unsaved drafts. |

These responsibilities can remain modules in the existing application. Use ordinary local records and deterministic queries before introducing services, generalized event infrastructure or a separate graph engine.

### From focus to a model request

1. Resolve the conversation's focus. **Global** starts at project entry points and current goals. **Selection** requires at least one explicit node and no connectivity test. **Subgraph** includes a connected set and the edges that make it coherent. Keep edge direction for interpretation. Initially allow a user to select a connected network manually. If a bridge disappears, show the gap and offer reselection or Selection mode.
2. Apply vault read permissions before fetching content. Collect allowed project guidance and relevant folder contracts, explicit anchors and selected relationships. For every scope, allow bounded traversal or search beyond the starting focus to test assumptions, discover constraints and identify downstream effects. Never grant access by traversing an edge.
3. Label items `global`, `selected` or `discovered` according to how they entered context. The labels are independent of scope. Deduplicate by source and revision while keeping all applicable reasons. Mark outside-focus evidence, explain the route and let the user exclude it. Do not expose a restricted title, path or excerpt to explain a denial.
4. Evaluate transmission separately. Material allowed for local reading can still be barred from a provider request. Apply exclusions and model limits to the complete request, including conversation ancestry and tool results. Show the final destination and actual excerpts before sending. If additional retrieval changes that material, refresh the review before disclosure. A Global conversation does not automatically send the vault.
5. Associate the dispatched manifest with the turn. Preserve the exact versions and excerpt locations needed to inspect it under the retention policy. Mark unavailable historical evidence explicitly. Do not substitute today's text for an older excerpt. On a new turn, re-evaluate access, scope, budgets and freshness.

### From proposal to shared state

1. Express intent as typed operations such as `createNode`, `updateDocument`, `setProperty`, `addRelationship`, `removeRelationship`, `moveDocument` and `deleteNode`. Include both endpoint identities for edge edits and old and new paths for moves. A new target must still be absent at apply time. Identify dependencies and affected references before destructive changes.
2. Check the vault's write rules independently of who can read the target. Initially allow only denial or explicit review for AI writes. Neither model selection nor a broader focus elevates authority. Ordinary manual edits retain existing save behavior. An AI proposal cannot relax its own policy.
3. Render proposed additions, removals and modifications beside their targets. Explain external implications without quietly extending the write set. Rejection ends review without a project change. Revising a proposal invalidates approval. Record the reviewer and reviewed operation set on acceptance.
4. Re-resolve identities, permissions, referenced dependencies and base revisions immediately before applying. Block stale, unexpected or unauthorized targets. Show the conflicting state, regenerate the diff and require review again. Never silently overwrite an external edit.
5. Stage recovery data, write through the owning records and record the outcomes. For a failed batch, distinguish applied, failed and unattempted operations. Retain prior versions, expose recovery for applied operations and reconcile actual disk state. Never report full success or silently replay uncertain writes. Start with a single target.
6. Invalidate affected projections by ID. Refresh cards, open documents, relationships, history and future context. Flag changed draft bases instead of replacing drafts. From an applied revision, follow the changeset to the exact message or manual action. Restore by reviewing the inverse against current revisions and appending a new changeset.

## From the current build

[Decision 0007](knowledge/decisions/0007-vault-local-identity.md) settles the first storage boundary. Explicit adoption creates `.kaleidos/identity.json` with format version 1, vault UUID, revision token, node bindings and retired paths. Each binding stores a node UUID, relative path and local file evidence. Rebuilds resolve verified bindings without writing. External moves require user confirmation in [Node ID](README.md#assign-and-reconnect-node-ids).

The [identity module](src-tauri/src/vault/identity.rs) checks file evidence before publishing a tracked edit, then updates the mapping with the staged file's evidence under a writer lock. The note and map are separate replacements. If interrupted in between, the old binding fails verification. Inspect Activity and reconnect the saved note. File evidence is a local consistency check and can be recycled. The mapping remains authoritative.

| Today | Incremental transition |
| --- | --- |
| [Markdown access](src-tauri/src/vault.rs) resolves paths. The [graph index](src-tauri/src/vault/index.rs) carries verified IDs for tracked nodes. [Tabs](src/VaultBrowser.tsx) use those IDs when available and temporary paths otherwise. | Persist an unambiguous ID before creating a durable reference. Preserve ordinary Markdown links and keep untracked vaults readable without writing on open. |
| [History](src-tauri/src/vault/history.rs) records the path, content references and an optional node ID. | Extend node-linked revisions with origin messages and applied operations. Keep legacy records readable without inferring continuity from a matching name or identical bytes alone. |
| [Graph](src/Graph.tsx) renders an SVG snapshot with geometric zoom. | Build a first read-only card from existing node data. Add semantic detail and editing through existing save and review operations. Preserve layout independently. |
| [Context preview](src-tauri/src/vault/context.rs) resolves tracked selections before gathering folder guidance and rechecks their bindings before returning the bounded preview. | Add source classifications, reviewed discovery and model-specific limits before sending. No model call or conversation persistence exists in the preview. |

On assignment or manual reconnection, replace the temporary tab and explicit selection keys with the verified ID. Merge duplicates and retain the existing tracked tab position. Resolve a tracked activation at the current binding. Polling and saving a draft require the same ID at the original path. Never fall back to a reused path when the binding fails. Graph snapshots retain their geometry and labels until rebuilt. Markdown links and suggested guidance remain path-based. The identity store, typed edges and conversation links must be backed up with the vault.

## Acceptance walkthrough

Use the fictional Harbor Radio project from the [sample vault](fixtures/Notes/Readme.MD). These are target checks for future implementations.

1. Place recording `R` and running order `O` in both an episode view and a rights review view. A document-free constraint `C` limits use of `R`. The running order requires `R`. Moving a card leaves both relationships intact. Moving the recording's Markdown file preserves `R` in both views after index rebuild.
2. Start a Selection conversation about `R` and an unconnected budget item. Discover `C` outside the selection. If reading it is denied, omit its confidential details. If only transmission is denied, keep it out of the outgoing request. Neither permission grants a write.
3. Focus a Subgraph discussion on `C → R ← O`. Branch at message `m2` to explore two timings. Neither branch changes the running order. Promote a recommendation from `m3` into a proposed update to `O`. Rejecting it leaves the schedule unchanged.
4. Review a revised proposal. If an external edit lands first, the old approval cannot apply. After renewed review, accept changeset `S`. Both cards and the document show the accepted timing wherever they display `O`. Follow `O → S → m3` and navigate back from that discussion. Hiding discussions leaves project edges visible.
5. Start a Global conversation. It sees the current running order and can cite the earlier alternative as historical evidence. Restore the previous value through a new changeset. Both the earlier approval and the restoration remain inspectable.
