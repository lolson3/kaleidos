use crate::{
    gpu::Gpu,
    scene::{Camera, Hit},
};
use std::{cell::RefCell, num::NonZeroIsize, ptr::null_mut, time::Instant};
use tauri::{Manager, PhysicalSize};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{GetFocus, SetFocus},
            WindowsAndMessaging::*,
        },
    },
};

thread_local! { static HOST:RefCell<Option<Host>>=const{RefCell::new(None)}; }
struct Host {
    child: HWND,
    gpu: Option<Gpu>,
    panel: tauri::Webview,
    selected: Option<Hit>,
    size: (u32, u32),
    hidden: bool,
    frames: u32,
    metrics: String,
    input: String,
    error: String,
}

impl Host {
    fn draw(&mut self) -> Result<(), String> {
        let (w, h) = self.size;
        if self.hidden || w == 0 || h == 0 {
            return Ok(());
        }
        let gpu = self.gpu.as_mut().ok_or("No device. Recreate to retry.")?;
        gpu.draw(w, h, self.selected)?;
        self.frames += 1;
        Ok(())
    }

    fn resize(&mut self) -> Result<(), String> {
        let window = self.panel.window();
        let PhysicalSize { width, height } = window.inner_size().map_err(|e| e.to_string())?;
        if width == 0 || height == 0 || window.is_minimized().unwrap_or(false) {
            return Ok(());
        }
        let dpi = window.scale_factor().map_err(|e| e.to_string())?;
        let left = ((232. * dpi).round() as u32).min(width / 2);
        self.panel
            .set_size(PhysicalSize::new(
                if self.hidden { width } else { left },
                height,
            ))
            .map_err(|e| e.to_string())?;
        self.size = (width - left, height);
        // The child belongs to this UI thread and is positioned in physical client pixels.
        unsafe {
            if MoveWindow(
                self.child,
                left as i32,
                0,
                self.size.0 as i32,
                height as i32,
                1,
            ) == 0
            {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
        if self.gpu.is_some() {
            self.draw()?
        }
        Ok(())
    }

    fn reset(&mut self) -> Result<(), String> {
        self.gpu = None;
        let start = Instant::now();
        // No surface escapes Host. WM_DESTROY releases it before the HWND is invalid.
        self.gpu =
            Some(unsafe { Gpu::new(NonZeroIsize::new(self.child as isize).ok_or("Null child")?)? });
        self.error.clear();
        self.metrics = format!("Device startup {} ms", start.elapsed().as_millis());
        self.resize()
    }

    fn sample(&mut self) -> Result<(), String> {
        let mut times = Vec::new();
        for _ in 0..24 {
            let start = Instant::now();
            let frames = self.frames;
            self.draw()?;
            if self.frames == frames {
                return Err("Viewport suspended".into());
            }
            times.push(start.elapsed().as_secs_f64() * 1000.);
        }
        times.sort_by(f64::total_cmp);
        self.metrics = format!(
            "CPU → present (24)\np50 {:.2} ms · p95 {:.2} ms",
            times[11], times[22]
        );
        Ok(())
    }

    fn status(&self) -> String {
        let info = self
            .gpu
            .as_ref()
            .map(|g| g.info.as_str())
            .unwrap_or("GPU offline");
        format!(
            "{info}\n{} × {} · {} frames\n{}\nPick {:?} {}\n{}",
            self.size.0,
            self.size.1,
            self.frames,
            self.metrics,
            self.selected,
            self.input,
            self.error
        )
    }

    fn verify(&self) -> Result<(), String> {
        let panel = self.panel.size().map_err(|e| e.to_string())?;
        let window = self
            .panel
            .window()
            .inner_size()
            .map_err(|e| e.to_string())?;
        let mut rect = RECT::default();
        let valid = unsafe {
            GetClientRect(self.child, &mut rect) != 0 && IsWindowVisible(self.child) != 0
        };
        if !valid
            || (rect.right as u32, rect.bottom as u32) != self.size
            || panel.width + self.size.0 != window.width
            || panel.height != window.height
        {
            return Err(format!(
                "Bounds mismatch {panel:?} {:?} {window:?}",
                self.size
            ));
        }
        Ok(())
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Never unwind across Win32. Focus and resize can synchronously dispatch more messages.
    let _ = std::panic::catch_unwind(|| match msg {
        WM_DESTROY => HOST.with(|s| {
            s.borrow_mut().take();
            println!("Child destroyed, surface released")
        }),
        WM_LBUTTONDOWN => {
            let start = Instant::now();
            unsafe { SetFocus(hwnd) };
            HOST.with(|s| {
                let Ok(mut slot) = s.try_borrow_mut() else {
                    return;
                };
                if let Some(h) = slot.as_mut() {
                    let c = Camera::fit(h.size.0, h.size.1);
                    h.selected = c.pick(lp as i16 as f32, (lp >> 16) as i16 as f32);
                    if let Err(e) = h.draw() {
                        h.error = e
                    }
                    h.input = format!(
                        "dispatch → present {:.2} ms",
                        start.elapsed().as_secs_f64() * 1000.
                    );
                }
            });
        }
        WM_KEYDOWN if wp == 9 => HOST.with(|s| {
            if let Ok(slot) = s.try_borrow() {
                if let Some(h) = slot.as_ref() {
                    let _ = h.panel.set_focus();
                }
            }
        }),
        _ => {}
    });
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

pub fn install(panel: tauri::Webview) -> Result<(), Box<dyn std::error::Error>> {
    let parent = panel.window().hwnd()?.0;
    // One private window class and child for the lifetime of this probe.
    let child = unsafe {
        let class = WNDCLASSW {
            hInstance: GetModuleHandleW(null_mut()),
            lpfnWndProc: Some(procedure),
            lpszClassName: w!("KaleidosProbe"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        CreateWindowExW(
            0,
            class.lpszClassName,
            w!("GPU"),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            parent,
            null_mut(),
            class.hInstance,
            null_mut(),
        )
    };
    if child.is_null() {
        return Err(std::io::Error::last_os_error().into());
    }
    HOST.with(|s| {
        *s.borrow_mut() = Some(Host {
            child,
            panel,
            gpu: None,
            selected: None,
            size: (0, 0),
            hidden: false,
            frames: 0,
            metrics: String::new(),
            input: String::new(),
            error: String::new(),
        })
    });
    Ok(())
}

pub fn shutdown() {
    let host = HOST.with(|slot| slot.borrow_mut().take());
    if let Some(host) = host {
        let child = host.child;
        drop(host);
        // HWND remains valid until the surface and the last device reference are gone.
        unsafe {
            DestroyWindow(child);
        }
    }
}

pub fn resized() {
    HOST.with(|s| {
        if let Ok(mut slot) = s.try_borrow_mut() {
            if let Some(h) = slot.as_mut() {
                if let Err(e) = h.resize() {
                    h.error = e
                }
            }
        }
    });
}

pub fn command(app: &tauri::AppHandle, action: &str) -> Result<String, String> {
    let win = app.get_window("main").ok_or("Window closed")?;
    let err = |e: tauri::Error| e.to_string();
    match action {
        "narrow" => win
            .set_size(tauri::LogicalSize::new(620., 430.))
            .map_err(err)?,
        "wide" => win
            .set_size(tauri::LogicalSize::new(960., 640.))
            .map_err(err)?,
        "minimize" => win.minimize().map_err(err)?,
        "restore" => {
            if !win.is_minimized().map_err(err)? {
                return Err("Window did not minimize".into());
            }
            win.unminimize().map_err(err)?
        }
        "tab" => {
            let child = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.child))
                .ok_or("No viewport")?;
            unsafe {
                SendMessageW(child, WM_KEYDOWN, 9, 0);
            }
        }
        "dialog" => unsafe {
            MessageBoxW(
                win.hwnd().map_err(err)?.0,
                w!("Check modal coverage, then return to the graph."),
                w!("G0 · Focus test"),
                MB_OK,
            );
        },
        "pick" => {
            let (child, (w, h)) = HOST
                .with(|s| s.borrow().as_ref().map(|h| (h.child, h.size)))
                .ok_or("Missing child")?;
            unsafe {
                SendMessageW(
                    child,
                    WM_LBUTTONDOWN,
                    1,
                    (((h / 2) << 16) | (w / 2)) as isize,
                );
            }
            println!("Native focus {}", unsafe { GetFocus() == child });
        }
        _ => {}
    }
    HOST.with(|s| {
        let mut slot = s.borrow_mut();
        let h = slot.as_mut().ok_or("Host missing on UI thread")?;
        let result = match action {
            "init" => h.reset(),
            "reset" => {
                if let Some(gpu) = h.gpu.as_ref() {
                    gpu.simulate_loss();
                }
                h.reset()
            }
            "focus" if unsafe { GetFocus() == h.child } => Err("Tab did not return focus".into()),
            "suspended" if unsafe { IsWindowVisible(h.child) != 0 } => {
                Err("Viewport still visible".into())
            }
            "sample" => h.verify().and_then(|_| h.sample()),
            "check" => h.verify(),
            "capture" => {
                h.gpu.as_mut().ok_or("Missing GPU")?.capture = true;
                h.draw()
            }
            "hide" | "show" => {
                h.hidden = action == "hide";
                unsafe {
                    ShowWindow(h.child, if h.hidden { SW_HIDE } else { SW_SHOWNOACTIVATE });
                }
                h.resize()
            }
            "pick" if unsafe { GetFocus() != h.child } => Err("Missing native focus".into()),
            "pick" if h.selected != Some(Hit::Requires) => Err("Wrong edge pick".into()),
            _ => Ok(()),
        };
        if let Err(ref e) = result {
            h.error = e.clone()
        }
        result.map(|_| h.status())
    })
}
