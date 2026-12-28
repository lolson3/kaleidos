use super::*;
use wgpu::{self as w, util::DeviceExt};

type Vertex = [f32; 17];
type Color = [f32; 4];
fn rgba([r, g, b]: [f32; 3], a: f32) -> Color {
    [r, g, b, a]
}
fn quad(out: &mut Vec<Vertex>, points: [V; 4], color: Color, params: Color, edge: Color) {
    for i in [0, 1, 2, 0, 2, 3] {
        let V(x, y, z) = points[i];
        let [u, v] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]][i];
        let mut row = [0.; 17];
        row[..5].copy_from_slice(&[x, y, z, u, v]);
        row[5..9].copy_from_slice(&color);
        row[9..13].copy_from_slice(&params);
        row[13..].copy_from_slice(&edge);
        out.push(row);
    }
}

// Thresholds are measured on the actual camera-facing reading square, not
// the projected bounding box. Each boundary has a separate release point.
pub(super) fn density(px: f32, last: Option<ink::Detail>) -> ink::Detail {
    let bands = ink::TEXT;
    let mut i = 0;
    for (j, threshold) in [194., 330.].into_iter().enumerate() {
        let retain = last.is_some_and(|old| bands[j + 1..].contains(&old));
        if px < threshold * if retain { 0.92 } else { 1. } {
            break;
        }
        i += 1;
    }
    bands[i]
}
struct Draws {
    vertices: Vec<Vertex>,
    links: u32,
    // Start of the silhouette, glass and end for each stencil reference.
    ranges: Vec<[u32; 3]>,
}

fn geometry(
    nodes: &[Node],
    links: &[Connection],
    view: View,
    m: Material,
    page_for: impl Fn(&Node, Surface) -> u32,
) -> Draws {
    let mut vertices = Vec::new();
    for Connection(a, b) in links {
        let (p, na) = a.resolve(nodes);
        let (q, nb) = b.resolve(nodes);
        let color = rgba(m.ink, 1.);
        let path = [p, p + na * 0.12, q + nb * 0.12, q];
        for pair in path.windows(2) {
            let d = view.eye.cross(pair[1] - pair[0]).unit() * (1.1 / view.pixels);
            quad(
                &mut vertices,
                [pair[0] - d, pair[0] + d, pair[1] + d, pair[1] - d],
                color,
                [0.; 4],
                [0.; 4],
            );
        }
        // Looking straight down a port normal collapses its terminal segment.
        // In that case follow the previous segment in the image plane.
        let back = if view.eye.cross(nb).length() < 0.01 {
            let delta = path[1] - path[2];
            (delta - view.eye * delta.dot(view.eye)).unit()
        } else {
            nb
        };
        let d = view.eye.cross(back).unit() * (5. / view.pixels);
        let base = q + back * (11. / view.pixels).min(0.12);
        quad(
            &mut vertices,
            [q, base - d, base + d, q],
            color,
            [0.; 4],
            [0.; 4],
        );
        for (anchor, point) in [(a, p), (b, q)] {
            if nodes[anchor.node].state != State::Default {
                let r = view.right * (4. / view.pixels);
                let u = view.up * (4. / view.pixels);
                quad(
                    &mut vertices,
                    [point + r, point + u, point - r, point - u],
                    rgba(m.accent, 1.),
                    [0.; 4],
                    [0.; 4],
                );
            }
        }
    }

    let links = vertices.len() as u32;
    let mut ranges = Vec::with_capacity(nodes.len());
    for n in nodes {
        let sheet = n.sheet(view, m);
        let mut walls = Vec::new();
        let (edge, width, strength, alpha) = match n.state {
            State::Muted => (m.ink, 0.9, 0.31, 0.48),
            State::Neighbor => (m.accent, 1.1, 0.74, 1.1),
            State::Default => (m.ink, 1., 0.58, 1.),
            State::Hover => (m.accent, 1.35, 0.8, 1.3),
            State::Selected => (m.accent, 1.65, 1., 1.6),
            State::Multi => ([0.06, 0.21, 0.5], 1.5, 0.95, 1.45),
        };
        for face in FACES {
            let surface = n.face(face);
            let facing = surface.normal().dot(view.eye);
            if facing.abs() < 0.001 {
                continue;
            }
            let opacity = m.glass_opacity;
            let params = [2., 0., width * m.line_px, 0.];
            let stroke = rgba(
                edge,
                if facing > 0. {
                    strength
                } else {
                    strength * 0.42
                },
            );
            walls.push((
                surface.center.dot(view.eye),
                surface,
                rgba(m.tint, (opacity * alpha).clamp(0., 1.)),
                params,
                stroke,
            ));
        }

        let start = vertices.len() as u32;
        // Replace geometry behind the closest shell with the clear color.
        // Depth picks the owner before blending any of its glass or ink.
        for (_, surface, _, _, _) in &walls {
            quad(
                &mut vertices,
                surface.corners(),
                [0.84, 0.89, 0.88, 1.],
                [0.; 4],
                [0.; 4],
            );
        }
        let glass = vertices.len() as u32;
        walls.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, face, c, params, edge) in walls {
            quad(&mut vertices, face.corners(), c, params, edge);
        }
        // The shell stencil clips individual glyph samples, even for partial overlaps.
        let page = page_for(n, sheet);
        quad(
            &mut vertices,
            sheet.corners(),
            [0.; 4],
            [
                1.,
                page as f32,
                if n.state == State::Muted { 0.48 } else { 1. },
                n.change as u8 as f32,
            ],
            [0.; 4],
        );
        ranges.push([start, glass, vertices.len() as u32]);
    }
    Draws {
        vertices,
        links,
        ranges,
    }
}

const DEPTH: w::TextureFormat = w::TextureFormat::Depth24PlusStencil8;
const SAMPLES: u32 = 4;
struct Pass(w::RenderPipeline, w::BindGroup);
pub struct Renderer {
    camera: w::Buffer,
    opaque: Pass,
    transparent: Pass,
    format: w::TextureFormat,
}
pub struct Scene<'a> {
    pub nodes: &'a [Node],
    pub connections: &'a [Connection],
    pub view: View,
    pub material: Material,
}
impl Renderer {
    pub fn new(d: &w::Device, q: &w::Queue, format: w::TextureFormat, content: &[Content]) -> Self {
        let atlas = d
            .create_texture_with_data(
                q,
                &w::TextureDescriptor {
                    label: Some("Node face pages"),
                    size: w::Extent3d {
                        width: ink::SIZE as u32,
                        height: ink::SIZE as u32,
                        depth_or_array_layers: content.len() as u32 * ink::PAGES,
                    },
                    mip_level_count: ink::LEVELS,
                    sample_count: 1,
                    dimension: w::TextureDimension::D2,
                    format: w::TextureFormat::Rgba8Unorm,
                    usage: w::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                w::util::TextureDataOrder::LayerMajor,
                &ink::pages(content),
            )
            .create_view(&Default::default());
        Self::bind(d, format, &atlas, SAMPLES)
    }
    fn bind(d: &w::Device, format: w::TextureFormat, atlas: &w::TextureView, samples: u32) -> Self {
        let camera = d.create_buffer(&w::BufferDescriptor {
            label: None,
            size: 48,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shader = d.create_shader_module(w::include_wgsl!("node.wgsl"));
        let sampler = d.create_sampler(&w::SamplerDescriptor {
            mag_filter: w::FilterMode::Linear,
            min_filter: w::FilterMode::Linear,
            mipmap_filter: w::MipmapFilterMode::Linear,
            anisotropy_clamp: 4,
            ..Default::default()
        });
        let make = |write: bool| {
            let face = if write {
                w::StencilFaceState {
                    compare: w::CompareFunction::Always,
                    pass_op: w::StencilOperation::Replace,
                    ..Default::default()
                }
            } else {
                w::StencilFaceState {
                    compare: w::CompareFunction::Equal,
                    ..Default::default()
                }
            };
            let stencil = w::StencilState {
                front: face,
                back: face,
                read_mask: 255,
                write_mask: if write { 255 } else { 0 },
            };
            let pipeline=d.create_render_pipeline(&w::RenderPipelineDescriptor{
                label:None,layout:None,
                vertex:w::VertexState{module:&shader,entry_point:Some("vertex"),compilation_options:Default::default(),
                    buffers:&[Some(w::VertexBufferLayout{array_stride:std::mem::size_of::<Vertex>() as u64,step_mode:w::VertexStepMode::Vertex,
                        attributes:&w::vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Float32x4,3=>Float32x4,4=>Float32x4]})]},
                fragment:Some(w::FragmentState{module:&shader,entry_point:Some("fragment"),compilation_options:Default::default(),
                    targets:&[Some(w::ColorTargetState{format,blend:(!write).then_some(w::BlendState::ALPHA_BLENDING),write_mask:w::ColorWrites::ALL})]}),
                primitive:Default::default(),
                depth_stencil:Some(w::DepthStencilState{format:DEPTH,depth_write_enabled:Some(write),depth_compare:Some(if write{w::CompareFunction::Less}else{w::CompareFunction::Always}),stencil,bias:Default::default()}),
                multisample:w::MultisampleState{count:samples,..Default::default()},multiview_mask:None,cache:None});
            let group = d.create_bind_group(&w::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    w::BindGroupEntry {
                        binding: 0,
                        resource: camera.as_entire_binding(),
                    },
                    w::BindGroupEntry {
                        binding: 1,
                        resource: w::BindingResource::TextureView(atlas),
                    },
                    w::BindGroupEntry {
                        binding: 2,
                        resource: w::BindingResource::Sampler(&sampler),
                    },
                ],
            });
            Pass(pipeline, group)
        };
        Self {
            opaque: make(true),
            transparent: make(false),
            camera,
            format,
        }
    }
    fn camera(&self, q: &w::Queue, target: &w::Texture, v: View, span: f32) {
        let row = |a: V, b: f32| [a.0, a.1, a.2, b - a.dot(v.target)];
        let matrix = [
            row(v.right * (2. * v.pixels / target.width() as f32), 0.),
            row(v.up * (2. * v.pixels / target.height() as f32), 0.),
            row(v.eye * (-1. / span), 0.5),
        ];
        q.write_buffer(&self.camera, 0, bytemuck::cast_slice(&matrix));
    }
    fn encode(&self, pass: &mut w::RenderPass<'_>, buffer: &w::Buffer, draws: &Draws) {
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.set_pipeline(&self.opaque.0);
        pass.set_bind_group(0, &self.opaque.1, &[]);
        pass.set_stencil_reference(0);
        pass.draw(0..draws.links, 0..1);
        for (i, &[start, glass, _]) in draws.ranges.iter().enumerate() {
            pass.set_stencil_reference(i as u32 + 1);
            pass.draw(start..glass, 0..1);
        }
        pass.set_pipeline(&self.transparent.0);
        pass.set_bind_group(0, &self.transparent.1, &[]);
        for (i, &[_, glass, end]) in draws.ranges.iter().enumerate() {
            pass.set_stencil_reference(i as u32 + 1);
            pass.draw(glass..end, 0..1);
        }
    }
    pub fn draw(&self, d: &w::Device, q: &w::Queue, target: &w::Texture, scene: Scene<'_>) {
        let v = scene.view;
        self.camera(q, target, v, 32.);
        let draws = geometry(
            scene.nodes,
            scene.connections,
            v,
            scene.material,
            |n, sheet| {
                let detail = density(v.projected(sheet), None);
                n.content as u32 * ink::PAGES + detail as u32
            },
        );

        let buffer = d.create_buffer_init(&w::util::BufferInitDescriptor {
            label: None,
            usage: w::BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(&draws.vertices),
        });
        let attachment = |format| {
            d.create_texture(&w::TextureDescriptor {
                label: None,
                size: target.size(),
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: w::TextureDimension::D2,
                format,
                usage: w::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let mut encoder = d.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &attachment(self.format),
                    depth_slice: None,
                    resolve_target: Some(&target.create_view(&Default::default())),
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color {
                            r: 0.84,
                            g: 0.89,
                            b: 0.88,
                            a: 1.,
                        }),
                        store: w::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &attachment(DEPTH),
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(1.),
                        store: w::StoreOp::Discard,
                    }),
                    stencil_ops: Some(w::Operations {
                        load: w::LoadOp::Clear(0),
                        store: w::StoreOp::Discard,
                    }),
                }),
                ..Default::default()
            });
            self.encode(&mut pass, &buffer, &draws);
        }
        q.submit(Some(encoder.finish()));
    }
}

// Keep texture memory bounded across vaults. Queue each batch before
// overwriting any layer, even when a plane has more labels than slots.
// Same total pixel budget as 80 full pages. Small labels need fewer
// texels, and get independent residency from close previews.
const BATCH: usize = 40;
pub struct WorkspaceFrame<'a> {
    pub ids: &'a [String],
    pub nodes: &'a [Node],
    pub content: &'a [Content],
    pub view: View,
    pub printer: ink::Printer<'a>,
}
pub struct WorkspaceRenderer {
    history: std::collections::HashMap<String, ink::Detail>,
    atlases: [Atlas; 2],
}
struct Atlas {
    side: usize,
    renderer: Renderer,
    texture: w::Texture,
    slots: Vec<Option<(Content, ink::Detail)>>,
}
impl Atlas {
    fn new(d: &w::Device, format: w::TextureFormat, side: usize, capacity: usize) -> Self {
        let texture = d.create_texture(&w::TextureDescriptor {
            label: Some("Visible note ink"),
            size: w::Extent3d {
                width: side as u32,
                height: side as u32,
                depth_or_array_layers: capacity as u32,
            },
            mip_level_count: ink::LEVELS,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format: w::TextureFormat::Rgba8Unorm,
            usage: w::TextureUsages::COPY_DST | w::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let renderer = Renderer::bind(d, format, &texture.create_view(&Default::default()), 1);
        Self {
            texture,
            renderer,
            side,
            slots: vec![None; capacity],
        }
    }
    fn upload(
        &mut self,
        q: &w::Queue,
        slot: usize,
        c: &Content,
        detail: ink::Detail,
        printer: &mut ink::Printer<'_>,
    ) {
        let pixels = printer.raster(c, detail, self.side);
        let mut offset = 0;
        for level in 0..ink::LEVELS {
            let width = self.side as u32 >> level;
            let len = (width * width * 4) as usize;
            q.write_texture(
                w::TexelCopyTextureInfo {
                    texture: &self.texture,
                    mip_level: level,
                    origin: w::Origin3d {
                        x: 0,
                        y: 0,
                        z: slot as u32,
                    },
                    aspect: w::TextureAspect::All,
                },
                &pixels[offset..offset + len],
                w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
                w::Extent3d {
                    width,
                    height: width,
                    depth_or_array_layers: 1,
                },
            );
            offset += len;
        }
        self.slots[slot] = Some((c.clone(), detail));
    }
}
impl WorkspaceRenderer {
    pub fn new(d: &w::Device, format: w::TextureFormat) -> Self {
        Self {
            history: Default::default(),
            atlases: [
                Atlas::new(d, format, 192, 160),
                Atlas::new(d, format, 384, BATCH),
            ],
        }
    }
    pub fn draw(
        &mut self,
        d: &w::Device,
        q: &w::Queue,
        target: &w::Texture,
        depth: &w::TextureView,
        frame: WorkspaceFrame<'_>,
    ) {
        let WorkspaceFrame {
            ids,
            view,
            content,
            nodes,
            mut printer,
        } = frame;
        let m = Material::default();
        if self.history.len() > ids.len().max(512) * 2 {
            self.history.clear();
        }
        let mut visible: Vec<_> = nodes
            .iter()
            .copied()
            .filter(|n| {
                let delta = n.center - view.target;
                let r = n.size.length() * 0.5;
                (delta.dot(view.right).abs() - r) * view.pixels < target.width() as f32 * 0.5
                    && (delta.dot(view.up).abs() - r) * view.pixels < target.height() as f32 * 0.5
            })
            .collect();
        visible.sort_by(|a, b| a.center.dot(view.eye).total_cmp(&b.center.dot(view.eye)));
        let span = visible
            .iter()
            .map(|n| (n.center - view.target).dot(view.eye).abs() + n.size.length())
            .fold(1., f32::max)
            * 2.;
        let mut groups = [Vec::new(), Vec::new()];
        for n in visible {
            let id = &ids[n.content];
            let detail = density(
                view.projected(n.sheet(view, m)),
                self.history.get(id).copied(),
            );
            if self.history.get(id) != Some(&detail) {
                self.history.insert(id.clone(), detail);
            }
            let large = matches!(detail, ink::Detail::Compact | ink::Detail::Reading);
            groups[usize::from(large)].push(n);
        }
        let mut first = true;
        for (group, atlas) in groups.iter_mut().zip(&mut self.atlases) {
            if group.is_empty() {
                continue;
            }
            atlas.renderer.camera(q, target, view, span);
            // Protect resident pages before admitting misses. A camera move
            // should only rasterize the newcomers when the working set fits.
            let mut used = vec![false; atlas.slots.len()];
            for batch in group.chunks_mut(BATCH) {
                let mut reserved = vec![false; atlas.slots.len()];
                let mut misses = Vec::new();
                for (i, n) in batch.iter_mut().enumerate() {
                    let detail = self.history[&ids[n.content]];
                    if let Some(slot) = atlas.slots.iter().position(|entry| {
                        entry
                            .as_ref()
                            .is_some_and(|(c, d)| *d == detail && *c == content[n.content])
                    }) {
                        used[slot] = true;
                        reserved[slot] = true;
                        n.content = slot;
                    } else {
                        misses.push((i, n.content, detail));
                    }
                }
                for (i, idx, detail) in misses {
                    let slot = atlas
                        .slots
                        .iter()
                        .position(Option::is_none)
                        .or_else(|| used.iter().position(|v| !*v))
                        .or_else(|| reserved.iter().position(|v| !*v))
                        .expect("batch fits atlas");
                    atlas.upload(q, slot, &content[idx], detail, &mut printer);
                    used[slot] = true;
                    reserved[slot] = true;
                    batch[i].content = slot;
                }
                let draws = geometry(batch, &[], view, m, |n, _| n.content as u32);
                let buffer = d.create_buffer_init(&w::util::BufferInitDescriptor {
                    label: None,
                    usage: w::BufferUsages::VERTEX,
                    contents: bytemuck::cast_slice(&draws.vertices),
                });
                let mut encoder = d.create_command_encoder(&Default::default());
                {
                    let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                        color_attachments: &[Some(w::RenderPassColorAttachment {
                            view: &target.create_view(&Default::default()),
                            depth_slice: None,
                            resolve_target: None,
                            ops: w::Operations {
                                load: w::LoadOp::Load,
                                store: w::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                            view: depth,
                            depth_ops: Some(w::Operations {
                                load: if first {
                                    w::LoadOp::Clear(1.)
                                } else {
                                    w::LoadOp::Load
                                },
                                store: w::StoreOp::Store,
                            }),
                            stencil_ops: Some(w::Operations {
                                load: w::LoadOp::Clear(0),
                                store: w::StoreOp::Discard,
                            }),
                        }),
                        ..Default::default()
                    });
                    atlas.renderer.encode(&mut pass, &buffer, &draws);
                    first = false;
                }
                q.submit(Some(encoder.finish()));
            }
        }
    }
}

#[test]
fn exactly_three_densities_with_hysteresis() {
    use ink::Detail::*;
    assert_eq!(density(0., Some(Reading)), Title);
    assert_eq!(density(1., None), Title);
    for (px, lo, hi) in [(194., Title, Compact), (330., Compact, Reading)] {
        assert_eq!(density(px - 1., Some(lo)), lo);
        assert_eq!(density(px, Some(lo)), hi);
        assert_eq!(density(px - 1., Some(hi)), hi);
        assert_eq!(density(px * 0.9, Some(hi)), lo);
    }
}
