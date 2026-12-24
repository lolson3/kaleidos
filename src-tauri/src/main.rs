#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod vault;

use std::sync::Mutex;
use tauri::State;
use vault::{Entry, Listing, Vault};

type Reply<T> = Result<T, &'static str>;
type Storage = Mutex<Vault>;

#[tauri::command]
fn app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

async fn access<T: Send + 'static>(
    app: tauri::AppHandle,
    action: impl FnOnce(&mut Vault) -> Reply<T> + Send + 'static,
) -> Reply<T> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Storage>();
        let mut vault = state.lock().map_err(|_| "Vault unavailable.")?;
        action(&mut vault)
    })
    .await
    .map_err(|_| "Vault operation interrupted.")?
}

#[tauri::command]
async fn open_vault(app: tauri::AppHandle, window: tauri::Window) -> Reply<Option<Listing>> {
    let selected = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Open vault")
        .pick_folder()
        .await;
    match selected {
        None => Ok(None),
        Some(folder) => access(app, move |vault| vault.open(folder.path()).map(Some)).await,
    }
}

#[tauri::command]
async fn list_folder(
    app: tauri::AppHandle,
    session: u32,
    folders: Vec<String>,
) -> Reply<Vec<Entry>> {
    access(app, move |vault| vault.list(session, &folders)).await
}

#[tauri::command]
async fn read_note(
    app: tauri::AppHandle,
    session: u32,
    folders: Vec<String>,
    name: String,
) -> Reply<String> {
    access(app, move |vault| vault.read(session, &folders, &name)).await
}

#[tauri::command]
async fn follow_link(
    app: tauri::AppHandle,
    session: u32,
    folders: Vec<String>,
    target: String,
    wiki: bool,
) -> Reply<vault::links::Destination> {
    access(app, move |vault| {
        vault.follow(session, &folders, &target, wiki)
    })
    .await
}

#[tauri::command]
async fn save_note(
    app: tauri::AppHandle,
    session: u32,
    folders: Vec<String>,
    name: String,
    original: Option<String>,
    text: String,
) -> Reply<()> {
    access(app, move |vault| {
        vault.save(session, &folders, &name, original.as_deref(), &text)
    })
    .await
}

#[tauri::command]
async fn link_index(
    state: State<'_, Storage>,
    session: u32,
    request: String,
) -> Reply<vault::index::Index> {
    let scan = state
        .lock()
        .map_err(|_| "Vault unavailable.")?
        .start_scan(session, request)?;
    tauri::async_runtime::spawn_blocking(move || scan.build())
        .await
        .map_err(|_| "Indexing interrupted.")?
}

#[tauri::command]
fn cancel_index(state: State<Storage>, request: String) -> Reply<()> {
    state
        .lock()
        .map_err(|_| "Vault unavailable.")?
        .cancel_scan(&request);
    Ok(())
}

#[tauri::command]
fn close_vault(state: State<Storage>) -> Reply<()> {
    state.lock().map_err(|_| "Vault unavailable.")?.close();
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(Storage::default())
        .invoke_handler(tauri::generate_handler![
            app_version,
            open_vault,
            list_folder,
            read_note,
            follow_link,
            save_note,
            link_index,
            cancel_index,
            close_vault
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start Kaleidos");
}
