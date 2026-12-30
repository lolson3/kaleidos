#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod spatial;

fn main() {
    let context = tauri::generate_context!();
    #[cfg(windows)]
    if std::env::args().any(|arg| {
        matches!(
            arg.as_str(),
            "--workspace"
                | "--probe"
                | "--node-lab"
                | "--node-captures"
                | "--list-adapters"
                | "--smoke"
        )
    }) {
        return spatial::run(context);
    }
    kaleidos::desktop()
        .invoke_handler(kaleidos::commands())
        .run(context)
        .expect("Failed to start Kaleidos");
}
