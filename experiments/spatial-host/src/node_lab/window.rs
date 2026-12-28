use super::*;
use raw_window_handle::{RawWindowHandle, Win32WindowHandle};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows_sys::Win32::{
    Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*,
};

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_CLOSE {
        PostQuitMessage(0);
        return 0;
    }
    DefWindowProcW(hwnd, msg, w, l)
}

fn key(lab: &mut Lab, k: u32, count: usize) {
    match k {
        49..=51 => lab.set_preset((k - 48) as u8),
        37 => lab.orbit(-20., 0.),
        38 => lab.orbit(0., 20.),
        39 => lab.orbit(20., 0.),
        40 => lab.orbit(0., -20.),
        78 if lab.nodes.len() == 1 => lab.nodes[0].content = (lab.nodes[0].content + 1) % count,
        76 => {
            *lab = Lab::new(if lab.links.is_empty() {
                Mode::Network
            } else {
                Mode::Single
            })
        }
        83 => {
            *lab = Lab::new(Mode::States);
            lab.set_preset(1);
        }
        80 => {
            for n in &mut lab.nodes {
                n.change = match n.change {
                    Change::None => Change::Add,
                    Change::Add => Change::Edit,
                    Change::Edit => Change::Remove,
                    Change::Remove => Change::None,
                }
            }
        }
        79 => {
            let a = lab.material.glass_opacity;
            lab.material.glass_opacity = if a < 0.01 {
                Material::default().glass_opacity
            } else if a < 0.1 {
                0.15
            } else {
                0.
            };
        }
        68 => {
            for n in &mut lab.nodes {
                n.size.2 = if n.size.2 < 0.9 {
                    0.92
                } else if n.size.2 < 1. {
                    1.
                } else {
                    0.75
                }
            }
        }
        187 | 107 => lab.zoom = (lab.zoom * 1.12).min(3.),
        189 | 109 => lab.zoom = (lab.zoom / 1.12).max(0.25),
        48 => *lab = Lab::new(Mode::Single),
        _ => {}
    }
}
fn pointer(lab: &mut Lab, size: (u32, u32), msg: &MSG) -> bool {
    let view = lab.scene(size.0, size.1).view;
    let (o, d) = view.ray(
        msg.lParam as i16 as f32 - size.0 as f32 / 2.,
        (msg.lParam >> 16) as i16 as f32 - size.1 as f32 / 2.,
    );
    let hit = lab
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| n.hit(o, d).map(|t| (i, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|a| a.0);
    let mut dirty = false;
    let click = msg.message == WM_LBUTTONDOWN;
    let ctrl = msg.wParam & 8 != 0;
    for (i, n) in lab.nodes.iter_mut().enumerate() {
        let selected = matches!(n.state, State::Selected | State::Multi);
        let active = hit == Some(i);
        let next = if click && (if ctrl { active != selected } else { active }) {
            State::Selected
        } else if !click && selected {
            n.state
        } else if active {
            State::Hover
        } else {
            State::Default
        };
        dirty |= next != n.state;
        n.state = next;
    }
    if click
        && lab
            .nodes
            .iter()
            .filter(|n| n.state == State::Selected)
            .count()
            > 1
    {
        for n in &mut lab.nodes {
            if n.state == State::Selected {
                n.state = State::Multi;
            }
        }
    }
    dirty
}

pub(super) fn run(contents: &[Content]) -> Result<()> {
    let class = windows_sys::w!("KaleidosNodeLab");
    let title=windows_sys::w!("Kaleidos   |   Node lab    Right-drag to orbit    1 Top   2 Angle   3 Side     N Note   L Links   S States   P Proposal   O Opacity   D Depth   +/- Zoom   0 Reset");
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: class,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let hwnd = CreateWindowExW(
            0,
            class,
            title,
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200,
            880,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let result = review(contents, hwnd);
        DestroyWindow(hwnd);
        result
    }
}

unsafe fn review(contents: &[Content], hwnd: HWND) -> Result<()> {
    let instance = w::Instance::default();
    // The owning loop defers WM_CLOSE destruction until after the surface drops.
    let surface = instance.create_surface_unsafe(w::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Windows(
            raw_window_handle::WindowsDisplayHandle::new(),
        )),
        raw_window_handle: RawWindowHandle::Win32(Win32WindowHandle::new(
            std::num::NonZeroIsize::new(hwnd as isize).unwrap(),
        )),
    })?;
    let (adapter, d, q) = device(&instance, Some(&surface))?;
    let mut config = surface
        .get_default_config(&adapter, 1, 1)
        .ok_or("No surface config")?;
    config.format = surface
        .get_capabilities(&adapter)
        .formats
        .into_iter()
        .find(w::TextureFormat::is_srgb)
        .ok_or("No sRGB format")?;
    let renderer = Renderer::new(&d, &q, config.format, contents);
    let mut lab = Lab::new(Mode::Single);
    ShowWindow(hwnd, SW_SHOW);
    let smoke = std::env::args().any(|a| a == "--smoke");
    let mut steps = [49, 40, 39, 51, 76, 79, 68, 83, 80, 78, 48].into_iter();
    let mut drag_test = [
        (WM_RBUTTONDOWN, 100, 200),
        (WM_MOUSEMOVE, 140, 180),
        (WM_RBUTTONUP, 140, 180),
    ]
    .into_iter();
    let mut msg = MSG::default();
    let mut drag = None;
    let mut dirty = true;
    let mut size = (0, 0);
    loop {
        if dirty {
            let mut rect = RECT::default();
            GetClientRect(hwnd, &mut rect);
            let next = (rect.right as u32, rect.bottom as u32);
            if next.0 > 0 && next.1 > 0 {
                if size != next {
                    size = next;
                    (config.width, config.height) = size;
                    surface.configure(&d, &config);
                }
                match surface.get_current_texture() {
                    w::CurrentSurfaceTexture::Success(frame)
                    | w::CurrentSurfaceTexture::Suboptimal(frame) => {
                        renderer.draw(&d, &q, &frame.texture, lab.scene(size.0, size.1));
                        q.present(frame);
                    }
                    w::CurrentSurfaceTexture::Outdated => {
                        size = (0, 0);
                        continue;
                    }
                    _ => return Err("Could not acquire node lab frame".into()),
                }
            }
            dirty = false;
        }
        if smoke {
            // Feed the real input handlers without moving the desktop pointer.
            if let Some((message, x, y)) = drag_test.next() {
                msg = MSG {
                    hwnd,
                    message,
                    lParam: (y << 16) | x,
                    ..Default::default()
                };
            } else {
                if let Some(k) = steps.next() {
                    key(&mut lab, k, contents.len());
                    dirty = true;
                    continue;
                }
                println!("Node lab drag and presentation complete");
                break;
            }
        } else {
            match GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) {
                -1 => return Err(std::io::Error::last_os_error().into()),
                0 => break,
                _ => {}
            }
        }
        if GetCapture() != hwnd {
            drag = None;
        }
        let point = (msg.lParam as i16 as f32, (msg.lParam >> 16) as i16 as f32);
        match msg.message {
            WM_RBUTTONDOWN => {
                SetCapture(hwnd);
                drag = Some(point);
                continue;
            }
            WM_RBUTTONUP => {
                if drag.take().is_some() {
                    ReleaseCapture();
                }
                if smoke && (lab.angles != (13., 32.) || GetCapture() == hwnd) {
                    return Err("right drag did not orbit and release capture".into());
                }
                dirty = pointer(&mut lab, size, &msg);
                continue;
            }
            WM_MOUSEMOVE if drag.is_some() => {
                if let Some((x, y)) = drag.replace(point) {
                    lab.orbit(point.0 - x, point.1 - y);
                    dirty = true;
                }
                continue;
            }
            WM_KEYDOWN if msg.wParam == 27 => break,
            WM_KEYDOWN => {
                key(&mut lab, msg.wParam as u32, contents.len());
                dirty = true;
            }
            WM_MOUSEWHEEL => {
                key(
                    &mut lab,
                    if (msg.wParam >> 16) as i16 > 0 {
                        187
                    } else {
                        189
                    },
                    contents.len(),
                );
                dirty = true;
            }
            WM_LBUTTONDOWN | WM_MOUSEMOVE => dirty = pointer(&mut lab, size, &msg),
            WM_SIZE | WM_PAINT => dirty = true,
            _ => {}
        }
        DispatchMessageW(&msg);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_preserves_scene() {
        let mut lab = Lab::new(Mode::Network);
        lab.nodes[2].state = State::Selected;
        lab.zoom = 1.4;
        let target = lab.scene(800, 600).view.target;
        let port = lab.links[0].0.resolve(&lab.nodes);
        lab.orbit(2000., 1000.);
        assert_eq!(lab.angles, (47., 90.));
        lab.orbit(0., -1000.);
        assert_eq!(lab.angles.1, -90.);
        assert_eq!(lab.scene(800, 600).view.target, target);
        assert_eq!(lab.links[0].0.resolve(&lab.nodes), port);
        assert_eq!(lab.nodes[2].state, State::Selected);
        assert_eq!(lab.zoom, 1.4);
    }
    #[test]
    fn nearest_hit_and_control_click() {
        let mut lab = Lab::new(Mode::Overlap);
        lab.set_preset(1);
        let mut msg = MSG {
            message: WM_MOUSEMOVE,
            lParam: (400 << 16) | 416,
            ..Default::default()
        };
        assert!(pointer(&mut lab, (832, 800), &msg));
        assert_eq!(lab.nodes[0].state, State::Hover);
        msg.message = WM_LBUTTONDOWN;
        pointer(&mut lab, (832, 800), &msg);
        assert_eq!(lab.nodes[0].state, State::Selected);
        msg.wParam = 8;
        msg.lParam = (200 << 16) | 700;
        pointer(&mut lab, (832, 800), &msg);
        assert!(lab.nodes.iter().all(|n| n.state == State::Multi));
        pointer(&mut lab, (832, 800), &msg);
        assert_eq!(lab.nodes[0].state, State::Selected);
        assert_eq!(lab.nodes[1].state, State::Hover);
    }
}
