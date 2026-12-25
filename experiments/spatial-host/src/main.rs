mod gpu;
mod host;
mod scene;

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
        if action != "status" {
            println!("{action}: {result:?}");
        }
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().map_err(|e| e.to_string())?)
        .await
        .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = tauri::Window::builder(app, "main")
                .title("Kaleidos | Spatial host probe")
                .inner_size(960., 640.)
                .min_inner_size(420., 360.)
                .build()?;
            let panel = window.add_child(
                tauri::webview::WebviewBuilder::new(
                    "panel",
                    tauri::WebviewUrl::App("index.html".into()),
                ),
                tauri::LogicalPosition::new(0., 0.),
                tauri::LogicalSize::new(232., 640.),
            )?;
            host::install(panel)?;
            if smoke() {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(45));
                    let exit = handle.clone();
                    let _ = handle.run_on_main_thread(move || {
                        eprintln!("Smoke timeout");
                        host::shutdown();
                        exit.exit(2);
                    });
                });
            }
            window.on_window_event(|event| {
                if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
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
        .invoke_handler(tauri::generate_handler![probe, smoke])
        .run(tauri::generate_context!())
        .expect("Tauri host failed");
}
