use crate::spatial::{
    gpu::{Frame, Gpu, Prepared},
    layout_worker::{Intent, Pipeline, Published},
    recovery::{Completion, Recovery},
    scene::{Camera, Plane, Rect, Scene},
};
use std::sync::Arc;
use std::{cell::RefCell, num::NonZeroIsize, ptr::null_mut, time::Instant};
use tauri::Emitter;
use tauri::{Manager, PhysicalSize};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::{ClientToScreen, InvalidateRect, ScreenToClient, ValidateRect},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, GetFocus, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent,
                TME_LEAVE, TRACKMOUSEEVENT,
            },
            WindowsAndMessaging::*,
        },
    },
};

thread_local! { static HOST:RefCell<Option<Host>>=const{RefCell::new(None)}; }
// Win32 mouse wParam button masks.
const MOUSE_LEAVE: u32 = 0x02a3;
const LEFT: usize = 0x01;
const RIGHT: usize = 0x02;
const MIDDLE: usize = 0x10;
const CONTROL: usize = 0x08;
struct Pan {
    button: usize,
    x: f32,
    y: f32,
}
struct Host {
    plane: Option<Arc<Plane>>,
    pipeline: Pipeline,
    pending: Option<u64>,
    bounds: Option<[i32; 4]>,
    layout_error: Option<String>,
    notice: String,
    moving: Option<usize>,
    path: Vec<String>,
    ancestors: Vec<(Option<Camera>, Option<String>)>,
    child: HWND,
    origin: (i32, i32),
    seq: u32,
    gpu: Option<Gpu>,
    prepared: Option<Prepared>,
    recovery: Recovery,
    missing: Option<wgpu::AdapterInfo>,
    panel: tauri::Webview,
    selected: Option<usize>,
    scene: Scene,
    camera: Option<Camera>,
    drag: Option<Pan>,
    orbit_center: ([f32; 2], f32),
    motion: crate::spatial::motion::Motion,
    hover_focus: bool,
    wheel: i32,
    size: (u32, u32),
    hidden: bool,
    frames: u32,
    metrics: String,
    input: String,
    error: String,
}

// Prepared resources have never touched an HWND. Dropping a cancelled
// device can stall the driver, so keep disposal off the window thread.
fn discard(prepared: Result<Prepared, String>) {
    tauri::async_runtime::spawn_blocking(move || drop(prepared));
}

impl Host {
    fn destination(&self, i: usize, dx: f32, dy: f32) -> Option<Rect> {
        let Rect(x, y, w, h) = self.scene.cards[i];
        let r = Rect(x + dx, y + dy, w, h);
        (!self.scene.layout[&self.scene.ids[i]].pinned
            && !self.scene.cards.iter().enumerate().any(|(j, b)| {
                i != j
                    && self.scene.z(i) == self.scene.z(j)
                    && r.overlaps(*b, self.scene.hints.gap())
            }))
        .then_some(r)
    }
    fn arrange(&mut self, movement: Option<(usize, f32, f32)>) {
        let Some(plane) = &self.plane else { return };
        if plane.key != self.scene.key || plane.session != self.scene.session {
            return;
        }
        let intent = if let Some((i, dx, dy)) = movement {
            let Some(id) = self.scene.ids.get(i).cloned() else {
                return;
            };
            self.camera = Some(self.camera());
            if dx == 0. && dy == 0. {
                Intent::TogglePin(id)
            } else {
                Intent::Move(id, dx, dy)
            }
        } else {
            self.camera = None;
            Intent::Reflow
        };
        match self.pipeline.request(plane.clone(), intent) {
            Ok(generation) => self.pending = Some(generation),
            Err(error) => self.notice = error,
        }
    }
    fn cancel_move(&mut self) {
        if self.moving.take().is_some() {
            self.scene.drop_target = None;
            self.drag = None;
            unsafe { ReleaseCapture() };
        }
    }
    fn stop_pan(&mut self) {
        self.motion = Default::default();
    }
    fn request_pan_frame(&mut self) {
        if unsafe { InvalidateRect(self.child, std::ptr::null(), 0) } == 0 {
            self.stop_pan();
        }
    }
    fn pan_frame(&mut self) {
        if self.hidden || unsafe { GetFocus() } != self.child {
            self.stop_pan();
            return;
        }
        let Some([dx, dy]) = self.motion.tick() else {
            self.stop_pan();
            return;
        };
        let mut c = self.camera();
        c.x += dx;
        c.y += dy;
        self.scene.hovered = None;
        self.camera = Some(c);
        let before = self.frames;
        self.repaint();
        // FIFO presentation paces the next frame. Yield to pending input
        // and never spin when presentation fails or the window is hidden.
        if self.frames != before {
            self.request_pan_frame();
        } else {
            self.stop_pan();
        }
    }
    fn pivot(&self) -> ([f32; 2], f32) {
        if let Some(i) = self.selected.filter(|i| *i < self.scene.cards.len()) {
            return (self.scene.cards[i].center(), self.scene.z(i));
        }
        let c = self.camera();
        let center = if c.angles.1.abs() < 5. {
            [
                self.scene.origin[0] + self.scene.extent.0 * 0.5,
                self.scene.origin[1] + self.scene.extent.1 * 0.5,
            ]
        } else {
            c.plane_delta(self.size.0 as f32 / 2. - c.x, self.size.1 as f32 / 2. - c.y)
        };
        (center, 0.)
    }
    fn camera(&self) -> Camera {
        self.camera.unwrap_or_else(|| self.scene.fit(self.size))
    }
    fn zoom(&mut self, x: f32, y: f32, factor: f32) {
        let mut c = self.camera();
        c.zoom(x, y, factor);
        self.camera = Some(c);
    }
    fn repaint(&mut self) {
        if let Err(e) = self.draw() {
            self.error = e;
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        if self.hidden || self.size.0 == 0 || self.size.1 == 0 {
            return Ok(());
        }
        if self.missing.is_some() {
            return self.start_recovery();
        }
        let camera = self.camera();
        let gpu = self.gpu.as_mut().ok_or("No device. Recreate to retry.")?;
        match gpu.draw(self.size.0, self.size.1, self.selected, &self.scene, camera)? {
            Frame::Presented => {
                self.frames += 1;
                self.error.clear();
                Ok(())
            }
            Frame::Reconfigure => self.retry_frame(),
            Frame::Recreate => {
                self.missing = Some(gpu.adapter_info.clone());
                self.gpu = None;
                self.start_recovery()
            }
        }
    }

    // Never recurse into another retry when the replacement frame fails.
    fn retry_frame(&mut self) -> Result<(), String> {
        let camera = self.camera();
        let frame = self.gpu.as_mut().ok_or("Missing replacement")?.draw(
            self.size.0,
            self.size.1,
            self.selected,
            &self.scene,
            camera,
        )?;
        if frame != Frame::Presented {
            return Err(format!("Presentation failed after retry: {frame:?}"));
        }
        self.frames += 1;
        self.error.clear();
        Ok(())
    }

    fn start_recovery(&mut self) -> Result<(), String> {
        if self.recovery == Recovery::Failed {
            return Err(self.error.clone());
        }
        if !self.recovery.request() {
            return Ok(());
        }
        let adapter = self.missing.as_ref().expect("lost adapter").clone();
        let app = self.panel.app_handle().clone();
        let start = Instant::now();
        self.metrics = "Recovering device".into();
        tauri::async_runtime::spawn(async move {
            let prepared =
                tauri::async_runtime::spawn_blocking(move || Prepared::replacement(&adapter))
                    .await
                    .map_err(|e| e.to_string())
                    .and_then(|r| r);
            let _ = app.run_on_main_thread(move || {
                HOST.with(|slot| {
                    let mut slot = slot.borrow_mut();
                    let Some(host) = slot.as_mut() else {
                        discard(prepared);
                        return;
                    };
                    let worker = start.elapsed();
                    let ui = Instant::now();
                    let action = host.recovery.complete(!host.hidden);
                    if let Err(error) = host.finish_recovery(action, prepared) {
                        host.recovery = Recovery::Failed;
                        host.metrics = "Recovery failed".into();
                        host.error = error;
                        eprintln!("Recovery failed: {}", host.error);
                    }
                    println!(
                        "Recovery {action:?}: worker and dispatch {} ms, UI {} ms, frames {}",
                        worker.as_millis(),
                        ui.elapsed().as_millis(),
                        host.frames
                    );
                })
            });
        });
        Ok(())
    }

    fn finish_recovery(
        &mut self,
        action: Completion,
        prepared: Result<Prepared, String>,
    ) -> Result<(), String> {
        match action {
            Completion::Discard => {
                discard(prepared);
                self.metrics = "Suspended".into();
                Ok(())
            }
            Completion::StartFresh => {
                discard(prepared);
                self.start_recovery()
            }
            Completion::Bind => {
                self.prepared = Some(prepared?);
                self.create_device()?;
                self.retry_frame()?;
                self.missing = None;
                Ok(())
            }
        }
    }

    fn resize(&mut self) -> Result<(), String> {
        let window = self.panel.window();
        let PhysicalSize { width, height } = window.inner_size().map_err(|e| e.to_string())?;
        if width == 0 || height == 0 || window.is_minimized().unwrap_or(false) {
            return Ok(());
        }
        if crate::spatial::workspace() {
            self.panel
                .set_size(PhysicalSize::new(width, height))
                .map_err(|e| e.to_string())?;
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
        if self.gpu.is_some() || self.missing.is_some() {
            self.draw()?
        }
        Ok(())
    }

    fn create_device(&mut self) -> Result<(), String> {
        self.gpu = None;
        let start = Instant::now();
        // No surface escapes Host. WM_DESTROY releases it before the HWND is invalid.
        self.gpu = Some(unsafe {
            Gpu::new(
                NonZeroIsize::new(self.child as isize).ok_or("Null child")?,
                match self.prepared.take() {
                    Some(p) => p,
                    None if self.missing.is_some() => {
                        return Err("Missing recovery resources".into())
                    }
                    None => Prepared::new(),
                },
                self.missing.is_some(),
            )?
        });
        self.error.clear();
        self.metrics = format!("UI setup {} ms", start.elapsed().as_millis());
        Ok(())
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
        if crate::spatial::workspace() {
            let mut origin = POINT::default();
            if crate::spatial::smoke() {
                for (i, card) in self.scene.cards.iter().enumerate() {
                    if self.scene.cards[i + 1..].iter().enumerate().any(|(k, r)| {
                        self.scene.z(i) == self.scene.z(i + 1 + k)
                            && card.overlaps(*r, self.scene.hints.gap() - 0.1)
                    }) {
                        return Err(format!("Placement clearance failed at {i}"));
                    }
                    for route in &self.scene.routes {
                        if route
                            .ends
                            .iter()
                            .all(|&j| self.scene.z(j) == self.scene.z(i))
                            && !route.ends.contains(&i)
                            && route.points.windows(2).any(|p| card.blocks(p[0], p[1], 5.))
                        {
                            return Err(format!("Route crosses unrelated card {i}"));
                        }
                    }
                }
            }
            let parent = self.panel.window().hwnd().map_err(|e| e.to_string())?.0;
            let topmost = unsafe {
                windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.child, &mut origin);
                windows_sys::Win32::Graphics::Gdi::ScreenToClient(parent, &mut origin);
                let center = POINT {
                    x: origin.x + rect.right / 2,
                    y: origin.y + rect.bottom / 2,
                };
                ChildWindowFromPointEx(parent, center, CWP_SKIPINVISIBLE) == self.child
            };
            println!(
                "Native bounds {origin_x},{origin_y},{w},{h}",
                origin_x = origin.x,
                origin_y = origin.y,
                w = rect.right,
                h = rect.bottom
            );
            return if valid
                && topmost
                && (origin.x, origin.y) == self.origin
                && (rect.right as u32, rect.bottom as u32) == self.size
                && panel == window
            {
                Ok(())
            } else {
                Err(format!("Hit region mismatch: top={topmost}, origin={:?}, panel={panel:?}, window={window:?}",(origin.x,origin.y)))
            };
        }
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

// Only the smoke run arms this timer, on the probe's own GPU child. The
// nested MessageBox loop dispatches it while the parent is disabled.
const DIALOG_TIMER: usize = 44;
thread_local! { static DIALOG_CHECK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

fn test_dialog(child: HWND) {
    unsafe {
        let owner = GetParent(child);
        let popup = windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow();
        if popup.is_null() || popup == owner || GetWindow(popup, GW_OWNER) != owner {
            return;
        }
        let mut name = [0u16; 64];
        let len = GetWindowTextW(popup, name.as_mut_ptr(), name.len() as i32);
        if IsWindowVisible(popup) == 0
            || String::from_utf16_lossy(&name[..len as usize]) != "G0 modal probe"
        {
            return;
        }
        let focused = GetFocus();
        DIALOG_CHECK.set(
            windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(owner) == 0
                && (focused == popup || IsChild(popup, focused) != 0),
        );
        // End only this test's own modal loop, even if the default button is unavailable.
        EndDialog(popup, IDOK as isize);
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Never unwind across Win32. Focus and resize can synchronously dispatch more messages.
    let _ = std::panic::catch_unwind(|| match msg {
        WM_TIMER if wp == DIALOG_TIMER && crate::spatial::smoke() => test_dialog(hwnd),
        WM_DESTROY => HOST.with(|s| {
            s.borrow_mut().take();
            println!("Child destroyed, surface released")
        }),
        WM_MOUSEWHEEL => HOST.with(|s| {
            let mut pt = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            unsafe { ScreenToClient(hwnd, &mut pt) };
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    h.cancel_move();
                    if wp & 0x04 != 0 {
                        h.wheel -= (wp >> 16) as i16 as i32;
                        let steps = h.wheel / 120;
                        h.wheel %= 120;
                        if steps != 0 {
                            if let Some(scope) = h.path.first() {
                                if let Err(e) = h.panel.emit("graph-layer-step", (scope, steps)) {
                                    h.error = e.to_string();
                                }
                            }
                        }
                        return;
                    }
                    h.wheel = 0;
                    h.zoom(
                        pt.x as f32,
                        pt.y as f32,
                        1.18_f32.powf((wp >> 16) as i16 as f32 / 120.),
                    );
                    h.repaint();
                }
            }
        }),
        WM_MOUSEMOVE if wp & (LEFT | MIDDLE | RIGHT) != 0 => HOST.with(|s| {
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    if let Some(&Pan { button, x, y }) =
                        h.drag.as_ref().filter(|p| wp & p.button != 0)
                    {
                        let (a, b) = (lp as i16 as f32, (lp >> 16) as i16 as f32);
                        let mut c = h.camera();
                        if button == RIGHT {
                            c.orbit(h.orbit_center, a - x, b - y);
                            h.camera = Some(c);
                            h.drag = Some(Pan { button, x: a, y: b });
                            h.repaint();
                            return;
                        }
                        if let Some(i) = h.moving {
                            let [dx, dy] = c.plane_delta(a - x, b - y);
                            h.scene.drop_target = h.destination(i, dx, dy);
                            h.scene.drop_z = h.scene.z(i);
                            h.repaint();
                            return;
                        }
                        if h.scene.marquee.is_some() {
                            h.scene.marquee = Some(Rect::between(c.world(x, y), c.world(a, b)));
                            h.repaint();
                            return;
                        }
                        c.x += a - x;
                        c.y += b - y;
                        h.camera = Some(c);
                        h.drag = Some(Pan { button, x: a, y: b });
                        h.repaint();
                    }
                }
            }
        }),
        WM_MOUSEMOVE | MOUSE_LEAVE => HOST.with(|s| {
            if msg == MOUSE_LEAVE {
                let panel = s.try_borrow_mut().ok().and_then(|mut slot| {
                    let h = slot.as_mut()?;
                    if !std::mem::take(&mut h.hover_focus) {
                        return None;
                    }
                    h.stop_pan();
                    (unsafe { GetFocus() } == hwnd).then(|| h.panel.clone())
                });
                if let Some(panel) = panel {
                    let _ = panel.set_focus();
                }
            }
            let Ok(mut slot) = s.try_borrow_mut() else {
                return;
            };
            let Some(h) = slot.as_mut() else {
                return;
            };
            if h.drag.is_some() || h.scene.content.is_empty() || h.hidden {
                return;
            }
            let hit = if msg == MOUSE_LEAVE {
                None
            } else {
                h.scene
                    .pick(h.camera(), lp as i16 as f32, (lp >> 16) as i16 as f32)
                    .filter(|i| *i < h.scene.cards.len())
            };
            if h.scene.hovered != hit {
                if hit.is_some() {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe { TrackMouseEvent(&mut track) };
                }
                h.scene.hovered = hit;
                h.repaint();
            }
        }),
        WM_LBUTTONUP | WM_MBUTTONUP | WM_RBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE => {
            let ended = HOST.with(|s| {
                let Ok(mut slot) = s.try_borrow_mut() else {
                    return false;
                };
                let Some(h) = slot.as_mut() else { return false };
                let ended = h.drag.take_if(|p| match msg {
                    WM_LBUTTONUP => p.button == LEFT,
                    WM_MBUTTONUP => p.button == MIDDLE,
                    WM_RBUTTONUP => p.button == RIGHT,
                    _ => true,
                });
                if let Some(start) = &ended {
                    if let Some(i) = h.moving.take() {
                        h.scene.drop_target = None;
                        if msg == WM_LBUTTONUP {
                            let dx = lp as i16 as f32 - start.x;
                            let dy = (lp >> 16) as i16 as f32 - start.y;
                            h.selected = Some(i);
                            if dx.hypot(dy) > 4. {
                                let [u, v] = h.camera().plane_delta(dx, dy);
                                if u.hypot(v) > 0.001 {
                                    h.arrange(Some((i, u, v)));
                                }
                            }
                        }
                        h.repaint();
                    }
                    if h.scene.marquee.take().is_some() {
                        if msg == WM_LBUTTONUP {
                            let c = h.camera();
                            let end = c.world(lp as i16 as f32, (lp >> 16) as i16 as f32);
                            h.scene
                                .include(c, Rect::between(c.world(start.x, start.y), end));
                        }
                        h.repaint();
                    }
                }
                ended.is_some()
            });
            if ended && msg != WM_CAPTURECHANGED {
                unsafe { ReleaseCapture() };
            }
        }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN => {
            let start = Instant::now();
            if msg == WM_LBUTTONDOWN {
                unsafe { SetFocus(hwnd) };
            }
            HOST.with(|s| {
                let Ok(mut slot) = s.try_borrow_mut() else {
                    return;
                };
                if let Some(h) = slot.as_mut() {
                    if msg == WM_LBUTTONDOWN {
                        h.hover_focus = false;
                    }
                    if h.drag
                        .as_ref()
                        .is_some_and(|p| p.button == MIDDLE && wp & MIDDLE != 0)
                    {
                        return;
                    }
                    let (x, y) = (lp as i16 as f32, (lp >> 16) as i16 as f32);
                    h.cancel_move();
                    if msg == WM_RBUTTONDOWN && h.scene.content.is_empty() {
                        return;
                    }
                    h.scene.hovered = None;
                    if msg == WM_RBUTTONDOWN {
                        h.orbit_center = h.pivot();
                    }
                    if msg == WM_MBUTTONDOWN || msg == WM_RBUTTONDOWN {
                        h.scene.marquee = None;
                        unsafe { SetCapture(hwnd) };
                        h.drag = Some(Pan {
                            button: if msg == WM_RBUTTONDOWN { RIGHT } else { MIDDLE },
                            x,
                            y,
                        });
                        return;
                    }
                    if h.drag.take().is_some() {
                        h.scene.marquee = None;
                        unsafe { ReleaseCapture() };
                    }
                    if let Some(hit) = h.scene.pick_with_focus(h.camera(), x, y, h.selected) {
                        if wp & CONTROL == 0 && hit < h.scene.ids.len() {
                            // Defer inspection until release: the inspector can resize the viewport.
                            unsafe { SetCapture(hwnd) };
                            h.drag = Some(Pan { button: LEFT, x, y });
                            h.moving = Some(hit);
                        } else {
                            h.selected = Some(hit);
                            if wp & CONTROL != 0 {
                                h.scene.toggle(hit);
                            }
                        }
                    } else {
                        if wp & CONTROL != 0 {
                            let start = h.camera().world(x, y);
                            h.scene.marquee = Some(Rect::between(start, start));
                        }
                        unsafe { SetCapture(hwnd) };
                        h.drag = Some(Pan { button: LEFT, x, y });
                    }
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
        WM_KEYDOWN if (0x31..=0x33).contains(&wp) => HOST.with(|s| {
            let Ok(mut slot) = s.try_borrow_mut() else {
                return;
            };
            let Some(h) = slot.as_mut() else {
                return;
            };
            if h.scene.content.is_empty() {
                return;
            }
            h.cancel_move();
            let mut c = h.camera();
            let angles = match wp {
                0x31 => (0., 90.),
                0x32 => (27., 39.),
                _ => (0., 0.),
            };
            c.look_at(h.pivot(), angles);
            h.camera = Some(c);
            h.repaint();
        }),
        WM_KEYDOWN | WM_KEYUP if matches!(wp, 0x57 | 0x41 | 0x53 | 0x44) => HOST.with(|s| {
            let Ok(mut slot) = s.try_borrow_mut() else {
                return;
            };
            let Some(h) = slot.as_mut() else {
                return;
            };
            if h.hidden
                || unsafe { GetFocus() } != hwnd
                || (msg == WM_KEYDOWN
                    && unsafe { GetAsyncKeyState(0x11) < 0 || GetAsyncKeyState(0x12) < 0 })
            {
                return;
            }
            if h.motion.set(wp, msg == WM_KEYDOWN) {
                h.cancel_move();
                h.request_pan_frame();
            }
        }),
        WM_PAINT => HOST.with(|s| {
            unsafe {
                ValidateRect(hwnd, std::ptr::null());
            }
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    h.pan_frame();
                }
            }
        }),
        WM_KILLFOCUS => HOST.with(|s| {
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    h.hover_focus = false;
                    h.stop_pan();
                }
            }
        }),
        WM_KEYDOWN if matches!(wp, 0x46 | 0xbb | 0x6b | 0xbd | 0x6d) => HOST.with(|s| {
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    h.cancel_move();
                    if wp == 0x46 {
                        h.stop_pan();
                        h.camera = None;
                    } else {
                        h.zoom(
                            h.size.0 as f32 / 2.,
                            h.size.1 as f32 / 2.,
                            if matches!(wp, 0xbb | 0x6b) { 1.25 } else { 0.8 },
                        );
                    }
                    h.repaint();
                }
            }
        }),
        WM_KEYDOWN if wp == 0x1b => HOST.with(|s| {
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    h.cancel_move();
                    h.repaint();
                }
            }
        }),
        WM_KEYDOWN if wp == 0x20 && lp & (1 << 30) == 0 => HOST.with(|s| {
            if let Ok(mut slot) = s.try_borrow_mut() {
                if let Some(h) = slot.as_mut() {
                    if let Some(index) = h.selected {
                        h.scene.toggle(index);
                        h.repaint();
                    }
                }
            }
        }),
        WM_KEYDOWN if matches!(wp, 0x26 | 0x28) => HOST.with(|s| {
            let Ok(mut slot) = s.try_borrow_mut() else {
                return;
            };
            if let Some(h) = slot.as_mut() {
                let last = h.scene.count().saturating_sub(1);
                h.selected = Some(match (wp, h.selected) {
                    (_, None) => 0,
                    (0x26, Some(i)) => i.saturating_sub(1),
                    (_, Some(i)) => (i + 1).min(last),
                });
                if let Err(e) = h.draw() {
                    h.error = e;
                }
            }
        }),
        WM_KEYDOWN if wp == 9 => HOST.with(|s| {
            if let Ok(slot) = s.try_borrow() {
                if let Some(h) = slot.as_ref() {
                    let _ = h.panel.set_focus();
                }
            }
        }),
        _ => {}
    });
    if msg == WM_PAINT {
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

pub fn install(
    panel: tauri::Webview,
    pipeline: Pipeline,
) -> Result<(), Box<dyn std::error::Error>> {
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
            WS_CHILD
                | WS_CLIPSIBLINGS
                | if crate::spatial::workspace() {
                    0
                } else {
                    WS_VISIBLE
                },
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
            origin: (0, 0),
            seq: 0,
            panel,
            gpu: None,
            prepared: None,
            recovery: Recovery::Idle,
            missing: None,
            selected: None,
            scene: Scene::sample(),
            plane: None,
            pipeline,
            pending: None,
            bounds: None,
            layout_error: None,
            notice: String::new(),
            moving: None,
            camera: None,
            path: Vec::new(),
            ancestors: Vec::new(),
            drag: None,
            orbit_center: ([0.; 2], 0.),
            motion: Default::default(),
            hover_focus: false,
            wheel: 0,
            size: (0, 0),
            hidden: crate::spatial::workspace(),
            frames: 0,
            metrics: String::new(),
            input: String::new(),
            error: String::new(),
        })
    });
    Ok(())
}

pub fn stage_gpu(prepared: crate::spatial::gpu::Prepared) {
    HOST.with(|slot| {
        if let Some(host) = slot.borrow_mut().as_mut() {
            host.prepared = Some(prepared);
        }
    })
}

// Commands can arrive out of order when switching tabs or waiting for device creation.
pub fn place(
    seq: u32,
    bounds: Option<[i32; 4]>,
    clear: bool,
    plane: Option<Plane>,
) -> Result<(), String> {
    HOST.with(|s| {
        let mut slot = s.borrow_mut();
        let h = slot.as_mut().ok_or("Missing host")?;
        if seq <= h.seq {
            return Ok(());
        }
        h.seq = seq;
        if clear
            || bounds != Some([h.origin.0, h.origin.1, h.size.0 as i32, h.size.1 as i32])
            || plane.as_ref().is_some_and(|p| p.key != h.scene.key)
        {
            h.cancel_move();
        }
        if clear {
            h.stop_pan();
            h.wheel = 0;
            h.pipeline.clear();
            h.pending = None;
            h.layout_error = None;
            h.notice.clear();
            h.plane = None;
            h.path.clear();
            h.ancestors.clear();
            h.selected = None;
            h.camera = None;
            h.scene = Scene::default();
            if let Some(gpu) = &mut h.gpu {
                gpu.clear_vault();
            }
        }
        h.bounds = bounds;
        if let Some(plane) = plane.filter(|p| {
            h.plane
                .as_ref()
                .is_none_or(|prev| prev.key != p.key || prev.session != p.session)
        }) {
            let plane = Arc::new(plane);
            h.pending = Some(h.pipeline.request(plane.clone(), Intent::Display)?);
            h.plane = Some(plane);
            h.layout_error = None;
        }
        let switching = h
            .plane
            .as_ref()
            .is_some_and(|p| p.key != h.scene.key || p.session != h.scene.session);
        apply_bounds(h, if switching { None } else { bounds })
    })
}

pub fn publish(result: Published) {
    HOST.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(h) = slot.as_mut() else { return };
        let Published {
            generation,
            plane,
            mut scene,
            notice,
        } = result;
        if h.pending != Some(generation)
            || !h.plane.as_ref().is_some_and(|p| Arc::ptr_eq(p, &plane))
        {
            return;
        }
        h.pending = None;
        let same_view = scene.key == h.scene.key && scene.session == h.scene.session;
        h.cancel_move();
        if !same_view {
            let mut selected = h.selected.and_then(|i| h.scene.ids.get(i)).cloned();
            if plane.path != h.path {
                // Back can skip several plane steps inside the group being left.
                if plane.path.starts_with(&h.path) {
                    if !h.path.is_empty() {
                        h.ancestors.push((h.camera, selected.take()));
                    }
                    h.ancestors
                        .resize(plane.path.len().saturating_sub(1), Default::default());
                    h.camera = None;
                } else if !plane.path.is_empty() && h.path.starts_with(&plane.path) {
                    h.ancestors.truncate(plane.path.len());
                    (h.camera, selected) = h.ancestors.pop().unwrap_or_default();
                } else {
                    h.ancestors.clear();
                    h.camera = None;
                    selected = None;
                }
                h.path.clone_from(&plane.path);
            }
            h.selected = selected.and_then(|id| scene.ids.iter().position(|x| x == &id));
        }
        if scene.session == h.scene.session {
            scene.selection = std::mem::take(&mut h.scene.selection);
        }
        h.notice = notice;
        h.scene = scene;
        if let Some(gpu) = &mut h.gpu {
            gpu.invalidate();
        }
        if let Err(error) = apply_bounds(h, h.bounds) {
            h.layout_error = Some(error);
        }
    });
}

fn apply_bounds(h: &mut Host, bounds: Option<[i32; 4]>) -> Result<(), String> {
    // A later resize can repair bounds rejected when a solve completed.
    h.layout_error = None;
    let Some([x, y, w, height]) = bounds else {
        h.stop_pan();
        h.hidden = true;
        h.recovery.hide();
        unsafe {
            ShowWindow(h.child, SW_HIDE);
        }
        return Ok(());
    };
    let size = h.panel.window().inner_size().map_err(|e| e.to_string())?;
    if x < 0
        || y < 0
        || w < 1
        || height < 1
        || x.saturating_add(w) > size.width as i32
        || y.saturating_add(height) > size.height as i32
    {
        h.stop_pan();
        h.hidden = true;
        h.recovery.hide();
        unsafe {
            ShowWindow(h.child, SW_HIDE);
        }
        return Err("Stale viewport bounds".into());
    }
    h.origin = (x, y);
    h.size = (w as u32, height as u32);
    if h.gpu.is_none() && h.missing.is_none() {
        h.create_device()?
    }
    unsafe {
        if SetWindowPos(
            h.child,
            HWND_TOP,
            x,
            y,
            w,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        ) == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    h.hidden = false;
    if let Err(e) = h.draw() {
        if h.recovery == Recovery::Failed {
            return Err(e);
        }
        h.stop_pan();
        h.hidden = true;
        h.recovery.hide();
        unsafe {
            ShowWindow(h.child, SW_HIDE);
        }
        return Err(e);
    }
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

// SetFocus can synchronously dispatch messages. Release the Host borrow first.
fn focus_pan(key: usize, test_point: Option<POINT>) -> bool {
    let Some(child) = HOST.with(|s| {
        s.borrow()
            .as_ref()
            .filter(|h| !h.hidden && !h.scene.content.is_empty())
            .map(|h| h.child)
    }) else {
        return false;
    };
    unsafe {
        // Smoke supplies a screen point in the test window, independent
        // of which application owns the real desktop pointer.
        let mut point = test_point.unwrap_or_default();
        if test_point.is_none()
            && (GetForegroundWindow() != GetAncestor(child, GA_ROOT)
                || GetCursorPos(&mut point) == 0
                || WindowFromPoint(point) != child)
        {
            return false;
        }
        let mut bounds = RECT::default();
        if IsWindowVisible(child) == 0
            || GetWindowRect(child, &mut bounds) == 0
            || point.x < bounds.left
            || point.x >= bounds.right
            || point.y < bounds.top
            || point.y >= bounds.bottom
        {
            return false;
        }
        let temporary = GetFocus() != child;
        if temporary && test_point.is_none() {
            // Request leave even over empty graph space, where no node is hovered.
            let mut track = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: child,
                dwHoverTime: 0,
            };
            if TrackMouseEvent(&mut track) == 0 {
                return false;
            }
        }
        SetFocus(child);
        if GetFocus() != child {
            return false;
        }
        if temporary {
            HOST.with(|s| {
                if let Some(h) = s.borrow_mut().as_mut() {
                    h.hover_focus = true;
                }
            });
        }
        if test_point.is_some() || GetAsyncKeyState(key as i32) < 0 {
            SendMessageW(child, WM_KEYDOWN, key, 0);
        } else {
            HOST.with(|s| {
                if let Some(h) = s.borrow_mut().as_mut() {
                    if h.motion.tap(key) {
                        h.request_pan_frame();
                    }
                }
            });
        }
    }
    true
}

pub fn command(app: &tauri::AppHandle, action: &str) -> Result<String, String> {
    let win = app.get_window("main").ok_or("Window closed")?;
    let err = |e: tauri::Error| e.to_string();
    match action {
        "pan-A" | "pan-D" | "pan-W" | "pan-S" => {
            return Ok(focus_pan(action.as_bytes()[4] as usize, None).to_string());
        }
        "monitor" if crate::spatial::smoke() => {
            let old = win.scale_factor().map_err(err)?;
            let monitors = win.available_monitors().map_err(err)?;
            println!(
                "Current scale {old}, monitor scales {:?}",
                monitors
                    .iter()
                    .map(|m| m.scale_factor())
                    .collect::<Vec<_>>()
            );
            let current = win
                .current_monitor()
                .map_err(err)?
                .ok_or("No current monitor")?;
            if let Some(other) = monitors
                .iter()
                .find(|m| m.scale_factor() != old)
                .or_else(|| monitors.iter().find(|m| m.position() != current.position()))
            {
                let p = other.work_area().position;
                win.set_position(tauri::PhysicalPosition::new(p.x + 12, p.y + 12))
                    .map_err(err)?;
                return Ok(format!(
                    "{},{},{}",
                    other.scale_factor(),
                    other.position().x,
                    other.position().y
                ));
            }
            return Ok("skip".into());
        }
        "location" if crate::spatial::smoke() => {
            let m = win.current_monitor().map_err(err)?.ok_or("No monitor")?;
            return Ok(format!(
                "{},{},{}",
                m.scale_factor(),
                m.position().x,
                m.position().y
            ));
        }
        "minimum" if crate::spatial::smoke() => win
            .set_size(tauri::LogicalSize::new(420., 360.))
            .map_err(err)?,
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
        "keyboard" | "up" | "down" | "space" => {
            let child = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.child))
                .ok_or("Missing child")?;
            unsafe {
                if IsWindowVisible(child) == 0 {
                    return Err("Viewport is hidden".into());
                }
                if action == "keyboard" {
                    SetFocus(child);
                    HOST.with(|s| {
                        if let Some(h) = s.borrow_mut().as_mut() {
                            h.hover_focus = false;
                        }
                    });
                }
                if GetFocus() != child {
                    return Err("Viewport needs focus".into());
                }
                if crate::spatial::smoke() && action != "keyboard" {
                    SendMessageW(
                        child,
                        WM_KEYDOWN,
                        match action {
                            "up" => 0x26,
                            "space" => 0x20,
                            _ => 0x28,
                        },
                        0,
                    );
                }
            }
        }
        "tab" => {
            let child = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.child))
                .ok_or("No viewport")?;
            unsafe {
                SendMessageW(child, WM_KEYDOWN, 9, 0);
            }
        }
        "close-request" if crate::spatial::smoke() => win.close().map_err(err)?,
        "scale-100" | "scale-125" | "scale-150" | "scale-200" | "zoom-reset"
            if crate::spatial::smoke() =>
        {
            let zoom = match action.strip_prefix("scale-") {
                Some(percent) => {
                    percent.parse::<f64>().map_err(|_| "Invalid scale")?
                        / 100.
                        / win.scale_factor().map_err(err)?
                }
                None => 1.,
            };
            app.get_webview("panel")
                .ok_or("No workspace webview")?
                .set_zoom(zoom)
                .map_err(err)?;
        }
        "modal-check" if crate::spatial::smoke() => {
            let child = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.child))
                .ok_or("Missing child")?;
            let owner = win.hwnd().map_err(err)?.0;
            DIALOG_CHECK.set(false);
            unsafe {
                if SetTimer(child, DIALOG_TIMER, 250, None) == 0 {
                    return Err("Cannot start modal check".into());
                }
                let result = MessageBoxW(
                    owner,
                    w!("Testing native dialog focus."),
                    w!("G0 modal probe"),
                    MB_OK,
                );
                KillTimer(child, DIALOG_TIMER);
                if result != IDOK || !DIALOG_CHECK.get() {
                    return Err("Native modal focus failed".into());
                }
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
        "layer-up" | "layer-down" | "pan-start" | "pan-leave" | "pan-end" | "stack-top"
        | "stack-side"
            if crate::spatial::smoke() =>
        {
            let child = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.child))
                .ok_or("Missing viewport")?;
            unsafe {
                match action {
                    "pan-start" => {
                        let mut pt = POINT { x: 10, y: 10 };
                        ClientToScreen(child, &mut pt);
                        if focus_pan(
                            0x44,
                            Some(POINT {
                                x: pt.x - 20,
                                y: pt.y,
                            }),
                        ) {
                            return Err("Pan focused outside viewport".into());
                        }
                        if !focus_pan(0x44, Some(pt)) {
                            return Err("Pan did not focus under pointer".into());
                        }
                    }
                    "pan-leave" => {
                        SendMessageW(child, MOUSE_LEAVE, 0, 0);
                    }
                    "pan-end" => {
                        SendMessageW(child, WM_KEYUP, 0x44, 0);
                    }
                    "stack-side" => {
                        SendMessageW(child, WM_KEYDOWN, 0x33, 0);
                    }
                    "stack-top" => {
                        SendMessageW(child, WM_KEYDOWN, 0x31, 0);
                    }
                    _ => {
                        let half = if action == "layer-up" { 60i16 } else { -60i16 };
                        for _ in 0..2 {
                            SendMessageW(
                                child,
                                WM_MOUSEWHEEL,
                                ((half as u16 as usize) << 16) | 4,
                                0,
                            );
                        }
                    }
                }
            }
        }
        "orbit" if crate::spatial::smoke() => {
            let (child, before, selected) = HOST
                .with(|s| {
                    s.borrow()
                        .as_ref()
                        .map(|h| (h.child, h.camera(), h.selected))
                })
                .ok_or("Missing host")?;
            unsafe {
                SendMessageW(child, WM_RBUTTONDOWN, RIGHT, (350 << 16) | 350);
                SendMessageW(child, WM_MOUSEMOVE, RIGHT, (234 << 16) | 280);
                SendMessageW(child, WM_RBUTTONUP, 0, (234 << 16) | 280);
            }
            HOST.with(|s| {
                let slot = s.borrow();
                let h = slot.as_ref().ok_or("Missing host")?;
                if h.drag.is_some() || h.camera().angles == before.angles || h.selected != selected
                {
                    return Err("Orbit changed selection or failed to rotate".to_string());
                }
                Ok(())
            })?;
        }
        "gestures" if crate::spatial::smoke() => {
            let focus = unsafe { GetFocus() };
            let (child, before, selected, start) = HOST
                .with(|s| {
                    let slot = s.borrow();
                    let h = slot.as_ref()?;
                    let card = h.scene.cards.first()?;
                    let c = h.camera();
                    let (x, y) = c.point(card.0 + 30., card.1 + 30.);
                    Some((h.child, c, h.selected, ((y as isize) << 16) | x as isize))
                })
                .ok_or("Missing card")?;
            unsafe {
                SendMessageW(child, WM_MBUTTONDOWN, MIDDLE, start);
                SendMessageW(child, WM_MOUSEMOVE, MIDDLE, start + (12 << 16) + 20);
                SendMessageW(child, WM_MBUTTONUP, 0, start + (12 << 16) + 20);
            }
            HOST.with(|s| {
                let slot = s.borrow();
                let h = slot.as_ref().ok_or("Missing host")?;
                let c = h.camera();
                if h.drag.is_some()
                    || h.selected != selected
                    || unsafe { GetFocus() } != focus
                    || (c.x - before.x - 20.).abs() > 0.1
                    || (c.y - before.y - 12.).abs() > 0.1
                {
                    return Err("Middle drag altered selection, focus or pan".to_string());
                }
                Ok(())
            })?;
            let (child, before) = HOST
                .with(|s| s.borrow().as_ref().map(|h| (h.child, h.camera())))
                .ok_or("Missing child")?;
            unsafe {
                let mut pt = POINT { x: 10, y: 10 };
                windows_sys::Win32::Graphics::Gdi::ClientToScreen(child, &mut pt);
                SendMessageW(
                    child,
                    WM_MOUSEWHEEL,
                    120 << 16,
                    ((pt.y << 16) | (pt.x & 65535)) as isize,
                );
                SendMessageW(child, WM_LBUTTONDOWN, 1, (10 << 16) | 10);
                SendMessageW(child, WM_MOUSEMOVE, 1, (30 << 16) | 40);
                SendMessageW(child, WM_LBUTTONUP, 0, (30 << 16) | 40);
            }
            let after = HOST
                .with(|s| s.borrow().as_ref().map(|h| h.camera()))
                .ok_or("Missing child")?;
            if after.scale <= before.scale
                || (after.x - (10. + (before.x - 10.) * 1.18 + 30.)).abs() > 0.1
            {
                return Err("Pointer zoom or pan failed".into());
            }
        }
        "pick-route" if crate::spatial::smoke() => {
            let (child, x, y) = HOST
                .with(|s| {
                    let mut slot = s.borrow_mut();
                    let h = slot.as_mut()?;
                    let label = h
                        .scene
                        .labels
                        .iter()
                        .find(|l| h.scene.show_label(l.owner))?;
                    let center = label.area.center();
                    let (x, y) = (h.size.0 as f32 / 2., h.size.1 as f32 / 2.);
                    h.camera = Some(Camera {
                        scale: 1.,
                        x: x - center[0],
                        y: y - center[1],
                        angles: (0., 90.),
                    });
                    h.repaint();
                    Some((h.child, x as i32, y as i32))
                })
                .ok_or("Missing link")?;
            unsafe {
                SendMessageW(child, WM_LBUTTONDOWN, 1, ((y << 16) | (x & 65535)) as isize);
                SendMessageW(child, WM_LBUTTONUP, 0, ((y << 16) | (x & 65535)) as isize);
            }
        }
        "drag-card" | "cancel-card" if crate::spatial::smoke() => {
            let (child, start, end) = HOST
                .with(|s| {
                    let slot = s.borrow();
                    let h = slot.as_ref()?;
                    let point = |r: &Rect| {
                        let (x, y) = h.camera().point(r.0 + 50., r.1 + 50.);
                        ((y as isize) << 16) | (x as isize & 65535)
                    };
                    Some((
                        h.child,
                        point(h.scene.cards.first()?),
                        point(h.scene.cards.first()?) + (18 << 16),
                    ))
                })
                .ok_or("Missing drag targets")?;
            unsafe {
                SendMessageW(child, WM_LBUTTONDOWN, LEFT, start);
                SendMessageW(child, WM_MOUSEMOVE, LEFT, end);
                if action == "cancel-card" {
                    SendMessageW(child, WM_KEYDOWN, 0x1b, 0);
                }
                SendMessageW(child, WM_LBUTTONUP, 0, end);
            }
            HOST.with(|s| {
                let slot = s.borrow();
                let h = slot.as_ref().ok_or("Missing host")?;
                let hit = h
                    .scene
                    .pick(h.camera(), end as i16 as f32, (end >> 16) as i16 as f32);
                if hit != Some(0) || h.moving.is_some() || h.scene.drop_target.is_some() {
                    return Err("Incorrect pick after card drag".to_string());
                }
                Ok(())
            })?;
        }
        "ctrl-pick" | "marquee" if crate::spatial::smoke() => {
            let (child, end) = HOST
                .with(|s| {
                    let slot = s.borrow();
                    let h = slot.as_ref()?;
                    let (x, y) = if action == "marquee" {
                        (h.size.0 - 1, h.size.1 - 1)
                    } else {
                        let r = h.scene.cards.get(h.selected?)?;
                        let (x, y) = h.camera().point(r.0 + 30., r.1 + 30.);
                        (x as u32, y as u32)
                    };
                    Some((h.child, ((y << 16) | x) as isize))
                })
                .ok_or("Missing selection target")?;
            unsafe {
                let start = if action == "marquee" { 0 } else { end };
                SendMessageW(child, WM_LBUTTONDOWN, CONTROL | LEFT, start);
                SendMessageW(child, WM_MOUSEMOVE, CONTROL | LEFT, end);
                SendMessageW(child, WM_LBUTTONUP, CONTROL, end);
            }
        }
        "pick" => {
            let (child, (w, h)) = HOST
                .with(|s| {
                    s.borrow().as_ref().map(|h| {
                        let point = if crate::spatial::workspace() {
                            let r = h.scene.cards[0];
                            let (x, y) = h.camera().point(r.0 + 30., r.1 + 30.);
                            (x as u32 * 2, y as u32 * 2)
                        } else {
                            h.size
                        };
                        (h.child, point)
                    })
                })
                .ok_or("Missing child")?;
            unsafe {
                SendMessageW(
                    child,
                    WM_LBUTTONDOWN,
                    1,
                    (((h / 2) << 16) | (w / 2)) as isize,
                );
                SendMessageW(child, WM_LBUTTONUP, 0, (((h / 2) << 16) | (w / 2)) as isize);
            }
            println!("Native focus {}", unsafe { GetFocus() == child });
        }
        _ => {}
    }
    HOST.with(|s| {
        let mut slot = s.borrow_mut();
        let h = slot.as_mut().ok_or("Host missing on UI thread")?;
        let result = match action {
            "fixture" if crate::spatial::smoke() && std::env::args().any(|a| a == "--spatial") => {
                return Ok("spatial".into())
            }
            "fixture" if crate::spatial::smoke() => {
                return Ok(if std::env::args().any(|a| a == "--flat") {
                    "flat"
                } else {
                    "overview"
                }
                .into())
            }
            "inspect" => {
                return serde_json::to_string(&(
                    h.selected,
                    (h.camera().scale * 100.).round(),
                    &h.scene.key,
                    &h.scene.selection,
                    h.selected
                        .and_then(|i| h.scene.ids.get(i))
                        .and_then(|id| h.scene.layout.get(id)),
                    &h.notice,
                ))
                .map_err(|e| e.to_string())
            }
            "reset-layout" => {
                h.arrange(None);
                h.draw()
            }
            a if a.starts_with("move ") => {
                let (key, id, x, y): (String, String, f32, f32) =
                    serde_json::from_str(&a[5..]).map_err(|e| e.to_string())?;
                if let Some(i) = h
                    .selected
                    .filter(|&i| key == h.scene.key && h.scene.ids.get(i) == Some(&id))
                {
                    if x.abs() <= 100. && y.abs() <= 100. {
                        h.arrange(Some((i, x, y)));
                    }
                }
                h.draw()
            }
            "clear-selection" => {
                h.scene.selection.clear();
                h.draw()
            }
            a if a.starts_with("remove-id ") => {
                h.scene.selection.remove(&a[10..]);
                h.draw()
            }
            a if a.starts_with("toggle-id ") => {
                if let Some(i) = h.scene.ids.iter().position(|id| id == &a[10..]) {
                    h.scene.toggle(i);
                }
                h.draw()
            }
            "camera" => return Ok(format!("{:?}", h.camera())),
            "read" => {
                if let Some(card) = h.selected.and_then(|i| h.scene.cards.get(i)) {
                    let [x, y] = h
                        .camera()
                        .at_height(card.center(), h.scene.z(h.selected.unwrap()));
                    let scale = (h.size.0 as f32 / (card.2 + 36.))
                        .min(h.size.1 as f32 / (card.3 + 36.))
                        .min(2.25);
                    h.camera = Some(Camera {
                        angles: h.camera().angles,
                        scale,
                        x: h.size.0 as f32 / 2. - x * scale,
                        y: h.size.1 as f32 / 2. - y * scale,
                    });
                }
                h.draw()
            }
            "fit" => {
                h.stop_pan();
                h.camera = None;
                h.draw()
            }
            "in" | "out" => {
                h.zoom(
                    h.size.0 as f32 / 2.,
                    h.size.1 as f32 / 2.,
                    if action == "in" { 1.25 } else { 0.8 },
                );
                h.draw()
            }
            a if a.starts_with("inspect-item ") => {
                let (key, index): (String, i32) =
                    serde_json::from_str(&a[13..]).map_err(|e| e.to_string())?;
                if key == h.scene.key
                    && h.plane
                        .as_ref()
                        .is_some_and(|plane| plane.key == key && plane.session == h.scene.session)
                {
                    h.selected = usize::try_from(index).ok().filter(|&i| i < h.scene.count());
                }
                h.draw()
            }
            a if a.starts_with("select ") => {
                h.selected = a[7..].parse().ok().filter(|&i| i < h.scene.count());
                h.draw()
            }
            "init" => {
                h.create_device()?;
                h.resize()
            }
            "frames" if crate::spatial::smoke() => return Ok(h.frames.to_string()),
            "delay-layout" if crate::spatial::smoke() => {
                h.pipeline.delay_for_smoke();
                return Ok("Queued".into());
            }
            "recovery" => {
                if let Some(error) = &h.layout_error {
                    return Err(error.clone());
                }
                if h.pending.is_some() {
                    return Ok("Arranging".into());
                }
                return match h.recovery {
                    Recovery::Failed => Err(h.error.clone()),
                    _ => Ok(format!("{:?}", h.recovery)),
                };
            }
            "reset" => {
                if h.hidden {
                    return Err("Viewport suspended".into());
                }
                if h.recovery == Recovery::Failed {
                    h.recovery = Recovery::Idle;
                }
                if h.missing.is_none() {
                    h.gpu.as_ref().ok_or("No device")?.simulate_loss();
                }
                h.draw()
            }
            "focus" if unsafe { GetFocus() == h.child } => Err("Tab did not return focus".into()),
            "suspended" if unsafe { IsWindowVisible(h.child) != 0 } => {
                Err("Viewport still visible".into())
            }
            "sample" => h.verify().and_then(|_| h.sample()),
            "check" => h.verify(),
            "bench" if crate::spatial::smoke() => {
                let start = Instant::now();
                for _ in 0..12 {
                    h.draw()?;
                }
                let warm = start.elapsed().as_secs_f64() * 1000. / 12.;
                let before = h.camera;
                let mut camera = h.camera();
                let pan = Instant::now();
                for _ in 0..12 {
                    camera.x += 3.;
                    h.camera = Some(camera);
                    h.draw()?;
                }
                let moving = pan.elapsed().as_secs_f64() * 1000. / 12.;
                h.camera = before;
                h.draw()?;
                return Ok(format!(
                    "{} nodes, {} routes, {warm:.2} ms warm, {moving:.2} ms panning",
                    h.scene.cards.len(),
                    h.scene.routes.len(),
                ));
            }
            "capture" => {
                h.gpu.as_mut().ok_or("Missing GPU")?.capture = true;
                h.draw()
            }
            "hide" | "show" => {
                h.hidden = action == "hide";
                if h.hidden {
                    h.recovery.hide();
                }
                unsafe {
                    ShowWindow(h.child, if h.hidden { SW_HIDE } else { SW_SHOWNOACTIVATE });
                }
                h.resize()
            }
            "pick" if unsafe { GetFocus() != h.child } => Err("Missing native focus".into()),
            "pick" if h.selected != Some(if crate::spatial::workspace() { 0 } else { 2 }) => {
                Err("Wrong edge pick".into())
            }
            _ => Ok(()),
        };
        if let Err(ref e) = result {
            h.error = e.clone()
        }
        result.map(|_| h.status())
    })
}
