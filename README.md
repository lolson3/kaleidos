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
npm.cmd run tauri build -- --debug --no-bundle
.\src-tauri\target\debug\kaleidos.exe
```

The first build downloads dependencies. The executable embeds the UI. Expect “Kaleidos”, “No vault open” and the version from [Cargo.toml](src-tauri/Cargo.toml). Close the window and rerun the last command offline to verify restart.

For live development use `npm.cmd run tauri dev`. Running Vite alone omits the Rust host that supplies the version.
