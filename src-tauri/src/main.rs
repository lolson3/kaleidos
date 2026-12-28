#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    kaleidos::desktop()
        .invoke_handler(kaleidos::commands())
        .run(tauri::generate_context!())
        .expect("Failed to start Kaleidos");
}
