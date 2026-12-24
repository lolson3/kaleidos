# Kaleidos

Kaleidos is a local-first desktop workspace for persistent AI-assisted projects.

- [Project brief](PROJECT.md) for product goals, requirements, and milestones.
- [Development workflow](development/CONTEXT.md) to start or resume a change.
- [Current work](development/CONTEXT.md#current-work) for the active milestone and next action.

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

## Browse a vault

Choose **Open vault** and select an existing local folder. Select a subfolder or a Markdown note in the sidebar. **Up** returns to the parent folder. **Refresh** reloads the folder listing and clears the preview. Canceling **Switch vault** keeps the current tabs. Switching or closing a vault clears them.

### Work with tabs

Open a file, graph node, backlink or local link to add a note tab. Opening the same path again reuses its tab. Folder paths distinguish notes with matching filenames. Select a tab to return to it or use **×** to close just that tab. Finish editing before changing tabs.

The **Graph** tab retains its search, zoom, pan, filters and original focus while you read notes. Use **Rebuild** to refresh the snapshot. To center on a different note, close the graph tab, open that note and choose **Graph** again.

Kaleidos supports UTF-8 `.md` files up to 4 MiB. Linked folders and Windows reparse points are excluded. The app starts without a vault on each launch. Reopen the folder to see saved notes.

While a vault is open, Kaleidos checks the current folder and displayed note about every three seconds. The reading preview reloads changes automatically. If a file disappears or becomes unreadable, the last preview remains visible with a warning. While editing, an external change triggers a warning and leaves your draft intact.

## Follow note links

In the reading preview, select a relative link such as `[Ideas](../Ideas.md)` or a vault-root link such as `[Plan](/Notes/Plan.md)`. A bare wikilink like `[[Plan]]` searches the vault on demand and requires a unique match. Use `[[Notes/Plan|Project plan]]` to specify the folder and label. Heading fragments open the note without scrolling to the heading.

External links and draft preview links stay inactive. Images appear as descriptions and raw HTML is skipped.

## Explore the graph

Open a vault and choose **Graph**. Each dot represents a Markdown note. Arrows point from a note to the notes it links to. Select a dot or focus it and press Enter to open the note. Hover for its full path. Search filters paths.

Point at a note and scroll up or down with the mouse wheel or trackpad to zoom around it. Use **+** and **−** to zoom around the center instead. Drag the background to pan. **Fit** recenters the graph and returns to 100%.

Open **Graph** from a note to highlight it in amber. Choose **Neighborhood** for its direct connections, **Incoming** for notes linking to it, or **Outgoing** for notes it links to. In the reading preview, **Backlinks** opens a list of source paths you can follow. Finish editing before navigating.

Each new view builds a local snapshot from saved files. Choose **Rebuild** after a change, or close and reopen the view. **Cancel** stops a scan. No index files are written. Duplicate links count once per direction. Missing and ambiguous references have no arrow. Skipped items include unreadable notes and inaccessible subfolders.

### Try the sample vault

Open a copy of [fixtures/Notes](fixtures/Notes/Readme.MD) as a vault and select **Readme.MD**. The sample follows a harbor radio production from recording to broadcast. Start with **First Light** for direction filters and backlinks. **Link Lab** holds two intentional failures. **Quiet Room** is isolated until you try the edit in the guide.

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
