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

Choose **Open vault** and select an existing local folder. Select a subfolder or a Markdown note in the sidebar. **Up** returns to the parent folder. **Refresh** reloads the folder listing and clears the preview. Canceling **Switch vault** keeps the current note open. **Close vault** releases the folder.

Kaleidos supports UTF-8 `.md` files up to 4 MiB. Linked folders and Windows reparse points are excluded. The app starts without a vault on each launch. Reopen the folder to see saved notes.

While a vault is open, Kaleidos checks the current folder and displayed note about every three seconds. The reading preview reloads changes automatically. If a file disappears or becomes unreadable, the last preview remains visible with a warning. While editing, an external change triggers a warning and leaves your draft intact.

## Follow note links

In the reading preview, select a relative link such as `[Ideas](../Ideas.md)` or a vault-root link such as `[Plan](/Notes/Plan.md)`. A bare wikilink like `[[Plan]]` searches the vault on demand and requires a unique match. Use `[[Notes/Plan|Project plan]]` to specify the folder and label. Heading fragments open the note without scrolling to the heading.

External links and draft preview links stay inactive. Images appear as descriptions and raw HTML is skipped.

## Edit Markdown

Choose **New note** in the current folder or open a note and choose **Edit**. Use **Preview** and **Source** to switch views. **Save** or **Ctrl+S** writes the draft. New names get a `.md` extension if needed. Save or cancel before navigating or closing the window. Drafts live in memory until saved.

If another program changes or deletes the note, **Save a copy** lets you keep your version under a new name. Refresh and reopen the original to see its latest contents. Kaleidos checks the original bytes immediately before replacing the file. A simultaneous external write between that check and replacement can still race.

Saving preserves the UTF-8 BOM and uses the first line ending throughout an edited file. New files require a filesystem with hard link support, such as NTFS. A crash can leave a sibling `.kaleidos-*.tmp` file. Check its contents for recoverable edits.
