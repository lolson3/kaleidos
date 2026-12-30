mod emphasis;
mod gpu;
mod host;
mod layout;
mod layout_worker;
mod motion;
mod node_lab;
mod placements;
mod recovery;
mod scene;
mod spatial_node;

#[tauri::command]
fn workspace() -> bool {
    !std::env::args().any(|arg| arg == "--probe")
}

// Only a native launch setting can supply the smoke fixture.
#[tauri::command]
async fn open_vault(app: tauri::AppHandle) -> Result<kaleidos::Listing, &'static str> {
    let path = std::env::var_os("KALEIDOS_FIXTURE")
        .ok_or("Set KALEIDOS_FIXTURE for the workspace smoke run")?;
    kaleidos::open_directory(app, path.into()).await
}

#[tauri::command]
async fn prepare_gpu(app: tauri::AppHandle) -> Result<(), String> {
    let start = std::time::Instant::now();
    let prepared = tauri::async_runtime::spawn_blocking(gpu::Prepared::new)
        .await
        .map_err(|e| e.to_string())?;
    println!(
        "GPU and font preparation (worker): {} ms",
        start.elapsed().as_millis()
    );
    app.run_on_main_thread(move || host::stage_gpu(prepared))
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn viewport(
    app: tauri::AppHandle,
    seq: u32,
    bounds: Option<[i32; 4]>,
    clear: bool,
    plane: Option<scene::Plane>,
) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let result = host::place(seq, bounds, clear, plane);
        if let Err(e) = &result {
            eprintln!("Placement failed: {e}")
        }
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e| e.to_string())?)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn smoke() -> bool {
    std::env::args().any(|arg| arg == "--smoke")
}

#[tauri::command]
async fn probe(app: tauri::AppHandle, action: String) -> Result<String, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        if smoke() && (action == "pass" || action == "fail") {
            host::shutdown();
            println!("Smoke: {action}");
            handle.exit(i32::from(action == "fail"));
            return;
        }
        let result = host::command(&handle, &action);
        if action != "inspect" && action != "status" && action != "recovery" {
            println!("{action}: {result:?}");
        }
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e| e.to_string())?)
        .await
        .map_err(|e| e.to_string())?
}

fn trial_commands() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![probe, smoke, workspace, viewport, prepare_gpu, open_vault]
}
pub fn run(mut context: tauri::Context<tauri::Wry>) {
    if std::env::args().any(|a| a == "--node-captures" || a == "--node-lab") {
        node_lab::run().expect("node lab");
        return;
    }
    if std::env::args().any(|arg| arg == "--list-adapters") {
        gpu::list_adapters();
        return;
    }
    // The GPU child needs a native parent instead of the default desktop webview.
    context.config_mut().app.windows.clear();
    context.config_mut().identifier = "app.kaleidos.spatialhost".into();
    let desktop = kaleidos::commands();
    let trial = trial_commands();
    let (pipeline, runner) = layout_worker::channel();
    let stop = pipeline.shutdown_handle();
    let app = kaleidos::desktop()
        .setup(move |app| {
            let window = tauri::Window::builder(app, "main")
                .title(if workspace() {
                    "Kaleidos | Spatial workspace (read-only)"
                } else {
                    "Kaleidos | Spatial host probe"
                })
                .inner_size(960., 640.)
                .min_inner_size(420., 360.)
                .build()?;
            let panel = window.add_child(
                tauri::webview::WebviewBuilder::new(
                    "panel",
                    tauri::WebviewUrl::App("index.html".into()),
                ),
                tauri::LogicalPosition::new(0., 0.),
                tauri::LogicalSize::new(if workspace() { 960. } else { 232. }, 640.),
            )?;
            host::install(panel, pipeline)?;
            if smoke() {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(65));
                    let exit = handle.clone();
                    let _ = handle.run_on_main_thread(move || {
                        eprintln!("Smoke timeout");
                        host::shutdown();
                        exit.exit(2);
                    });
                    // A native modal loop can prevent the UI task from running.
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    std::process::exit(2);
                });
            }
            window.on_window_event(|event| {
                if !workspace() && matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                    host::shutdown();
                }
                if matches!(
                    event,
                    tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
                ) {
                    host::resized()
                }
            });
            Ok(())
        })
        .invoke_handler(move |request| match request.message.command() {
            "probe" | "smoke" | "workspace" => trial(request),
            "viewport" | "prepare_gpu" if workspace() => trial(request),
            "open_vault" if workspace() && smoke() => trial(request),
            "app_version" | "open_vault" | "close_vault" | "list_folder" | "read_note"
            | "follow_link" | "link_index" | "cancel_index" | "node_card" | "list_history"
            | "read_revision" | "preview_context"
                if workspace() =>
            {
                desktop(request)
            }
            _ => {
                request
                    .resolver
                    .reject("Read-only spatial workspace. No changes were saved.");
                true
            }
        })
        .build(context)
        .expect("Tauri host failed");
    use tauri::Manager;
    let scratch = smoke().then(|| tempfile::tempdir().expect("Smoke preference directory"));
    let dir = match &scratch {
        Some(temp) => Some(temp.path().to_owned()),
        None => app.path().app_local_data_dir().ok(),
    };
    let handle = app.handle().clone();
    let worker = std::thread::Builder::new()
        .name("graph-layout".into())
        .spawn(move || {
            runner.run(dir, |result| {
                let _ = handle.run_on_main_thread(move || host::publish(result));
            });
        })
        .expect("Start graph worker");
    let code = app.run_return(|_, _| {});
    // Drain accepted placement changes after the UI loop has stopped.
    stop();
    worker.join().expect("Finish graph worker");
    drop(scratch);
    std::process::exit(code);
}
