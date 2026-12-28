//! Standalone renderer review. No vault access, saved placements or webview.
use crate::spatial_node::*;
use wgpu as w;
mod window;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn samples() -> Vec<Content> {
    fn sample(title: &str, kind: &str, preview: &str, properties: [(&str, &str); 2]) -> Content {
        Content {
            status: None,
            kind: kind.into(),
            title: title.into(),
            preview: preview.into(),
            properties: properties.map(|(k, v)| (k.into(), v.into())),
        }
    }
    vec![
        sample(
            "Crystal Equipment",
            "Plan",
            "Compare equipment choices and their resource requirements.",
            [("Shard plan", "2,300"), ("Owned", "Unknown")],
        ),
        sample(
            "Crystal Shards",
            "Resource",
            "Estimate the supply available from each route.",
            [("Mixed yield", "1,226"), ("Prif yield", "2,047")],
        ),
        sample(
            "Bowfa Corruption",
            "Upgrade",
            "Check prerequisites before allocating shards to this upgrade.",
            [("Completed", "Unknown"), ("Requires", "Bow")],
        ),
        sample(
            "Bow of Faerdhinen",
            "Equipment",
            "Track the bow separately from its optional upgrade.",
            [("Owned", "Unknown"), ("Route", "Unknown")],
        ),
        sample(
            "Mining",
            "Skill",
            "Compare training methods for the next milestone.",
            [("Target level", "92"), ("XP to target", "3,564,940")],
        ),
        sample(
            "Untrimmed Runecrafting Cape",
            "Goal",
            "Review the order of skill milestones before advancing.",
            [("Eligible", "Unknown"), ("Obtained", "Unknown")],
        ),
    ]
}

#[derive(Clone, Copy)]
enum Mode {
    Single,
    Network,
    States,
    Overlap,
}
struct Lab {
    nodes: Vec<Node>,
    links: Vec<Connection>,
    material: Material,
    angles: (f32, f32),
    zoom: f32,
}
impl Lab {
    fn new(mode: Mode) -> Self {
        let node = |content, center| Node {
            content,
            center,
            size: V(1., 1., 0.92),
            yaw: 0.,
            state: State::Default,
            change: Change::None,
        };
        let link = |i, a, j, b| {
            Connection(
                Anchor {
                    node: i,
                    face: a,
                    uv: if a == Face::Top {
                        [0.83, 0.015]
                    } else if a == Face::Bottom {
                        [0.5, 0.015]
                    } else if a == Face::Right {
                        [0.23, 0.70]
                    } else {
                        [0.5; 2]
                    },
                },
                Anchor {
                    node: j,
                    face: b,
                    uv: if matches!(b, Face::Top | Face::Bottom) {
                        [0.24, 0.015]
                    } else if b == Face::Left {
                        [0.77, 0.70]
                    } else {
                        [0.5; 2]
                    },
                },
            )
        };
        use Face::*;
        let (nodes, links) = match mode {
            Mode::Single => (vec![node(0, V::default())], vec![]),
            Mode::Network => (
                vec![
                    node(0, V(-1.18, 0.85, 0.88)),
                    node(1, V(1.18, 0.85, 0.88)),
                    node(2, V(-0.92, -0.85, -0.88)),
                    node(3, V(1.35, -0.85, -0.88)),
                ],
                vec![
                    link(0, Right, 1, Left),
                    link(0, Bottom, 2, Top),
                    link(2, Right, 3, Left),
                    link(2, Top, 1, Bottom),
                ],
            ),
            Mode::Overlap => (
                vec![node(4, V::default()), node(1, V(0.37, 0.26, -1.3))],
                vec![],
            ),
            Mode::States => (
                [State::Default, State::Hover, State::Selected, State::Multi]
                    .into_iter()
                    .enumerate()
                    .map(|(i, state)| Node {
                        state,
                        ..node(4, V::X * ((i as f32 - 1.5) * 1.22))
                    })
                    .collect(),
                vec![],
            ),
        };
        Self {
            nodes,
            links,
            material: Material::default(),
            angles: (27., 39.),
            zoom: 1.,
        }
    }
    fn proposals(&mut self) {
        for (i, n) in self.nodes.iter_mut().enumerate() {
            n.change = [Change::None, Change::Add, Change::Edit, Change::Remove][i % 4];
        }
    }
    fn set_preset(&mut self, preset: u8) {
        self.angles = match preset {
            1 => (0., 90.),
            3 => (0., 0.),
            _ => (27., 39.),
        };
    }
    fn orbit(&mut self, dx: f32, dy: f32) {
        self.angles.0 = (self.angles.0 - dx * 0.35).rem_euclid(360.);
        self.angles.1 = (self.angles.1 + dy * 0.35).clamp(-90., 90.);
    }
    fn scene(&self, width: u32, height: u32) -> Scene<'_> {
        let center = self
            .nodes
            .iter()
            .fold(V::default(), |sum, n| sum + n.center)
            * (1. / self.nodes.len() as f32);
        let mut view = View::orthographic(self.angles.0, self.angles.1, 1., center);
        let (mut x, mut y, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for n in &self.nodes {
            for face in [Face::Top, Face::Bottom] {
                for p in n.face(face).corners() {
                    let (u, v) = ((p - center).dot(view.right), (p - center).dot(view.up));
                    x = x.min(u);
                    y = y.min(v);
                    r = r.max(u);
                    b = b.max(v);
                }
            }
        }
        view.pixels = 0.43 * self.zoom * (width as f32 / r.max(-x)).min(height as f32 / b.max(-y));
        Scene {
            nodes: &self.nodes,
            connections: &self.links,
            view,
            material: self.material,
        }
    }
}
fn device(
    instance: &w::Instance,
    surface: Option<&w::Surface>,
) -> Result<(w::Adapter, w::Device, w::Queue)> {
    let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
        compatible_surface: surface,
        ..Default::default()
    }))?;
    println!("Node lab {:?}", adapter.get_info().name);
    let (d, q) = pollster::block_on(adapter.request_device(&Default::default()))?;
    Ok((adapter, d, q))
}
pub fn run() -> Result<()> {
    let contents = samples();
    if !std::env::args().any(|s| s == "--node-captures") {
        return window::run(&contents);
    }
    let (_, d, q) = device(&w::Instance::default(), None)?;
    let format = w::TextureFormat::Rgba8UnormSrgb;
    let renderer = Renderer::new(&d, &q, format, &contents);
    let dir = std::env::current_exe()?.with_file_name("node-captures");
    std::fs::create_dir_all(&dir)?;
    let render = |name: &str, scene: Scene<'_>, width: u32, height: u32| -> Result<Vec<u8>> {
        let target = d.create_texture(&w::TextureDescriptor {
            label: None,
            size: w::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format,
            usage: w::TextureUsages::COPY_SRC | w::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        renderer.draw(&d, &q, &target, scene);
        let buffer = d.create_buffer(&w::BufferDescriptor {
            label: None,
            size: (width * height * 4) as u64,
            usage: w::BufferUsages::COPY_DST | w::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = d.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
            },
            target.size(),
        );
        q.submit(Some(encoder.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(w::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        d.poll(w::PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(10)),
        })?;
        rx.recv()??;
        let pixels = buffer.slice(..).get_mapped_range()?.to_vec();
        let mut png = png::Encoder::new(
            std::fs::File::create(dir.join(format!("{name}.png")))?,
            width,
            height,
        );
        png.set_color(png::ColorType::Rgba);
        png.write_header()?.write_image_data(&pixels)?;
        Ok(pixels)
    };
    let capture = |name: &str, lab: &Lab, width, height| {
        render(name, lab.scene(width, height), width, height)
    };
    let mut lab = Lab::new(Mode::Single);
    for (i, name) in ["top", "angled", "side"].into_iter().enumerate() {
        lab.set_preset(i as u8 + 1);
        capture(name, &lab, 832, 800)?;
    }
    lab.set_preset(2);
    lab.orbit(-163., -182.);
    capture("orbit", &lab, 832, 800)?;
    lab.set_preset(2);
    lab.material.glass_opacity = 0.15;
    capture("opacity", &lab, 832, 800)?;
    lab.nodes[0].content = 1;
    capture("tinted", &lab, 832, 800)?;
    lab.set_preset(1);
    lab.nodes[0].content = 5;
    capture("long", &lab, 704, 680)?;
    lab.zoom = 0.56;
    capture("compact", &lab, 512, 512)?;
    lab.zoom = 0.26;
    capture("title", &lab, 512, 512)?;
    let mut group = Lab::new(Mode::States);
    group.set_preset(1);
    capture("states", &group, 1600, 420)?;
    group.proposals();
    capture("proposals", &group, 1600, 420)?;
    let mut network = Lab::new(Mode::Network);
    network.nodes[2].state = State::Selected;
    capture("network", &network, 1472, 1320)?;
    network.set_preset(3);
    capture("network-side", &network, 1024, 810)?;
    network.set_preset(1);
    capture("network-top", &network, 1280, 1050)?;
    let mut pair = Lab::new(Mode::Overlap);
    pair.set_preset(1);
    let first = capture("overlap", &pair, 832, 800)?;
    pair.nodes.reverse();
    let second = capture("reversed", &pair, 832, 800)?;
    if first != second {
        return Err("depth order changed on reversed submission".into());
    }
    pair.nodes.reverse();
    // Keep framing fixed when rendering the reference images. At 82% coverage
    // the exposed strip should match the rear cube down to individual pixels.
    pair.nodes[1].center = V(0.18, 0., -1.3);
    let partial = capture("partial", &pair, 832, 800)?;
    let isolated = |name, index| {
        render(
            name,
            Scene {
                nodes: &pair.nodes[index..=index],
                ..pair.scene(832, 800)
            },
            832,
            800,
        )
    };
    let front = isolated("front", 0)?;
    let rear = isolated("rear", 1)?;
    let boundary = 416. + 0.41 * pair.scene(832, 800).view.pixels;
    let mut ink_pixels = 0;
    for (i, pixel) in partial.as_chunks::<4>().0.iter().enumerate() {
        let x = (i % 832) as f32;
        let y = (i / 832) as f32;
        if (y - 400.).abs() > 300. || (x - boundary).abs() < 2. {
            continue;
        }
        let reference = if x > boundary {
            if pixel[0] < 128 {
                ink_pixels += 1;
            }
            &rear
        } else {
            &front
        };
        if pixel != &reference[i * 4..i * 4 + 4] {
            return Err(format!("incorrect occlusion at {x}, {y}").into());
        }
    }
    if ink_pixels < 10 {
        return Err("exposed text missing".into());
    }
    pair.nodes[1].center = V(0., 0., -1.3);
    let full = capture("full", &pair, 832, 800)?;
    pair.nodes.pop();
    if full != capture("alone", &pair, 832, 800)? {
        return Err("fully covered cube leaked through glass".into());
    }
    println!("Wrote {}", dir.display());
    Ok(())
}
