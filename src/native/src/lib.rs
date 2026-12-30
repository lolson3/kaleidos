mod vault;

use std::sync::Mutex;
use tauri::State;
pub use vault::Listing;
use vault::{Entry, Vault};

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
        Some(folder) => open_directory(app, folder.path().to_owned())
            .await
            .map(Some),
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
    node_id: Option<uuid::Uuid>,
) -> Reply<vault::identity::Document> {
    access(app, move |vault| {
        vault.document(session, &folders, &name, node_id)
    })
    .await
}

#[tauri::command]
async fn follow_link(
    app: tauri::AppHandle,
    session: u32,
    folders: Vec<String>,
    target: String,
    wiki: bool,
    node_id: Option<uuid::Uuid>,
) -> Reply<vault::links::Destination> {
    access(app, move |vault| {
        if let Some(id) = node_id {
            let path = vault.resolve_node(session, id)?;
            let result = vault.follow(session, &[], &format!("/{path}"), false)?;
            if result.node_id != Some(id) {
                return Err("Node changed during navigation. Try again.");
            }
            return Ok(result);
        }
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
    node_id: Option<uuid::Uuid>,
) -> Reply<bool> {
    access(app, move |vault| {
        if let Some(id) = node_id {
            vault.check_node(session, &folders, &name, id)?;
            return vault.save_change(
                session,
                &folders,
                &name,
                original.as_deref(),
                &text,
                vault::Change {
                    expected_node: Some(id),
                    restored_from: None,
                },
            );
        }
        vault.save(session, &folders, &name, original.as_deref(), &text)
    })
    .await
}

#[tauri::command]
async fn list_history(
    app: tauri::AppHandle,
    session: u32,
    path: Option<String>,
) -> Reply<vault::history::Timeline> {
    access(app, move |vault| vault.timeline(session, path.as_deref())).await
}

#[tauri::command]
async fn read_revision(
    app: tauri::AppHandle,
    session: u32,
    id: String,
    pending: bool,
) -> Reply<vault::history::Detail> {
    access(app, move |vault| vault.revision(session, &id, pending)).await
}

#[tauri::command]
async fn restore_revision(
    app: tauri::AppHandle,
    session: u32,
    request: vault::history::Restore,
) -> Reply<bool> {
    access(app, move |vault| vault.restore(session, request)).await
}

#[tauri::command]
async fn preview_context(
    app: tauri::AppHandle,
    session: u32,
    selected: Vec<vault::context::Selection>,
    excluded: Vec<String>,
    budget: usize,
) -> Reply<vault::context::Preview> {
    access(app, move |vault| {
        vault.preview_selection(session, &selected, &excluded, budget)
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

#[tauri::command]
async fn change_relationship(
    app: tauri::AppHandle,
    session: u32,
    change: vault::relationships::Request,
) -> Reply<vault::relationships::Snapshot> {
    access(app, move |v| v.change_relationship(session, change)).await
}

#[tauri::command]
async fn node_card(
    app: tauri::AppHandle,
    session: u32,
    path: String,
    node_id: Option<uuid::Uuid>,
) -> Reply<vault::card::Card> {
    access(app, move |v| v.node_card(session, &path, node_id)).await
}

#[tauri::command]
async fn node_identity(
    app: tauri::AppHandle,
    session: u32,
    path: String,
    original: String,
    assignment: Option<vault::identity::Assignment>,
) -> Reply<vault::identity::Status> {
    access(app, move |v| {
        v.node_identity(session, &path, &original, assignment)
    })
    .await
}

/// Native hosts supply a directory selected outside the webview.
pub async fn open_directory(
    app: tauri::AppHandle,
    folder: std::path::PathBuf,
) -> Result<Listing, &'static str> {
    access(app, move |vault| vault.open(&folder)).await
}

pub fn desktop() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default().manage(Storage::default())
}

pub fn commands() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        app_version,
        open_vault,
        list_folder,
        read_note,
        follow_link,
        save_note,
        node_identity,
        node_card,
        change_relationship,
        list_history,
        read_revision,
        restore_revision,
        preview_context,
        link_index,
        cancel_index,
        close_vault
    ]
}
