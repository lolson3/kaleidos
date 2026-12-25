# OSRS Account Progression

The primary Kaleidos development vault represents one account. It includes 77 entities, 95 authored relationships and 230 resolved Markdown links. The planning figures came from the owner. They have not been checked against current game mechanics or a live account.

## Open the working vault

Use Node 22.19 and the [project environment](../../README.md#run-the-windows-shell). From the repository root run the following commands for a new installation.

```powershell
npm.cmd run vault:check
npm.cmd run vault:seed
```

Choose **Open vault** and select `.local\vault-smoke\OSRS Account Progression`. Open [OSRS Account Progression.md](notes/OSRS%20Account%20Progression.md) first. The checked-in [notes](notes) are the canonical seed documents. Only the installed copy includes local file evidence and native history. Use it for experiments.

**Reset** by closing the vault in Kaleidos and running `npm.cmd run vault:reset`. The previous marked working vault moves to `.local\vault-archive`. A clean copy gets the same vault, node and relationship IDs with fresh file bindings. A new installation refuses to overwrite an existing folder. A reset refuses an unmarked target. Keep independent backups of personal progress. An open folder can block a Windows rename. Close the vault before retrying. The seed never contacts an account, game server or model.

## Walk the graph

Use these steps for the transitional desktop build. Use the [spatial acceptance walkthrough](../../SPATIAL-GRAPH.md#osrs-acceptance-walkthrough) for the unified scene.

1. Open **Graph** in **Layers**. Expand Equipment and Unlocks. Its five requirements pointing to Resources split into three from Crystal Equipment and two other requirements. Focus Crystal Equipment to see Crystal Shards outside the branch. Return to **Overview**. Choose **Topology**, then **Neighborhood**, enable **Inspect nodes** and select the account. Follow **contains** to Skill Progression, Mining and Lead Mining. Follow related notes from the card. To recenter the neighborhood on another note, open that note and close and reopen Graph.
2. Inspect [Crystal Equipment](notes/03%20Equipment%20and%20Unlocks/Crystal%20Equipment.md). Follow **requires** to Crystal Shards and inspect the reverse label. Compare [both routes](notes/02%20Skill%20Progression/Agility/Agility%20Route%20Choice.md) before choosing. No existing shard stock or preferred strategy was assumed.
3. Open Mining and Sailing in tabs. Check both in **Context inspector**. Compare the global [review guidance](notes/CONTEXT.md) with these explicit sources. For a connected selection use the crystal-plan example in the offline canvas.
4. In a disposable run change a balance or the proposed order in its owning note. Save and inspect **History** or **Activity**. Verify the diff, restore and reopen. A synthetic before/after example is already attached to the [roadmap](notes/07%20Roadmap/Training%20Roadmap.md). The native actor field currently permits Human only. Changes dated 2000-01-01 UTC are synthetic seed events, never historical account actions.
5. Rebuild and check for zero unresolved references, skipped notes or disconnected nodes. For identity repair testing move a file externally and follow the [reconnection walkthrough](../../README.md#assign-and-reconnect-node-ids). Markdown references remain path-based.

## Canvas and portable context

Open **Canvas.html** from the installed folder in a browser. The offline seed snapshot starts with the whole account. Expand a branch, search for a node, follow a crossing or select a discussion scope. The four presentation levels and category groups are separate from entity identity. Aggregated connections expand to the underlying directed assertions. Native Layers derives relative levels from active containment. The offline canvas uses the seed atlas and includes additional associations.

**Export full seed** downloads a portable JSON snapshot with Markdown, properties, IDs, relationships, layout, calculation examples, scope prompts and synthetic history. **Export branch**, **Export focus** and **Export results** include the chosen documents and their connections, with IDs and titles for external endpoints. Check those boundary references before sharing. The generated seed packet also lives at `.kaleidos/testing/seed-export.json`. These exports describe installation time. Later edits in Kaleidos do not update Canvas.html or the example packets.

## Modeling conventions

- [model.json](model.json) maps stable symbolic keys to files, parents and presentation levels. Keep keys stable across title or path changes. Native ID bindings live only in vault metadata. The [installer](seed.mjs) uses deterministic namespaced UUIDs, then obtains filesystem evidence from the newly written files.
- **contains**, **requires**, **constrains** and **depends on** are native predicates. Labeled Markdown references preserve weaker facts such as production, funding, concurrency and support. Their roles are also recorded in the manifest. The roadmap is an ordered preference. The app does not enforce gameplay rules.
- Frontmatter groups fields by provenance. **reported** is the supplied baseline, **plan** is an objective or preference, **historical** is an unverified earlier report or estimate, **assumption** names a modeling choice, **derived** is an arithmetic snapshot and **unknown** contains nulls. A zero balance is distinct from an unknown balance. Inspect the first paragraph and expand **Frontmatter** for structured values. Keep a space between adjacent opening brackets in nested arrays to avoid triggering the native wikilink parser.
- [calculations.json](calculations.json) describes field dependencies separately from semantic edges. A symbol such as `mine.current_xp` names one field within that node's provenance groups. The [checks](verify.mjs) exercise fixed examples only. Updating a document does not trigger live recalculation.
- [scenarios.json](scenarios.json) lists all fourteen workflows, seven synthetic prompts and four proposal examples. The two single-node prompts are selection scopes of one. No transcript or completed game objective is implied.

## Expected results

| Scenario | What to check |
| --- | --- |
| Mixed or full Prifddinas | Before stock the gaps are 1,074 or 253. With **synthetic** stock of 200 and no other gains they are 874 or 53. Only one route contributes. |
| Mining XP | The baseline gap is 3,564,940. In the test case, changing current XP to 3,052,313 and reserving 264,940 future XP leaves 3,200,000 for lead, or 40 hours. Never subtract already-earned XP again. |
| Stardust | The provisional target stays at 3,000. A test balance of 1,280 leaves 1,720. Above target the gap is zero. |
| Alchemy | 17,891 casts at 400 per hour require about 44.73 hours. An uninterrupted 44-hour window leaves 291 casts. At 46 hours all can fit if stock is available. |
| Roadmap | The mixed comparison is 152.2–162.2 hours before active Crafting. Reordering the same blocks keeps that sum. Real cash flow, gear detours and the longer route remain unresolved. |

## Development coverage

| Available now | Still needed in the desktop app |
| --- | --- |
| Native graph, navigation, tracked cards and edge history | Persistent placements, semantic zoom, hierarchy expansion and aggregation |
| Saved source preview, selections and exclusions | Independently saved conversations, branching, scoped retrieval and suggested outside evidence |
| Manual Markdown edits, history and restore | Typed property editing, reactive dependency evaluation and conflict-aware AI proposal review |
| Offline full and focused seed exports | Live export with revision binding, access policy and redaction |

For the optional native integration check, use a clean installation. This test reads the installed vault twice without editing it.

```powershell
$env:KALEIDOS_FIXTURE = "$PWD\.local\vault-smoke\OSRS Account Progression"
cargo test --manifest-path src-tauri/Cargo.toml --locked installed_fixture_round_trip -- --ignored --nocapture
```
