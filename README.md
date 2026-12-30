# Kaleidos

Kaleidos is a local-first desktop workspace for persistent AI-assisted projects.

- [Project brief](docs/PROJECT.md) for product goals, requirements, and milestones.
- [Architecture](docs/architecture/ARCHITECTURE.md) for the target data model and how the current application can adopt it.
- [Development workflow](docs/development/CONTEXT.md) to start or resume a change.
- [Current work](docs/development/CONTEXT.md#current-work) for the active milestone and next action.
- [Windows spatial workspace](docs/guides/windows.md) for the native GPU graph and review tools.
- [Testing](docs/development/testing.md) for disposable examples and integration checks.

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
cargo test --locked --manifest-path src/native/Cargo.toml
npm.cmd run build:desktop
.\src\native\target\release\kaleidos.exe
```

The executable embeds both interfaces. Run it directly for editing, context inspection and history. See the [desktop guide](docs/guides/desktop.md).

## Build the Windows spatial workspace

The same build includes the native GPU graph. Run `.\src\native\workspace.cmd` or launch `kaleidos.exe --workspace`. Open a vault and choose **Graph**. This mode is read-only and saves placement preferences locally. Use the [Windows guide](docs/guides/windows.md) for smoke tests, the node lab and diagnostics.

For live development use `npm.cmd run tauri dev`. Running Vite alone omits the Rust host that supplies the version.
