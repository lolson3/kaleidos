# Kaleidos architecture and logical schema

[Product requirements](../PROJECT.md#6-functional-requirements) · [Decision 0006](../decisions/0006-shared-project-model.md) · [Current implementation](#from-the-current-build)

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
| View | `id, name, hierarchy, roots, expanded, levelLimit?, filters, detail, layout, camera, showConversations, visiblePlanes?, activePlane?, aggregateHidden?` | An arrangement in one workspace. Interpret a legacy level limit as a contiguous initial mask when no explicit mask exists. Detail is a preference or override. Save only durable entity references. |
| Placement | `viewId, occurrenceId, entityRef, x, y, z?, width, height, depth?, planeId?, pinned?` | Arrangement-local. Resolve absent elevation from plane and absent thickness from style. Never infer semantic depth from a coordinate. |
| Plane | `projectionId, planeId, relativeLevel, elevation` | Derived from the active hierarchy and frame. Reconcile visibility by stable keys within that frame. |
| Camera | `target, orientation, projection, scale, clipRange` | Orthographic by default. Presets update the camera alone. Keep transient animation and viewport size out of project records. |
| Interaction | `session, sceneGeneration, selectionIds, focusedId?, hover?, gesture?` | Session only. Link selection to entities and hits to occurrences. |
| Bundle | `fromRef, predicate, toRef, memberEdgeIds[], classification` | Derived evidence for one projection. Preserve original endpoints via snapshot lookup. |
| Scene | `session, generation, sourceRevision, planes[], blocks[], routes[], overlays[]` | Rebuildable world geometry, content references and picking keys. No window, GPU or React types. |

Start with named types and a map of structured values such as text, numbers, dates, booleans and lists. A type can supply labels, validation and default card fields. Validate known values, preserve unknown ones and render a generic card for an unfamiliar type. For example, a recording has a duration and a rights status, while a field observation may have only properties. No class hierarchy or plugin registry is needed.

Give each editable field one durable owner. If a field is mapped to frontmatter, both the property editor and the card edit that same field. Otherwise the canonical node record owns it. Preserve unrelated Markdown and unknown metadata. Treat generated summaries and progress calculations as derived values with source revisions. A user-authored summary can instead be an explicit property.

Keep authored semantic edges separate from links inferred by parsing Markdown. A resolved link can produce a derived `references` edge. Its source text owns that link. A typed edge such as `A depends_on B`, `A requires B`, `B constrains A` or `A contains C` has its own authored meaning. An inverse label is a view of the same edge. Editing a label or moving a card cannot silently reverse an edge. Machine suggestions stay proposals until accepted. Index rebuilding must preserve all authored records.

### Graph projections

[Decision 0009](../decisions/0009-spatial-graph.md) replaces separate layered and topological interfaces. The [spatial specification](SPATIAL-GRAPH.md) defines interaction, hosting and delivery. The schema above is additive. Existing files, verified bindings, authored relationships, changesets and conversation references require no migration.

1. **Semantic snapshot.** Retain verified node and edge IDs, predicates and source revisions. Exclude inactive revisions and report unavailable endpoints. Derive Markdown reference keys from ordered endpoints. Keep temporary file keys session-local. Never infer containment from folders or coordinates.
2. **Hierarchy.** Resolve the selected root or forest and traversal memberships before filtering. Use the shortest path with stable input order for ties. Visit each entity once, retaining alternate parent and cycle edges. Seed unvisited cyclic components deterministically. In a framed group use its children as relative level zero and expose the frame through the breadcrumb. A leaf remains visible. A shared node can occupy a different level when reached from a different focus. Keep the frame's incident facts inspectable.
3. **Projection.** Compute branch eligibility and visible planes separately. Hiding an intermediate plane must not hide eligible descendants on a selected deeper plane. Collapse suppresses descendants. Choose an active plane among those visible. For each filtered original edge use exact visible endpoints first. With aggregation enabled map hidden in-scope endpoints to their nearest visible display ancestor. Never map to an arbitrary peer or reassign an outside endpoint.
4. **Evidence.** Group by ordered representative pair and predicate. Keep source IDs once per qualifying edge. Equal representatives become internal evidence. With one represented endpoint show a boundary entry with the original opposite ID and a reason (hidden or outside focus). With neither, omit the edge. When aggregation is off only direct visible pairs form drawn links. Keep hidden endpoint evidence inspectable. Camera culling and text detail never alter membership or counts.
5. **Layout and scene.** Measure bounded content before solving rectangle positions and world routes. Keep arrangement coordinates independent of camera and visibility. Resolve each block to a placement, occurrence, entity, content revision and bounds. Resolve each route to a direct connection or bundle plus ports and world points. Overlay records reference their proposal or discussion separately. Cache by revision and affected inputs. A future projection with repeated occurrences must choose one endpoint occurrence per edge.
6. **Interaction and rendering.** Rust interaction state owns the camera and selection for the active workspace. Consume a consistent scene generation for drawing and picking. Camera changes invalidate visibility tests and text detail alone. Filters and expansion recompute projection and affected routes. Explicit moves update arrangement geometry. Only a validated project operation replaces canonical facts. Publish a new generation atomically and ignore stale reads, picks and events from past sessions.

### Spatial presentation boundary

Follow [0009](../decisions/0009-spatial-graph.md) and the [organic layout proposal](../decisions/0011-organic-spatial-layout.md). Use the same scene for top, side and perspective views. Keep model, layout, visibility and interaction revisions independent.

[0013](../decisions/0013-spatial-readability.md) separates the [projection adapter](../../src/ui/graph/spatial.ts), [placement worker](../../src/native/src/spatial/layout_worker.rs) and [visual emphasis](../../src/native/src/spatial/emphasis.rs). The adapter supplies unfiltered affinity weights, upper-plane references, filtered bundles with original member IDs retained in the inspector, and representatives for hidden IDs. Only the worker reads placement preferences. Only the renderer determines visual density. Project facts, agent retrieval and context budgets never consume visibility or opacity. Context Inspector supplies explicit scope keys today. A future active conversation supplies the same ID list without depending on the display.

[0012](../decisions/0012-spatial-node.md) proposes a [node primitive](SPATIAL-NODE.md) at the scene-to-GPU boundary. Assemble local face frames from the occurrence bounds and plane elevation. Cache the shaped content by revision, typography, dimensions and density. Center the reading plane in the volume and align its ink to camera right and up. Keep ports fixed to the shell. Keep state, camera and disposable material resources out of the project model. The [G2 workspace](SPATIAL-NODE.md#g2-workspace) and isolated lab share the volume, text shaping and shader. The host bounds its per-device page cache and keeps routed relationships in placement coordinates. [All layers](SPATIAL-NODE.md#combined-view) composes independent per-depth XY layouts with transient elevations. Depth and stencil identify the closest visible cube. The same volume frames govern picking. Camera velocity and visibility remain view-local.

| Boundary | Inputs and output | Invalidation |
| --- | --- | --- |
| Semantic projection | Stable entity and occurrence keys, containment, predicates, direct members and bundle evidence | A layout hint, hidden match or camera change grants no access and never alters the graph or reviewed conversation scope. |
| Measurement | Saved title, summary, relevant typed fields and font metrics produce padded rectangle bounds | Remeasure edited content and typography at reference scale. Screen detail and camera scale leave the footprint intact. |
| Layout | Current frame, plane, relationship weights, group affinity, prior centers and pins produce XY centers in world units | Reserve pins and unchanged neighbors first. Insert or repair locally. Visibility and edge display filters reuse centers. Explicit reflow applies only to unpinned placements. |
| Routes and picking | Clip directed paths to boundary ports, avoid unrelated rectangles and share sampled segments, label bounds and depths with hit testing | Rebuild incident and obstructed paths after a move. Discard results for stale revisions. A route carries the original edge IDs even when simplified for display. |
| Composition | Plane order and spacing supply Z. The camera transforms one scene and visibility mask. | Reveal an adjacent plane without changing existing XY. Draw cross-plane edges from stable ports even across hidden layers. Keep GPU resources disposable. |

Persist view preferences separately from project content. Key by vault identity, named arrangement, focus, relative layer and occurrence. Save world centers, pins and format version. Keep missing placements dormant, reconcile by ID and avoid allocating identities for path-only notes. Never persist excerpts, credentials, conversation membership or transient GPU indexes in layout data. Treat corrupt records as recoverable view errors. Report conflicting pins and keep prior intent available for explicit resolution. Application-local settings must not modify vault files, history or relationship revisions.

The [Windows workspace](../guides/windows.md) runs in the desktop executable with a read-only command handler. Rust handles both individual planes and the combined stack. Its versioned local store uses one default view per frame and depth. Projected layout affinities remain separate from visible typed links. A [single worker](../../src/native/src/spatial/layout_worker.rs) owns layout, routing and ordered preference updates. A later display request can cancel an obsolete solve. Accepted moves and pin changes drain in order. The UI publishes only the current generation for the requested plane and session, using the latest viewport bounds. Window resizing and device recovery have independent lifetimes. React owns menus and editor integration. Keep the GPU viewport clear of overlapping WebView controls.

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

Content IDs identify bytes. Two revisions with identical bytes can have different authors and causes. Preserve those revisions even when sharing snapshot storage. Keep the [local history and optional offload boundary](../decisions/0004-note-history.md). A missing snapshot is an availability problem, never a deletion instruction.

Start with a single current revision per entity and explicit predecessor links. A future project branch could select an alternative set of revision heads. Do not encode a message branch as a project branch or build a merge engine now.

## Runtime boundaries

| Component | Responsibility |
| --- | --- |
| Rust vault and project model | Resolve IDs and paths, enforce the vault boundary, read canonical records, reconcile external changes and expose typed queries. |
| Rust context assembly and agent | Compose a bounded request, enforce policy on each retrieval and tool call, and validate structured proposals. One logical agent serves all scopes. |
| Provider adapter | Translate a reviewed request to the chosen model, enforce model limits, stream and cancel. Keep credentials in the platform store. No automatic hosted fallback. |
| Mutation and history code | Validate operations, stage recovery evidence, apply accepted changes and publish outcomes. Use the same path for edits, promotions and restores. |
| Rust projection and layout | Build immutable snapshot derivatives, measured placements and world scenes. Keep these modules independent of Tauri and renderer APIs. |
| Rust interaction and GPU adapter | Translate input to camera and selection changes or application intents. Draw and pick one scene. Own disposable device resources. No vault mutation authority. |
| React workspace | Manage tabs, document editing, inspector, accessible controls, discussions and review. Send user intent through narrow Tauri commands. Reflect committed revisions in every open view and preserve unsaved drafts. |

These responsibilities can remain modules in the existing application. Use ordinary local records and deterministic queries before introducing services, generalized event infrastructure or a separate graph engine.

### Graph command boundary

Use a session handle, workspace ID and request sequence on control messages. Include the scene generation on hit-dependent actions. React sends viewport bounds in logical units with the current scale, focus and plane changes, filters and explicit navigation intents. Rust returns acknowledged state, visible and selected IDs, hidden counts, contributor queries and open or review intents. Share one selection state with the accessible controls. Reconcile out-of-order responses against the latest acknowledged sequence. Query bounded summaries on demand. Send neither frame data nor the entire vault through this interface.

For example, opening a picked block resolves occurrence to entity in the active scene. The existing document service checks the binding at activation. If stale, offer refresh or reconnection. A proposal carries its own reviewed revision preconditions even if the scene is current. On vault close cancel pending work and clear selection, content caches and pending events.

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

[Decision 0007](../decisions/0007-vault-local-identity.md) settles the first storage boundary. Explicit adoption creates `.kaleidos/identity.json` with format version 1, vault UUID, revision token, node bindings and retired paths. Each binding stores a node UUID, relative path and local file evidence. Rebuilds resolve verified bindings without writing. External moves require user confirmation in [Node ID](../guides/desktop.md#assign-and-reconnect-node-ids).

The [identity module](../../src/native/src/vault/identity.rs) checks file evidence before publishing a tracked edit, then updates the mapping with the staged file's evidence under a writer lock. The note and map are separate replacements. If interrupted in between, the old binding fails verification. Inspect Activity and reconnect the saved note. File evidence is a local consistency check and can be recycled. The mapping remains authoritative.

| Today | Incremental transition |
| --- | --- |
| [Markdown access](../../src/native/src/vault.rs) resolves paths. The [graph index](../../src/native/src/vault/index.rs) carries verified IDs for tracked nodes. [Tabs](../../src/ui/VaultBrowser.tsx) use those IDs when available and temporary paths otherwise. | Persist an unambiguous ID before creating a durable reference. Preserve ordinary Markdown links and keep untracked vaults readable without writing on open. |
| [History](../../src/native/src/vault/history.rs) records the path, content references and an optional node ID. | Extend node-linked revisions with origin messages and applied operations. Keep legacy records readable without inferring continuity from a matching name or identical bytes alone. |
| [Graph](../../src/ui/Graph.tsx) adapts a [shared snapshot](../../src/ui/graph/model.ts) to [topology](../../src/ui/graph/topology.ts) or [layer projections](../../src/ui/graph/projection.ts), [band layout](../../src/ui/graph/layout.ts) and [cards](../../src/ui/graph/Layers.tsx). The topology [inspector](../../src/ui/NodeCard.tsx) retains [relationship editing](../../src/ui/Relationships.tsx). Both read [saved documents](../../src/native/src/vault/card.rs). | Preserve the tested identity and evidence semantics in Rust. Replace both legacy adapters together at [G2](SPATIAL-GRAPH.md#delivery-gates). Keep existing save and review operations. |
| [Context preview](../../src/native/src/vault/context.rs) resolves tracked selections before gathering folder guidance and rechecks their bindings before returning the bounded preview. | Add source classifications, reviewed discovery and model-specific limits before sending. No model call or conversation persistence exists in the preview. |

On assignment or manual reconnection, replace the temporary tab and explicit selection keys with the verified ID. Merge duplicates and retain the existing tracked tab position. Resolve a tracked activation at the current binding. Polling and saving a draft require the same ID at the original path. Never fall back to a reused path when the binding fails. Graph snapshots retain their geometry and labels until rebuilt. Markdown links and suggested guidance remain path-based. The identity store, typed edges and conversation links must be backed up with the vault.

### Authored relationship storage

The [first implementation](../../src/native/src/vault/relationships.rs) keeps a versioned, vault-bound `.kaleidos/relationships.json` file. One UUID identifies each ordered source, predicate and target combination. Edges between two distinct IDs may have different predicates. These are descriptive assertions. No transitive inference, cycle checks or automatic file organization occur.

Each confirmed operation appends a timestamped human revision with a UUID and the new active state. The last revision determines visibility. Removal and restoration preserve the edge ID and earlier evidence. The card reads history directly from the record. Future changesets can reference these revision IDs. Document history stays separate.

The graph snapshot includes a digest of the reviewed file. The writer takes the identity lock, checks the vault, digest, operation and verified endpoint bindings, stages the full bounded file and rechecks the bindings and digest before replacing it. External programs can still race the final filesystem operation. Keep all revisions together for this first version. Revisit storage before increasing the 8 MiB limit or introducing batch operations.

## Acceptance walkthrough

Run the [graph checks](SPATIAL-GRAPH.md#graph-acceptance-walkthrough) alongside the following provenance checks.

Use the fictional Harbor Radio project from the **sample vault**. These are target checks for future implementations.

1. Place recording `R` and running order `O` in both an episode view and a rights review view. A document-free constraint `C` limits use of `R`. The running order requires `R`. Moving a card leaves both relationships intact. Moving the recording's Markdown file preserves `R` in both views after index rebuild.
2. Start a Selection conversation about `R` and an unconnected budget item. Discover `C` outside the selection. If reading it is denied, omit its confidential details. If only transmission is denied, keep it out of the outgoing request. Neither permission grants a write.
3. Focus a Subgraph discussion on `C → R ← O`. Branch at message `m2` to explore two timings. Neither branch changes the running order. Promote a recommendation from `m3` into a proposed update to `O`. Rejecting it leaves the schedule unchanged.
4. Review a revised proposal. If an external edit lands first, the old approval cannot apply. After renewed review, accept changeset `S`. Both cards and the document show the accepted timing wherever they display `O`. Follow `O → S → m3` and navigate back from that discussion. Hiding discussions leaves project edges visible.
5. Start a Global conversation. It sees the current running order and can cite the earlier alternative as historical evidence. Restore the previous value through a new changeset. Both the earlier approval and the restoration remain inspectable.
