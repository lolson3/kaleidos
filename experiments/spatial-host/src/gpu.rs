use crate::scene::*;
use glyphon::{
    Attrs, Buffer, Cache, Color, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache,
    TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use raw_window_handle::{RawWindowHandle, Win32WindowHandle};
use std::num::NonZeroIsize;
use wgpu::{self as w, util::DeviceExt};

const DEPTH: w::TextureFormat = w::TextureFormat::Depth24Plus;
pub struct Gpu {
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
    buffers: Vec<Buffer>,
    pub capture: bool,
    pub info: String,
}
impl Gpu {
    // Safety: the UI thread keeps the child alive until this entire instance is dropped.
    pub unsafe fn new(hwnd: NonZeroIsize) -> Result<Self, String> {
        let instance = w::Instance::default();
        let surface = unsafe {
            instance.create_surface_unsafe(w::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_window_handle::RawDisplayHandle::Windows(
                    raw_window_handle::WindowsDisplayHandle::new(),
                )),
                raw_window_handle: RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)),
            })
        }
        .map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let a = adapter.get_info();
        let info = format!(
            "{} · {:?} · {:?} · {} {}",
            a.name, a.backend, a.device_type, a.driver, a.driver_info
        );
        let (device, queue) =
            pollster::block_on(adapter.request_device(&w::DeviceDescriptor::default()))
                .map_err(|e| e.to_string())?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or("No surface format")?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(w::TextureFormat::is_srgb)
        {
            config.format = format
        }
        if crate::smoke()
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
        let mut fonts = FontSystem::new();
        let cache = Cache::new(&device);
        let viewport = Viewport::new(&device, &cache);
        let mut atlas = TextAtlas::new(&device, &queue, &cache, config.format);
        let text = TextRenderer::new(&mut atlas, &device, Default::default(), None);
        let buffers = LABELS
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let size = if i == 0 || i == 3 { 24. } else { 16. };
                let mut b = Buffer::new(&mut fonts, Metrics::new(size, size * 1.3));
                b.set_text(
                    label,
                    &Attrs::new().family(Family::Name("Segoe UI")),
                    Shaping::Advanced,
                    None,
                );
                b.shape_until_scroll(&mut fonts, false);
                b
            })
            .collect();
        Ok(Self {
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
            buffers,
            capture: false,
            info,
        })
    }

    pub fn simulate_loss(&self) {
        self.device
            .set_device_lost_callback(|reason, _| println!("Device callback: {reason:?}"));
        self.device.destroy();
    }

    pub fn draw(&mut self, width: u32, height: u32, selected: Option<Hit>) -> Result<(), String> {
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
        let c = Camera::fit(width, height);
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
        for (rect, hit) in [(EQUIPMENT, Hit::Equipment), (RESOURCE, Hit::Shards)] {
            let Rect(x, y, w, h) = rect;
            let color = if selected == Some(hit) { gold } else { accent };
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
        // Submitted last deliberately. Depth must hide the line under both faces.
        quad(
            LINK,
            0.8,
            if selected == Some(Hit::Requires) {
                gold
            } else {
                accent
            },
        );
        let vb = d.create_buffer_init(&w::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&vertices),
            usage: w::BufferUsages::VERTEX,
        });
        let labels = self
            .buffers
            .iter()
            .zip([
                (42., 45.),
                (42., 87.),
                (216., 189.),
                (42., 281.),
                (42., 323.),
            ])
            .map(|(buffer, (x, y))| {
                let (left, top) = c.point(x, y);
                TextArea {
                    buffer,
                    left,
                    top,
                    scale: c.scale,
                    bounds: TextBounds {
                        left: 0,
                        top: 0,
                        right: width as i32,
                        bottom: height as i32,
                    },
                    default_color: Color::rgb(17, 61, 55),
                    custom_glyphs: &[],
                }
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
            other => {
                self.depth = None;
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
                            r: 0.74,
                            g: 0.82,
                            b: 0.79,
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
            if sample(200., 200.) == sample(200., 124.) || sample(200., 124.) != sample(140., 124.)
            {
                return Err("Unexpected depth sample under the top block".into());
            }
            let path = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name("g0-frame.png");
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
        Ok(())
    }
}
