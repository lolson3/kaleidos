# Kaleidos

Kaleidos is a local-first desktop workspace for persistent AI-assisted projects.

- [Project brief](PROJECT.md) for product goals, requirements, and milestones.
- [Architecture](ARCHITECTURE.md) for the target data model and how the current application can adopt it.
- [Development workflow](development/CONTEXT.md) to start or resume a change.
- [Current work](development/CONTEXT.md#current-work) for the active milestone and next action.
- [Windows spatial workspace](experiments/spatial-host/README.md) for the native GPU graph and review tools.
- [OSRS Account Progression](fixtures/osrs/README.md) is the primary development and testing vault.

## Build the Windows spatial workspace

Use the [Windows prerequisites](#run-the-windows-shell) and install dependencies with `npm.cmd ci`. From the repository root run `npm.cmd run build:spatial`. Open `experiments\spatial-host\target\release\kaleidos-spatial-host.exe` or use [workspace.cmd](experiments/spatial-host/workspace.cmd). Open a vault and choose **Graph**.

The executable embeds the UI and starts the read-only spatial workspace. Graph placements are local preferences. Use the desktop shell below for vault edits. The [host guide](experiments/spatial-host/README.md) covers the node lab, diagnostics and smoke tests.

## Run the Windows shell

Use Node.js 22.19 with npm, stable Rust for Windows MSVC, Visual Studio C++ build tools with a Windows SDK, and the WebView2 runtime. Run commands in PowerShell from the repository root.

If using the optional project-local Rust installation, set these variables for the current session. Skip this block when Cargo is already on PATH.

```powershell
$env:CARGO_HOME = "$PWD\.local\cargo"
$env:RUSTUP_HOME = "$PWD\.local\rustup"
$env:Path = "$env:CARGO_HOME\bin;$env:Path"
```

```powershell
npm.cmd ci
npm.cmd test
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --debug --no-bundle
.\src-tauri\target\debug\kaleidos.exe
```

The first build downloads dependencies. The executable embeds the UI. Expect “Kaleidos”, “No vault open” and the version from [Cargo.toml](src-tauri/Cargo.toml). Close the window and rerun the last command offline to verify restart.

For live development use `npm.cmd run tauri dev`. Running Vite alone omits the Rust host that supplies the version.

## Primary test vault

With the local test vault sources installed, run `npm.cmd run vault:seed` once from the repository root. Choose **Open vault** and select `.local\vault-smoke\OSRS Account Progression`. Start with the account overview and choose **Graph → Layers**. The 77 notes already have stable IDs. The [fixture guide](fixtures/osrs/README.md) covers the offline canvas, test cases, exports and reset.

Use `npm.cmd run vault:check` to validate the source. With the vault closed, `npm.cmd run vault:reset` archives the working folder and creates a clean copy with the same logical IDs. The desktop app continues to open a vault only when chosen.

## Browse a vault

Choose **Open vault** and select an existing local folder. Select a subfolder or a Markdown note in the sidebar. **Up** returns to the parent folder. **Refresh** reloads the folder listing and clears the preview. Canceling **Switch vault** keeps the current tabs. Switching or closing a vault clears them.

### Work with tabs

Open a file, graph node, backlink or local link to add a note tab. Tracked tabs use the [node ID](#assign-and-reconnect-node-ids). Other tabs use the file path. Folder paths distinguish matching filenames. Select a tab to return to it or use **×** to close just that tab. Finish editing before changing tabs.

If another file occupies a tracked tab's old location, opening it separately can show two tabs with the same path. A short ID marks the tracked tab and **file** marks an untracked one. Selecting a disconnected tab asks you to reconnect it. If a tracked note moves during editing, keep the draft with **Save a copy**.

The **Graph** tab retains its search, zoom, pan, filters and original focus while you read notes. Use **Rebuild** to refresh the snapshot. To center on a different note, close the graph tab, open that note and choose **Graph** again.

Kaleidos supports UTF-8 `.md` files up to 4 MiB. Linked folders and Windows reparse points are excluded. The app starts without a vault on each launch. Reopen the folder to see saved notes.

While a vault is open, Kaleidos checks the current folder and displayed note about every three seconds. The reading preview reloads changes automatically. If a file disappears or becomes unreadable, the last preview remains visible with a warning. While editing, an external change triggers a warning and leaves your draft intact.

## Inspect local context

Open a few notes, then choose **Context inspector** in the sidebar. The first preview selects the current note. Check or uncheck open notes to change the scope. The inspector suggests root `AGENTS.md`, `PROJECT.md` and `CONTEXT.md` files and the `CONTEXT.md` files along selected paths when present. Use **Exclude** to remove a suggestion. Closing a tab removes its explicit selection. Changing vaults resets the scope.

**Refresh preview** rereads saved files. Explicit tracked selections follow confirmed moves and use the new folder's guidance. If an ID is disconnected, reconnect the note or uncheck it before previewing. Suggested guidance and its exclusions are path-based. The inspector does not follow links or read history. It supports up to 16 selected notes and 64 candidate sources. Dot-prefixed paths and linked folders are excluded. Review the text for sensitive material yourself. There is no secret detector.

Choose a 1–64 KiB budget to see where excerpts are shortened. **Exact context JSON** shows the serialized preview, including paths, text and truncation flags. The byte count includes JSON escaping. Model-specific token limits will apply during provider integration. This preview runs locally without an API key and sends nothing.

## Follow note links

In the reading preview, select a relative link such as `[Ideas](../Ideas.md)` or a vault-root link such as `[Plan](/Notes/Plan.md)`. A bare wikilink like `[[Plan]]` searches the vault on demand and requires a unique match. Use `[[Notes/Plan|Project plan]]` to specify the folder and label. Heading fragments open the note without scrolling to the heading.

External links and draft preview links stay inactive. Images appear as descriptions and raw HTML is skipped.

## Explore the graph

These controls describe the current build. The [unified spatial graph](SPATIAL-GRAPH.md) will replace Layers and Topology together after navigation and editing reach parity.

Open a vault and choose **Graph**. Vaults with active containment open in **Layers**. Other vaults start in **Topology**. Switch between them at the top.

### Layers

Start at **Overview**. Use **+** to reveal a group's children or **Focus** to make that group L0. The number after + counts all hidden descendants. Choose a level limit to reset expansion for that focus. Scroll across and down through the levels. **Compact**, **Summary** and **Detail** change card size and reveal saved excerpts and frontmatter. The title opens the note.

Solid branches show the display hierarchy. Dashed lines connect other visible endpoints. Choose **Links** on a card to highlight its connections and filter the list below the canvas. Counts include original relationships within the group and across the focus boundary. Expand a row to see the direction, original note pair and edge ID for each contributor. **Authored** omits Markdown references. **All links** includes them. Filtering keeps the chosen hierarchy intact.

The overview and each focused group keep separate settings while the graph tab stays open. Rebuilding or closing clears them. Use **Topology** for neighborhood search and relationship editing.

### Topology

Each dot represents a Markdown note. Arrows point from a note to the notes it links to. Select a dot or focus it and press Enter to open the note. Hover for its full path. Search filters paths.

Point at a note and scroll up or down with the mouse wheel or trackpad to zoom around it. Use **+** and **−** to zoom around the center instead. Drag the background to pan. **Fit** recenters the graph and returns to 100%.

Open **Graph** from a note to highlight it in amber. Choose **Neighborhood** for its direct connections, **Incoming** for notes linking to it, or **Outgoing** for notes it links to. In the reading preview, **Backlinks** opens a list of source paths you can follow. Finish editing before navigating.

Each new view builds a local snapshot from saved files. Choose **Rebuild** after a change, or close and reopen the view. **Cancel** stops a scan. No index files are written. Duplicate links count once per direction. Missing and ambiguous references have no arrow. Skipped items include unreadable notes and inaccessible subfolders.

### Inspect a graph node

1. In **Graph** choose **Topology**, enable **Inspect nodes** and select a dot with the mouse, Enter or Space. On narrow windows the card appears below the graph. Try **First Light** in the **sample vault**. Its heading and opening paragraph appear separately from the frontmatter containing the production status.
2. Expand **Incoming** or **Outgoing** and select a linked note to inspect it without opening another tab. The counts include all links in the snapshot, even when search or a filter hides some of them.
3. Choose **Open note** to read or edit the document in a tab. Returning to the graph reloads the saved text. **Refresh card** rereads just this note. **Rebuild** updates graph paths and connections after moves or link edits.
4. **Dismiss** closes the card. Turn off **Inspect nodes** to open notes directly from dots again.

The document preview is read-only. It shows the first Markdown heading or filename, up to 320 characters of the first paragraph, and optional frontmatter and node ID. No model is contacted and no ID is assigned by inspection.

### Connect tracked notes

1. [Assign node IDs](#assign-and-reconnect-node-ids) to two notes in a working copy of the sample vault, such as **First Light** and **Consent**. Open **Graph** or choose **Rebuild** if the graph is already open.
2. Enable **Inspect nodes**, select **First Light** and choose **+ Add relationship**. Select **requires** and the **Consent** note. Other choices are **depends on**, **constrains** and **contains**.
3. Choose **Review**. Check the direction and both paths before **Confirm add**. A dashed arrow shows the relationship. Solid arrows still represent Markdown links. You can use different relationship types between the same pair.
4. Select **requires** on the source card to inspect the other end. It reads **required by**. Both cards show the same relationship and its **History**. Choose **Remove** or **Restore** and confirm to reverse the last operation.

Graph direction filters include both kinds of connection. Backlinks and the Markdown link counts on cards only include parsed links. Relationship changes leave note contents alone. They appear in the relationship's history on the card. **Activity** still lists document changes.

Back up `.kaleidos/relationships.json` together with `.kaleidos/identity.json` and the notes. Reconnect missing endpoints before editing a relationship. Rebuild after changes in another window. If the relationship file cannot be verified, restore a known good backup. The initial file limit is 8 MiB including history.

### Try the sample vault

The smaller Harbor Radio fixture remains available for link parser regression checks, including deliberately unresolved references. Use [OSRS Account Progression](fixtures/osrs/README.md) for primary development.

If available locally, open a copy of **fixtures/Notes** as a vault and select **Readme.MD**. The sample follows a harbor radio production from recording to broadcast. Start with **First Light** for direction filters and backlinks. **Link Lab** holds two intentional failures. **Quiet Room** is isolated until you try the edit in the guide.

To create a fresh working copy from the repository root, run these PowerShell commands. The unique destination keeps previous test edits intact.

```powershell
$sample = Join-Path $env:TEMP ("Kaleidos-Notes-" + [guid]::NewGuid())
Copy-Item -LiteralPath fixtures/Notes -Destination $sample -Recurse
Write-Output $sample
```

## Edit Markdown

Choose **New note** in the current folder or open a note and choose **Edit**. Use **Preview** and **Source** to switch views. **Save** or **Ctrl+S** writes the draft. New names get a `.md` extension if needed. Save or cancel before navigating or closing the window. Drafts live in memory until saved.

If another program changes or deletes the note, **Save a copy** lets you keep your version under a new name. Refresh and reopen the original to see its latest contents. Kaleidos checks the original bytes immediately before replacing the file. A simultaneous external write between that check and replacement can still race.

Saving preserves the UTF-8 BOM and uses the first line ending throughout an edited file. New files require a filesystem with hard link support, such as NTFS. A crash can leave a sibling `.kaleidos-*.tmp` file. Check its contents for recoverable edits.

## Assign and reconnect node IDs

1. Open a note and select **Node ID → Assign new ID**. This creates a vault-local mapping in `.kaleidos/identity.json`. Neither opening the vault nor assigning the ID changes the Markdown. Assignment is optional, one note at a time.
2. Edit and save the note. Rebuild the graph to see the count of notes with IDs. Hover over a tracked node to see its ID.
3. Move the file externally. Open its new location, choose **Node ID**, select its former path and ID, then **Confirm reconnection**. Verify the ID and open **History**. A copy left alongside the original can get its own ID.

4. If both locations were open, confirm that one tab remains for the reconnected node. Return to **Context inspector** to check that the previous selection now displays the new path. Rebuild the graph to update its labels and edges.

Check the intended file carefully. Reconnection transfers access to the earlier node history. An external editor that replaces the file can require reconnection at the same path. If a different file occupies the old location, reconnect the original first, then give the replacement a new ID. Update Markdown links manually.

**Back up the entire .kaleidos directory with the notes.** Lost bindings cannot be recovered from Markdown alone. A damaged map can block saves. Preserve it and restore a known good backup before reconnecting. Avoid simultaneous changes from multiple programs.

## Review and restore changes

Open **History** from a note to see its saved changes, or **Activity** in the header for all recorded paths in this vault. The first Kaleidos edit of an existing note preserves the original. Creating a new note records its first saved version. Draft keystrokes stay in memory.

1. Select a change. **Changes** highlights removed and added lines. For changes above 1 MiB of combined text or 30,000 lines, inspect the individual versions instead.
2. Choose **Before** or **After** and review the text. Choose **Restore this version** and **Confirm restore**. The restore keeps the displaced text and adds a new entry.
3. If the file changed after review, use **Refresh history** and review the latest state. For a missing note, select its recorded path in **Activity**. Restore can recreate it if its original folder still exists. Rebuild an open graph to show changed links.

### Storage and recovery

Kaleidos writes history on save or restore to `.kaleidos/history` inside the vault. The reserved `.kaleidos` directory is excluded from browsing and graph scans. JSON records reference exact UTF-8 snapshots under `objects` by SHA-256 ID. Identical text shares storage. Markdown files remain authoritative. Git and cloud accounts are unnecessary. Kaleidos does not upload history.

**Keep the whole history directory in private backups.** Versions are retained without automatic pruning. Copies and sync services can include earlier text even after you remove it from a note. Snapshots are unencrypted. Do not delete individual objects to save space because multiple changes can refer to one object.

If history cannot be staged, the save stops. After interruption, **Activity** may show an unconfirmed change. Its **After** text may never have been published. Inspect the file on disk before restoring. Kaleidos never replays a pending change automatically. Unreadable records are counted and missing or damaged snapshots cannot be restored. Failed writes can leave unreferenced objects or temporary files.

After assignment, note history follows the ID across confirmed moves. Activity retains the path at the time of each save. Earlier path-only versions remain readable in Activity. Restore is blocked for unresolved IDs and for path-only records at tracked or retired paths. Copy the snapshot manually if necessary. Only untracked notes at unused paths can be recreated directly from path-only history.

History flags differences between the previous save and the next recorded input or the current disk version. It cannot identify who made an external edit or capture every intermediate version. The same final comparison and replacement race described above applies to restores.
