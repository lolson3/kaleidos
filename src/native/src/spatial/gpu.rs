use crate::spatial::scene::*;
use crate::spatial::spatial_node as spatial;
use glyphon::{
    Attrs, Buffer, Cache, Color, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache,
    TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use raw_window_handle::{RawWindowHandle, Win32WindowHandle};
use std::num::NonZeroIsize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Debug, PartialEq)]
pub enum Frame {
    Presented,
    Reconfigure,
    Recreate,
}

use wgpu::{self as w, util::DeviceExt};

fn adapters(instance: &w::Instance) -> Vec<w::Adapter> {
    pollster::block_on(instance.enumerate_adapters(w::Backends::DX12 | w::Backends::VULKAN))
}
pub fn list_adapters() {
    for (index, adapter) in adapters(&w::Instance::default()).iter().enumerate() {
        let a = adapter.get_info();
        println!(
            "--adapter={index}  {:?}  {:?}  {}  {}",
            a.backend, a.device_type, a.name, a.driver
        );
    }
}

const DEPTH: w::TextureFormat = w::TextureFormat::Depth24PlusStencil8;
pub struct Gpu {
    lost: Arc<AtomicBool>,
    surface: w::Surface<'static>,
    device: w::Device,
    queue: w::Queue,
    config: w::SurfaceConfiguration,
    pipeline: w::RenderPipeline,
    depth: Option<w::TextureView>,
    fonts: FontSystem,
    cache: SwashCache,
    atlas: TextAtlas,
    viewport: Viewport,
    text: TextRenderer,
    nodes: Option<spatial::WorkspaceRenderer>,
    buffers: Vec<Buffer>,
    pub capture: bool,
    pub info: String,
    pub adapter_info: w::AdapterInfo,
}
// This worker-owned phase has no window handle. Surface lifetime remains on the UI thread.
pub struct Prepared {
    instance: w::Instance,
    requested: Option<String>,
    candidate: Option<(w::Adapter, w::Device, w::Queue)>,
    fonts: FontSystem,
}
impl Prepared {
    // No HWND or live surface crosses to this worker. Match the previous
    // backend and device explicitly, including forced software runs.
    pub fn replacement(previous: &w::AdapterInfo) -> Result<Self, String> {
        let instance = w::Instance::default();
        let adapter = adapters(&instance)
            .into_iter()
            .find(|a| {
                let info = a.get_info();
                (info.backend, info.vendor, info.device, &info.name)
                    == (
                        previous.backend,
                        previous.vendor,
                        previous.device,
                        &previous.name,
                    )
            })
            .ok_or("Previous adapter unavailable")?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            instance,
            requested: None,
            candidate: Some((adapter, device, queue)),
            fonts: FontSystem::new(),
        })
    }

    pub fn new() -> Self {
        let instance = w::Instance::default();
        // Try the measured Windows backend off-thread. Never assume that this
        // candidate can present until the real surface is available.
        let requested =
            std::env::args().find_map(|arg| arg.strip_prefix("--adapter=").map(str::to_owned));
        let candidate = if requested.is_none() && crate::spatial::workspace() {
            pollster::block_on(instance.enumerate_adapters(w::Backends::DX12))
                .into_iter()
                .find(|a| {
                    matches!(
                        a.get_info().device_type,
                        w::DeviceType::DiscreteGpu | w::DeviceType::IntegratedGpu
                    )
                })
                .and_then(|adapter| {
                    pollster::block_on(adapter.request_device(&Default::default()))
                        .ok()
                        .map(|(d, q)| (adapter, d, q))
                })
        } else {
            None
        };
        Self {
            instance,
            requested,
            candidate,
            fonts: FontSystem::new(),
        }
    }
}
impl Gpu {
    // Safety: the UI thread keeps the child alive until this entire instance is dropped.
    pub unsafe fn new(
        hwnd: NonZeroIsize,
        prepared: Prepared,
        recovering: bool,
    ) -> Result<Self, String> {
        let Prepared {
            instance,
            requested,
            candidate,
            fonts,
        } = prepared;
        let surface = unsafe {
            instance.create_surface_unsafe(w::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Windows(
                    raw_window_handle::WindowsDisplayHandle::new(),
                )),
                raw_window_handle: RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)),
            })
        }
        .map_err(|e| e.to_string())?;
        // A headless adapter can initialize successfully but fail to present to this HWND.
        let (adapter, device, queue) = if let Some(id) = requested {
            let index = id
                .parse::<usize>()
                .map_err(|_| "Specify a numeric --adapter index")?;
            let adapter = adapters(&instance)
                .into_iter()
                .nth(index)
                .ok_or("Unknown adapter. Use --list-adapters.")?;
            if !adapter.is_surface_supported(&surface) {
                return Err(format!("Adapter {index} cannot present to this window"));
            }
            let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
                .map_err(|e| e.to_string())?;
            (adapter, device, queue)
        } else if let Some(ready) = candidate.filter(|(a, _, _)| a.is_surface_supported(&surface)) {
            println!("Using prepared surface-compatible adapter");
            ready
        } else {
            if recovering {
                return Err("Replacement cannot present to this window".into());
            }
            let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            }))
            .map_err(|e| e.to_string())?;
            let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
                .map_err(|e| e.to_string())?;
            (adapter, device, queue)
        };
        let lost = Arc::new(AtomicBool::new(false));
        let signal = lost.clone();
        device.set_device_lost_callback(move |_, _| signal.store(true, Ordering::Release));
        let a = adapter.get_info();
        let info = format!(
            "{} · {:?} · {:?} · {} {}",
            a.name, a.backend, a.device_type, a.driver, a.driver_info
        );
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("No surface format")?;
        if crate::spatial::workspace() {
            // DX12 advertises mailbox first. Pace continuous pans at the
            // display refresh rate without building up queued input frames.
            config.present_mode = w::PresentMode::Fifo;
            config.desired_maximum_frame_latency = 1;
        }
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(w::TextureFormat::is_srgb)
        {
            config.format = format
        }
        if crate::spatial::smoke()
            && surface
                .get_capabilities(&adapter)
                .usages
                .contains(w::TextureUsages::COPY_SRC)
        {
            config.usage |= w::TextureUsages::COPY_SRC;
        }
        let shader = device.create_shader_module(w::ShaderModuleDescriptor {
            label: None,
            source: w::ShaderSource::Wgsl(include_str!("block.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: w::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(w::VertexBufferLayout {
                    array_stride: 24,
                    step_mode: w::VertexStepMode::Vertex,
                    attributes: &w::vertex_attr_array![0=>Float32x3,1=>Float32x3],
                })],
            },
            fragment: Some(w::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: Some(w::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(w::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        let cache = Cache::new(&device);
        let viewport = Viewport::new(&device, &cache);
        let mut atlas = TextAtlas::new(&device, &queue, &cache, config.format);
        let text = TextRenderer::new(&mut atlas, &device, Default::default(), None);
        let buffers = Vec::new();
        Ok(Self {
            lost,
            surface,
            device,
            queue,
            config,
            pipeline,
            depth: None,
            fonts,
            cache: SwashCache::new(),
            atlas,
            viewport,
            text,
            nodes: None,
            buffers,
            capture: false,
            info,
            adapter_info: a,
        })
    }

    pub fn simulate_loss(&self) {
        self.device.destroy();
        // Force the next draw through the loss path even if the callback is deferred.
        self.lost.store(true, Ordering::Release);
    }

    pub fn clear_vault(&mut self) {
        self.nodes = None;
        self.invalidate();
    }
    pub fn invalidate(&mut self) {
        self.buffers.clear();
    }
    pub fn draw(
        &mut self,
        width: u32,
        height: u32,
        selected: Option<usize>,
        scene: &Scene,
        c: Camera,
    ) -> Result<Frame, String> {
        if self.lost.load(Ordering::Acquire) {
            return Ok(Frame::Recreate);
        }
        let d = &self.device;
        if self.depth.is_none() || self.config.width != width || self.config.height != height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(d, &self.config);
            self.depth = Some(
                d.create_texture(&w::TextureDescriptor {
                    label: None,
                    size: w::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: w::TextureDimension::D2,
                    format: DEPTH,
                    usage: w::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default()),
            );
            self.viewport
                .update(&self.queue, Resolution { width, height });
        }
        let workspace = !scene.content.is_empty();
        if self.buffers.is_empty() {
            for label in &scene.labels {
                let (area, font) = (label.area, label.size);
                let mut b = Buffer::new(&mut self.fonts, Metrics::new(font, font * 1.28));
                b.set_size(Some(area.2), Some(area.3));
                b.set_ellipsize(cosmic_text::Ellipsize::End(
                    cosmic_text::EllipsizeHeightLimit::Lines(
                        (area.3 / (font * 1.28)).floor().max(1.) as usize,
                    ),
                ));
                b.set_text(
                    &label.text,
                    &Attrs::new().family(Family::Name("Segoe UI")),
                    Shaping::Advanced,
                    None,
                );
                b.shape_until_scroll(&mut self.fonts, false);
                self.buffers.push(b);
            }
        }
        let mut vertices = Vec::<[f32; 6]>::new();
        let mut quad = |Rect(x, y, w, h): Rect, z: f32, [r, g, b]: [f32; 3]| {
            for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)] {
                let (a, b0) = c.point(x + w * u, y + h * v);
                vertices.push([
                    2. * a / width as f32 - 1.,
                    1. - 2. * b0 / height as f32,
                    z,
                    r,
                    g,
                    b,
                ]);
            }
        };
        let accent = [0.035, 0.40, 0.32];
        let gold = [0.96, 0.46, 0.08];
        let blue = [0.025, 0.22, 0.87];
        let mut outline = |Rect(x, y, w, h): Rect, thickness: f32| {
            for edge in [
                Rect(x, y, w, thickness),
                Rect(x, y + h - thickness, w, thickness),
                Rect(x, y, thickness, h),
                Rect(x + w - thickness, y, thickness, h),
            ] {
                quad(edge, 0.1, blue);
            }
        };
        if let Some(rect) = scene.marquee {
            outline(rect, 2. / c.scale);
        }
        if let Some(rect) = scene.drop_target {
            outline(c.bounds_at(rect, scene.drop_z), 4. / c.scale);
        }
        let n = scene.cards.len();
        use crate::spatial::emphasis::Tier;
        let emphasis = scene.emphasis(selected);
        if !workspace {
            let endpoints = selected
                .and_then(|i| i.checked_sub(n))
                .and_then(|i| scene.routes.get(i));
            for (hit, &rect) in scene.cards.iter().enumerate() {
                let Rect(x, y, w, h) = rect;
                let color =
                    if selected == Some(hit) || endpoints.is_some_and(|e| e.ends.contains(&hit)) {
                        gold
                    } else {
                        accent
                    };
                quad(
                    rect,
                    0.3,
                    if selected == Some(hit) {
                        [1., 0.88, 0.65]
                    } else {
                        [0.95, 0.98, 0.94]
                    },
                );
                quad(Rect(x, y, 6., h), 0.2, color);
                quad(Rect(x, y + 5., w, h), 0.5, color);
            }
        }
        // Keep a clear background behind relation labels.
        for label in &scene.labels {
            if label.owner >= n
                && !scene.ids.is_empty()
                && c.scale >= label.threshold
                && scene.label_clear(c, label)
                && emphasis.label(scene, label.owner, selected)
            {
                let Rect(x, y, w, h) = c.label(label.area);
                quad(Rect(x - 3., y - 1., w + 4., h), 0.55, [0.77, 0.86, 0.83]);
            }
        }
        // Submitted last deliberately. Depth must hide the line under both faces.
        for (i, route) in scene.routes.iter().enumerate() {
            let active = selected == Some(n + i);
            let tier = emphasis.edges[i];
            let (color, half_px) = crate::spatial::emphasis::stroke(
                &route.kind,
                scene.hints.rolled.get(i).copied().unwrap_or(false),
                tier,
                scene.stacked(),
                active,
            );
            let mut triangle = |p: [[f32; 2]; 3]| {
                for [x, y] in p {
                    let (a, b) = c.point(x, y);
                    vertices.push([
                        2. * a / width as f32 - 1.,
                        1. - 2. * b / height as f32,
                        if active {
                            0.6
                        } else if tier == Tier::Direct {
                            0.65
                        } else if tier == Tier::Indirect {
                            0.72
                        } else {
                            0.8
                        },
                        color[0],
                        color[1],
                        color[2],
                    ]);
                }
            };
            for j in 0..route.points.len() - 1 {
                let [x, y] = scene.route_point(c, route, j);
                let [a, b] = scene.route_point(c, route, j + 1);
                let len = (a - x).hypot(b - y).max(0.01);
                let (u, v) = ((a - x) / len, (b - y) / len);
                let width = half_px / c.scale;
                let offset = |x: f32, y: f32, d: f32| [x - v * d, y + u * d];
                let l = offset(x, y, width);
                let r = offset(x, y, -width);
                let q = offset(a, b, width);
                let t = offset(a, b, -width);
                triangle([l, r, q]);
                triangle([r, q, t]);
                if j + 2 == route.points.len()
                    && !scene.ids.is_empty()
                    && (active
                        || tier == Tier::Direct
                        || (tier == Tier::Normal && !scene.stacked() && c.scale >= 0.45))
                {
                    let (bx, by) = (a - u * 23., b - v * 23.);
                    triangle([
                        [a - u * 5., b - v * 5.],
                        offset(bx, by, 9.),
                        offset(bx, by, -9.),
                    ]);
                }
            }
        }
        // A single workspace node has no relationship triangles.
        if vertices.is_empty() {
            vertices.push([0.; 6]);
        }
        let vb = d.create_buffer_init(&w::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&vertices),
            usage: w::BufferUsages::VERTEX,
        });
        let labels = self
            .buffers
            .iter()
            .zip(&scene.labels)
            .filter_map(|(buffer, label)| {
                let Rect(x, y, w, h) = c.label(label.area);
                let (left, top) = c.point(x, y);
                let (right, bottom) = c.point(x + w, y + h);
                if c.scale < label.threshold
                    || left >= width as f32
                    || top >= height as f32
                    || right <= 0.
                    || bottom <= 0.
                    || !scene.label_clear(c, label)
                {
                    return None;
                }
                if label.owner >= n
                    && !scene.ids.is_empty()
                    && !emphasis.label(scene, label.owner, selected)
                {
                    return None;
                }
                Some(TextArea {
                    buffer,
                    left,
                    top,
                    scale: c.scale,
                    bounds: TextBounds {
                        left: left.max(0.) as i32,
                        top: top.max(0.) as i32,
                        right: right.min(width as f32) as i32,
                        bottom: bottom.min(height as f32) as i32,
                    },
                    default_color: if label.property {
                        Color::rgb(11, 112, 93)
                    } else {
                        Color::rgb(17, 61, 55)
                    },
                    custom_glyphs: &[],
                })
            });
        self.text
            .prepare(
                d,
                &self.queue,
                &mut self.fonts,
                &mut self.atlas,
                &self.viewport,
                labels,
                &mut self.cache,
            )
            .map_err(|e| e.to_string())?;
        let frame = match self.surface.get_current_texture() {
            w::CurrentSurfaceTexture::Success(f) | w::CurrentSurfaceTexture::Suboptimal(f) => f,
            w::CurrentSurfaceTexture::Lost => return Ok(Frame::Recreate),
            w::CurrentSurfaceTexture::Outdated => {
                self.depth = None;
                return Ok(Frame::Reconfigure);
            }
            other => {
                return Err(format!("Surface: {other:?}"));
            }
        };
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = d.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color {
                            r: 0.84,
                            g: 0.89,
                            b: 0.88,
                            a: 1.,
                        }),
                        store: w::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: self.depth.as_ref().unwrap(),
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(1.),
                        store: w::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, vb.slice(..));
            pass.draw(0..vertices.len() as u32, 0..1);
        }
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Load,
                        store: w::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.text
                .render(&self.atlas, &self.viewport, &mut pass)
                .map_err(|e| e.to_string())?;
        }
        if workspace {
            self.queue.submit(Some(encoder.finish()));
            let renderer = self
                .nodes
                .get_or_insert_with(|| spatial::WorkspaceRenderer::new(d, self.config.format));
            let nodes: Vec<_> = (0..n)
                .map(|i| {
                    let mut node = scene.node(i, selected);
                    if node.state == spatial::State::Default {
                        node.state = match emphasis.nodes[i] {
                            Tier::Seed => spatial::State::Hover,
                            Tier::Direct => spatial::State::Neighbor,
                            Tier::Surrounding => spatial::State::Muted,
                            _ => node.state,
                        };
                    }
                    node
                })
                .collect();
            renderer.draw(
                d,
                &self.queue,
                &frame.texture,
                self.depth.as_ref().unwrap(),
                spatial::WorkspaceFrame {
                    ids: &scene.ids,
                    nodes: &nodes,
                    content: &scene.content,
                    view: c.view(width, height),
                    printer: spatial::Printer {
                        fonts: &mut self.fonts,
                        cache: &mut self.cache,
                    },
                },
            );
            encoder = d.create_command_encoder(&Default::default());
        }
        let pitch = (width * 4).div_ceil(256) * 256;
        let readback = if std::mem::take(&mut self.capture) {
            if !self.config.usage.contains(w::TextureUsages::COPY_SRC) {
                return Err("Surface readback unsupported".into());
            }
            let buffer = d.create_buffer(&w::BufferDescriptor {
                label: None,
                size: u64::from(pitch) * u64::from(height),
                usage: w::BufferUsages::MAP_READ | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                frame.texture.as_image_copy(),
                w::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: w::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(pitch),
                        rows_per_image: None,
                    },
                },
                frame.texture.size(),
            );
            Some(buffer)
        } else {
            None
        };
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        if let Some(buffer) = readback {
            let (tx, rx) = std::sync::mpsc::channel();
            buffer.slice(..).map_async(w::MapMode::Read, move |result| {
                let _ = tx.send(result);
            });
            d.poll(w::PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(3)),
            })
            .map_err(|e| e.to_string())?;
            rx.try_recv()
                .map_err(|e| e.to_string())?
                .map_err(|e| e.to_string())?;
            let pixels = buffer
                .slice(..)
                .get_mapped_range()
                .map_err(|e| e.to_string())?;
            let mut rgba = Vec::new();
            for row in pixels.chunks_exact(pitch as usize) {
                rgba.extend_from_slice(&row[..width as usize * 4]);
            }
            if matches!(
                self.config.format,
                w::TextureFormat::Bgra8Unorm | w::TextureFormat::Bgra8UnormSrgb
            ) {
                for pixel in rgba.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2)
                }
            }
            // Sample the exposed edge and its occluded portion under the first block.
            let sample = |x, y| {
                let (x, y) = c.point(x, y);
                let pos = ((y as usize) * width as usize + x as usize) * 4;
                &rgba[pos..pos + 3]
            };
            if scene.ids.is_empty()
                && (sample(200., 200.) == sample(200., 124.)
                    || sample(200., 124.) != sample(140., 124.))
            {
                return Err("Unexpected depth sample under the top block".into());
            }
            let path = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name(if scene.ids.is_empty() {
                    "g0-frame.png"
                } else if c.angles.1 == 0. {
                    if scene.stacked() {
                        "stack-side.png"
                    } else {
                        "plane-side.png"
                    }
                } else if scene.stacked() {
                    if c.scale > 0.95 {
                        "stack-reading.png"
                    } else if selected.is_some() {
                        "stack-focus.png"
                    } else if c.angles == (0., 90.) {
                        "stack-top.png"
                    } else {
                        "stack.png"
                    }
                } else if c.angles != (0., 90.) {
                    if scene.cards.len() <= 8 {
                        "glass-network.png"
                    } else {
                        "glass-orbit.png"
                    }
                } else if scene.layout.values().any(|p| p.pinned) {
                    "g2-placement.png"
                } else if scene.cards.len() > 8 && c.scale >= 0.9 {
                    "organic-reading.png"
                } else if scene.cards.len() > 32 {
                    "organic-leaves.png"
                } else if scene.cards.len() > 8 {
                    "organic-depth.png"
                } else if !scene.selection.is_empty() {
                    "g2-selection.png"
                } else {
                    "g1-frame.png"
                });
            let mut png = png::Encoder::new(
                std::fs::File::create(path).map_err(|e| e.to_string())?,
                width,
                height,
            );
            png.set_color(png::ColorType::Rgba);
            png.write_header()
                .map_err(|e| e.to_string())?
                .write_image_data(&rgba)
                .map_err(|e| e.to_string())?;
        }
        self.atlas.trim();
        Ok(Frame::Presented)
    }
}
