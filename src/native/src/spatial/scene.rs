//! Orthographic world geometry. No native window or GPU resources.
use crate::spatial::layout::{self, Layout, Point};
use crate::spatial::spatial_node::{Change, Content, Node, State, View, V};
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Deserialize)]
pub struct Block {
    pub status: Option<String>,
    #[serde(default)]
    pub layer: usize,
    pub parent: Option<String>,
    pub id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub properties: Vec<(String, String)>,
}
#[derive(Deserialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub label: String,
    pub kind: String,
}
#[derive(Clone, Deserialize, Default)]
#[serde(default)]
pub struct Hints {
    pub contextual: bool,
    pub seeds: Vec<String>,
    pub proxies: Vec<(String, String)>,
    pub rolled: Vec<bool>,
    pub guides: Vec<(String, String, String, f32)>,
    pub gap: Option<f32>,
}
impl Hints {
    pub fn gap(&self) -> f32 {
        self.gap.unwrap_or(layout::GAP).clamp(32., 180.)
    }
}
#[derive(Deserialize)]
pub struct Plane {
    #[serde(default)]
    pub hints: Hints,
    #[serde(default)]
    pub layers: Vec<String>,
    pub view: String,
    pub vault: Option<String>,
    pub affinities: Vec<(String, String, f32)>,
    pub session: u64,
    pub path: Vec<String>,
    pub key: String,
    pub blocks: Vec<Block>,
    pub links: Vec<Link>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
impl Rect {
    pub fn between((x, y): (f32, f32), (a, b): (f32, f32)) -> Self {
        Self(x.min(a), y.min(b), (x - a).abs(), (y - b).abs())
    }
    fn contains(self, x: f32, y: f32, p: f32) -> bool {
        x >= self.0 - p && x <= self.0 + self.2 + p && y >= self.1 - p && y <= self.1 + self.3 + p
    }
}

pub struct Label {
    pub area: Rect,
    pub text: String,
    pub size: f32,
    pub threshold: f32,
    pub property: bool,
    pub owner: usize,
}
pub struct Route {
    pub points: Vec<Point>,
    pub kind: String,
    pub ends: [usize; 2],
}
#[derive(Default)]
pub struct Scene {
    pub hints: Hints,
    pub levels: Vec<f32>,
    pub origin: Point,
    pub layout: Layout,
    pub drop_target: Option<Rect>,
    pub drop_z: f32,
    pub session: u64,
    pub selection: BTreeSet<String>,
    pub marquee: Option<Rect>,
    pub hovered: Option<usize>,
    pub key: String,
    pub ids: Vec<String>,
    pub cards: Vec<Rect>,
    pub content: Vec<Content>,
    pub routes: Vec<Route>,
    pub labels: Vec<Label>,
    pub extent: (f32, f32),
}

pub struct Measured {
    pub sizes: Vec<Point>,
    content: Vec<Content>,
}
impl Measured {
    pub fn new(
        plane: &Plane,
        cache: &mut crate::spatial::spatial_node::Measurements,
        canceled: &impl Fn() -> bool,
    ) -> Option<Self> {
        let mut sizes = Vec::with_capacity(plane.blocks.len());
        let mut content = Vec::with_capacity(plane.blocks.len());
        for b in &plane.blocks {
            if canceled() {
                return None;
            }
            let note = Content {
                status: b.status.clone(),
                title: b.title.clone(),
                preview: b.summary.clone(),
                kind: b.kind.clone(),
                properties: std::array::from_fn(|j| {
                    b.properties.get(j).cloned().unwrap_or_default()
                }),
            };

            sizes.push([cache.side(&note); 2]);
            content.push(note);
        }
        Some(Self { sizes, content })
    }
}
impl Scene {
    pub fn toggle(&mut self, index: usize) {
        if let Some(id) = self.ids.get(index).filter(|_| index < self.cards.len()) {
            if !self.selection.remove(id) {
                self.selection.insert(id.clone());
            }
        }
    }
    pub fn include(&mut self, camera: Camera, Rect(x, y, w, h): Rect) {
        for (i, (id, &r)) in self.ids.iter().zip(&self.cards).enumerate() {
            let Rect(a, b, u, v) = camera.bounds_at(r, self.z(i));
            if x < a + u && x + w > a && y < b + v && y + h > b {
                self.selection.insert(id.clone());
            }
        }
    }
    pub fn sample() -> Self {
        let mut s = Self {
            extent: (400., 400.),
            cards: vec![Rect(20., 20., 360., 124.), Rect(20., 256., 360., 124.)],
            routes: vec![Route {
                points: vec![[200., 82.], [200., 318.]],
                ends: [0, 1],
                kind: String::new(),
            }],
            ..Self::default()
        };
        for (i, (x, y, text, owner)) in [
            (42., 45., "Assembly", 0),
            (42., 87., "Base, frame and panel", 0),
            (216., 189., "requires ↓", 2),
            (42., 281., "Materials", 1),
            (42., 323., "Inventory pending", 1),
        ]
        .into_iter()
        .enumerate()
        {
            s.labels.push(Label {
                area: Rect(x, y, 330., 36.),
                text: text.into(),
                size: if i % 3 == 0 { 24. } else { 16. },
                threshold: 0.,
                property: false,
                owner,
            });
        }
        s
    }
    #[cfg(test)]
    pub fn layout(plane: &Plane, layout: Layout) -> Self {
        Self::build(
            plane,
            Measured::new(plane, &mut Default::default(), &|| false).unwrap(),
            layout,
            || false,
        )
        .unwrap()
    }
    pub fn build(
        plane: &Plane,
        measured: Measured,
        mut layout: Layout,
        canceled: impl Fn() -> bool,
    ) -> Option<Self> {
        let mut cards = Vec::new();
        let mut ranges = Vec::new();
        let mut spacing = 0f32;
        // The overview emits contiguous breadth-first levels. Keep the same
        // solver inputs and placement keys used by the isolated plane.
        if plane.layers.is_empty() {
            if plane.blocks.iter().any(|b| b.layer != 0) {
                return None;
            }
            cards = layout::solve(&measured.sizes, plane, &mut layout, &canceled)?;
            ranges.push(0..cards.len());
        } else {
            for layer in 0..plane.layers.len() {
                let start = cards.len();
                let blocks: Vec<_> = plane.blocks[start..]
                    .iter()
                    .take_while(|b| b.layer == layer)
                    .cloned()
                    .collect();
                let sub = Plane {
                    hints: plane.hints.clone(),
                    blocks,
                    layers: vec![],
                    view: plane.layers[layer].clone(),
                    session: plane.session,
                    path: vec![],
                    key: String::new(),
                    vault: None,
                    affinities: plane.affinities.clone(),
                    links: vec![],
                };
                let row = layout::solve(
                    &measured.sizes[start..start + sub.blocks.len()],
                    &sub,
                    &mut layout,
                    &canceled,
                )?;
                let height = row.iter().map(|r| r.1 + r.3).fold(f32::MIN, f32::max)
                    - row.iter().map(|r| r.1).fold(f32::MAX, f32::min);
                spacing = spacing.max(420. + height * 0.45);
                cards.extend(row);
                ranges.push(start..cards.len());
            }
            if cards.len() != plane.blocks.len() {
                return None;
            }
        }
        let middle = plane.layers.len().saturating_sub(1) as f32 * 0.5;
        let levels = plane
            .blocks
            .iter()
            .map(|b| (middle - b.layer as f32) * spacing)
            .collect();
        let ids: Vec<_> = plane.blocks.iter().map(|b| b.id.clone()).collect();
        let index: HashMap<_, _> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.clone(), i))
            .collect();
        let mut s = Self {
            content: measured.content,
            levels,
            hints: plane.hints.clone(),
            cards,
            ids,
            key: plane.key.clone(),
            session: plane.session,
            layout,
            ..Self::default()
        };
        let (mut l, mut t, mut r, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &Rect(x, y, w, h) in &s.cards {
            l = l.min(x);
            t = t.min(y);
            r = r.max(x + w);
            bottom = bottom.max(y + h);
        }
        if !s.cards.is_empty() {
            s.origin = [l - 32., t - 32.];
            s.extent = (r - l + 64., bottom - t + 64.);
        }
        let mut totals = HashMap::new();
        let mut used = HashMap::new();
        for link in &plane.links {
            let mut pair = [&link.from, &link.to];
            pair.sort();
            *totals.entry(pair).or_insert(0) += 1;
        }
        for link in &plane.links {
            if canceled() {
                return None;
            }
            let (Some(&a), Some(&b)) = (index.get(&link.from), index.get(&link.to)) else {
                continue;
            };
            if a == b {
                continue;
            }
            let mut pair = [&link.from, &link.to];
            pair.sort();
            let lane = used.entry(pair).or_insert(0);
            let offset = (*lane as f32 - (totals[&pair] - 1) as f32 * 0.5) * 18.;
            *lane += 1;
            let range = &ranges[plane.blocks[a].layer];
            let cross = !range.contains(&b);
            let points = if cross {
                vec![s.cards[a].center(), s.cards[b].center()]
            } else {
                layout::route(
                    &s.cards[range.clone()],
                    a - range.start,
                    b - range.start,
                    if link.from < link.to { offset } else { -offset },
                )
            };
            if !plane.layers.is_empty() {
                s.routes.push(Route {
                    points,
                    kind: link.kind.clone(),
                    ends: [a, b],
                });
                continue;
            }
            let owner = s.cards.len() + s.routes.len();
            let mut area = None;
            let w = link.label.chars().count() as f32 * 7.6 + 10.;
            // Try a short offset along the segment before dropping a label
            // between two closely spaced square faces.
            'find: for (dx, dy) in [
                (0., -13.),
                (0., -35.),
                (0., 8.),
                (-w * 0.25, -13.),
                (w * 0.25, -13.),
                (0., -58.),
                (0., 32.),
                (-w * 0.5, -25.),
                (w * 0.5, -25.),
                (-w * 0.5, 1.),
                (w * 0.5, 1.),
            ] {
                for segment in points.windows(2) {
                    let [x, y] = segment[0];
                    let [u, v] = segment[1];
                    for f in [0.5, 0.33, 0.67, 0.18, 0.82] {
                        let candidate =
                            Rect(x + (u - x) * f - w / 2. + dx, y + (v - y) * f + dy, w, 24.);
                        if !s.cards.iter().any(|r| candidate.overlaps(*r, 4.))
                            && !s.labels.iter().any(|l| candidate.overlaps(l.area, 4.))
                        {
                            area = Some(candidate);
                            break 'find;
                        }
                    }
                }
            }
            if let Some(area) = area {
                s.labels.push(Label {
                    area,
                    text: link.label.clone(),
                    size: 15.,
                    threshold: 0.78,
                    property: false,
                    owner,
                });
            }
            s.routes.push(Route {
                points,
                kind: link.kind.clone(),
                ends: [a, b],
            });
        }
        Some(s)
    }
    pub fn z(&self, i: usize) -> f32 {
        self.levels.get(i).copied().unwrap_or_default()
    }
    pub fn stacked(&self) -> bool {
        self.levels.first() != self.levels.last()
    }
    pub fn route_point(&self, c: Camera, r: &Route, i: usize) -> Point {
        let [a, b] = r.ends;
        let (start, end) = (self.z(a), self.z(b));
        let z = if start == end {
            start
        } else {
            let j = if i == 0 { a } else { b };
            self.z(j)
                + (self.z(if i == 0 { b } else { a }) - self.z(j)).signum() * self.cards[j].2 * 0.46
        };
        c.at_height(r.points[i], z)
    }
    pub fn node(&self, i: usize, selected: Option<usize>) -> Node {
        let r = self.cards[i];
        let [x, y] = r.center();
        let marked = self.selection.contains(&self.ids[i]);
        let endpoint = selected
            .and_then(|hit| hit.checked_sub(self.cards.len()))
            .and_then(|k| self.routes.get(k))
            .is_some_and(|route| route.ends.contains(&i));
        let state = if marked && self.selection.len() > 1 {
            State::Multi
        } else if marked || selected == Some(i) {
            State::Selected
        } else if endpoint || self.hovered == Some(i) {
            State::Hover
        } else {
            State::Default
        };
        Node {
            content: i,
            center: V(x, -y, self.z(i)),
            size: V(r.2, r.3, r.2 * 0.92),
            yaw: 0.,
            state,
            change: Change::None,
        }
    }
    pub fn fit(&self, size: (u32, u32)) -> Camera {
        if self.stacked() {
            let mut c = Camera::fit(size, self.extent);
            c.angles = (12., 25.);
            let (mut x, mut y, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for (i, card) in self.cards.iter().enumerate() {
                let Rect(u, v, w, h) = c.bounds_at(*card, self.z(i));
                x = x.min(u);
                y = y.min(v);
                r = r.max(u + w);
                b = b.max(v + h);
            }
            let mut fit = Camera::fit(size, (r - x + 100., b - y + 100.));
            fit.angles = c.angles;
            fit.x -= (x - 50.) * fit.scale;
            fit.y -= (y - 50.) * fit.scale;
            return fit;
        }
        let mut c = Camera::fit(size, self.extent);
        c.x -= self.origin[0] * c.scale;
        c.y -= self.origin[1] * c.scale;
        c
    }
    pub fn show_label(&self, owner: usize) -> bool {
        self.routes.len() <= 8
            || (self.cards.len() <= 12
                && self.routes[owner - self.cards.len()].kind != "references")
    }
    pub fn label_clear(&self, c: Camera, label: &Label) -> bool {
        if self.content.is_empty() || c.angles == (0., 90.) {
            return true;
        }
        let r = c.label(label.area);
        !self
            .cards
            .iter()
            .any(|card| c.bounds(*card).overlaps(r, 2.))
    }
    pub fn count(&self) -> usize {
        self.cards.len() + self.routes.len()
    }
    pub fn pick(&self, c: Camera, x: f32, y: f32) -> Option<usize> {
        self.pick_with_focus(c, x, y, None)
    }
    pub fn pick_with_focus(
        &self,
        c: Camera,
        x: f32,
        y: f32,
        selected: Option<usize>,
    ) -> Option<usize> {
        let x = (x - c.x) / c.scale;
        let y = (y - c.y) / c.scale;
        if !self.content.is_empty() {
            let v = c.view(0, 0);
            let origin = v.right * x - v.up * y;
            let hit = (0..self.cards.len())
                .filter_map(|i| {
                    let n = self.node(i, None);
                    let origin = origin + v.eye * (n.center.dot(v.eye) + n.size.length());
                    n.hit(origin, v.eye * (-1.))
                        .map(|t| (i, t - n.size.length() - n.center.dot(v.eye)))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = hit {
                return Some(i);
            }
        }
        if !self.ids.is_empty() {
            if let Some(label) = self.labels.iter().find(|label| {
                label.owner >= self.cards.len()
                    && label.threshold <= c.scale
                    && c.label(label.area).contains(x, y, 0.)
                    && self.label_clear(c, label)
                    && self.emphasis(selected).label(self, label.owner, selected)
            }) {
                return Some(label.owner);
            }
        }
        self.cards
            .iter()
            .position(|r| self.content.is_empty() && r.contains(x, y, 0.))
            .or_else(|| {
                self.routes
                    .iter()
                    .rposition(|r| {
                        (0..r.points.len() - 1).any(|i| {
                            let [a, b] = self.route_point(c, r, i);
                            let [u, v] = self.route_point(c, r, i + 1);
                            let (dx, dy) = (u - a, v - b);
                            let t = (((x - a) * dx + (y - b) * dy)
                                / (dx * dx + dy * dy).max(0.001))
                            .clamp(0., 1.);
                            layout::distance([x, y], [a + t * dx, b + t * dy]) <= 5. / c.scale
                        })
                    })
                    .map(|i| self.cards.len() + i)
            })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub angles: (f32, f32),
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}
impl Camera {
    pub fn view(self, width: u32, height: u32) -> View {
        let mut view = View::orthographic(self.angles.0, self.angles.1, self.scale, V::default());
        let (x, y) = self.world(width as f32 * 0.5, height as f32 * 0.5);
        view.target = view.right * x - view.up * y;
        view
    }
    pub fn project(self, p: Point) -> Point {
        self.at_height(p, 0.)
    }
    pub fn at_height(self, [x, y]: Point, z: f32) -> Point {
        let v = self.view(0, 0);
        let p = V(x, -y, z);
        [v.right.dot(p), -v.up.dot(p)]
    }
    pub fn bounds(self, r: Rect) -> Rect {
        self.bounds_at(r, 0.)
    }
    pub fn bounds_at(self, r: Rect, z: f32) -> Rect {
        let v = self.view(0, 0);
        let extent = |a: V| a.0.abs() * r.2 + a.1.abs() * r.3 + a.2.abs() * r.2 * 0.92;
        Rect::centered(
            self.at_height(r.center(), z),
            [extent(v.right), extent(v.up)],
        )
    }
    pub fn label(self, r: Rect) -> Rect {
        Rect::centered(self.project(r.center()), [r.2, r.3])
    }
    pub fn plane_delta(self, x: f32, y: f32) -> Point {
        let v = self.view(0, 0);
        // A side-on plane has no inverse for vertical motion.
        let dy = if v.eye.2.abs() < 0.08 {
            0.
        } else {
            y / v.eye.2
        };
        [
            (v.right.0 * x + v.right.1 * dy) / self.scale,
            (-v.right.1 * x + v.right.0 * dy) / self.scale,
        ]
    }
    pub fn orbit(&mut self, pivot: (Point, f32), dx: f32, dy: f32) {
        self.look_at(
            pivot,
            (
                (self.angles.0 - dx * 0.35).rem_euclid(360.),
                (self.angles.1 + dy * 0.35).clamp(-90., 90.),
            ),
        );
    }
    pub fn look_at(&mut self, pivot: (Point, f32), angles: (f32, f32)) {
        let [x, y] = self.at_height(pivot.0, pivot.1);
        self.angles = angles;
        let [u, v] = self.at_height(pivot.0, pivot.1);
        self.x += (x - u) * self.scale;
        self.y += (y - v) * self.scale;
    }
    pub fn world(self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.x) / self.scale, (y - self.y) / self.scale)
    }
    pub fn fit((w, h): (u32, u32), (u, v): (f32, f32)) -> Self {
        let scale = (w as f32 / u).min(h as f32 / v).max(0.001);
        Self {
            angles: (0., 90.),
            scale,
            x: (w as f32 - u * scale) / 2.,
            y: (h as f32 - v * scale) / 2.,
        }
    }
    pub fn zoom(&mut self, x: f32, y: f32, factor: f32) {
        let next = (self.scale * factor).clamp(0.001, 6.);
        self.x = x + (self.x - x) * next / self.scale;
        self.y = y + (self.y - y) * next / self.scale;
        self.scale = next;
    }
    pub fn point(self, x: f32, y: f32) -> (f32, f32) {
        (x * self.scale + self.x, y * self.scale + self.y)
    }
}

#[test]
fn selection_excludes_routes_and_adds_intersecting_cards() {
    let mut s = Scene::sample();
    s.ids = vec!["a".into(), "b".into(), "route".into()];
    s.toggle(2);
    assert!(s.selection.is_empty());
    s.toggle(0);
    s.include(
        Camera::fit((400, 400), s.extent),
        Rect::between((55., 299.), (0., 240.)),
    );
    assert_eq!(s.selection.len(), 2);
    s.toggle(1);
    assert_eq!(s.selection.into_iter().collect::<Vec<_>>(), ["a"]);
}
#[test]
fn camera_preserves_world_and_pick() {
    let s = Scene::sample();
    let mut c = Camera::fit((800, 600), s.extent);
    for (y, hit) in [(100., 0), (200., 2), (300., 1)] {
        let (x, y) = c.point(200., y);
        c.zoom(x, y, 1.2);
        assert_eq!(s.pick(c, x, y), Some(hit));
    }
}
#[test]
fn organic_layout_preserves_survivors_and_routes() {
    let mut plane = Plane {
        hints: Default::default(),
        layers: vec![],
        session: 1,
        path: vec![],
        key: "test".into(),
        view: String::new(),
        vault: None,
        affinities: (1..12).map(|i| ("0".into(), i.to_string(), 1.)).collect(),
        blocks: (0..13)
            .map(|i| Block {
                status: None,
                layer: 0,
                id: i.to_string(),
                parent: None,
                title: format!("Note {i}"),
                summary: "a".repeat(i * 20),
                kind: String::new(),
                properties: vec![],
            })
            .collect(),
        links: (1..12)
            .map(|i| Link {
                from: "0".into(),
                to: i.to_string(),
                kind: "requires".into(),
                label: "requires".into(),
            })
            .collect(),
    };
    let mut s = Scene::layout(&plane, Layout::new());
    assert_eq!(s.cards, Scene::layout(&plane, Layout::new()).cards);
    let c = s.fit((1000, 600));
    for (i, r) in s.cards.iter().enumerate() {
        let [x, y] = r.center();
        let (x, y) = c.point(x, y);
        assert_eq!(s.pick(c, x, y), Some(i));
        assert!(s.cards[i + 1..]
            .iter()
            .all(|b| !r.overlaps(*b, layout::GAP - 0.1)));
        for route in &s.routes {
            if !route.ends.contains(&i) {
                assert!(route.points.windows(2).all(|p| !r.blocks(p[0], p[1], 5.)));
            }
        }
    }
    s.layout.get_mut("0").unwrap().pinned = true;
    plane.blocks.reverse();
    plane.blocks.push(Block {
        status: None,
        layer: 0,
        id: "new".into(),
        parent: None,
        title: "New".into(),
        summary: String::new(),
        kind: String::new(),
        properties: vec![],
    });
    plane.blocks[1].summary = "Edited".into();
    let next = Scene::layout(&plane, s.layout.clone());
    for (id, p) in &s.layout {
        assert_eq!(&next.layout[id], p);
    }
    let connected = Scene::layout(&plane, Layout::new());
    plane.affinities.clear();
    let disconnected = Scene::layout(&plane, Layout::new()).layout;
    assert_ne!(disconnected, connected.layout);
}

#[test]
fn routed_edge_detours_around_unrelated_content() {
    let cards = [
        Rect(0., 0., 200., 100.),
        Rect(800., 0., 200., 100.),
        Rect(400., -50., 200., 200.),
    ];
    let path = layout::route(&cards, 0, 1, 0.);
    assert!(path.len() > 2);
    assert_eq!(path[0][0], 200.);
    assert_eq!(path.last().unwrap()[0], 800.);
    assert!(path.windows(2).all(|s| !cards[2].blocks(s[0], s[1], 6.)));
}

#[test]
fn workspace_volume_projection_and_motion() {
    let mut scene = Scene {
        ids: vec!["near".into(), "far".into()],
        cards: vec![Rect(50., 400., 200., 200.), Rect(50., 0., 200., 200.)],
        content: (0..2)
            .map(|i| Content {
                status: None,
                title: i.to_string(),
                kind: "Note".into(),
                preview: String::new(),
                properties: Default::default(),
            })
            .collect(),
        ..Scene::default()
    };
    let mut c = Camera::fit((800, 600), (400., 600.));
    let pivot = scene.cards[0].center();
    let (x, y) = c.point(pivot[0], pivot[1]);
    for angles in [(20., 43.), (0., 0.), (110., -50.), (0., 90.)] {
        c.look_at((pivot, 0.), angles);
        let v = c.view(800, 600);
        let delta = scene.node(0, None).center - v.target;
        assert!((400. + delta.dot(v.right) * c.scale - x).abs() < 0.01);
        assert!((300. - delta.dot(v.up) * c.scale - y).abs() < 0.01);
        assert_eq!(scene.pick(c, x, y), Some(0));
        let [dx, dy] = c.plane_delta(17., -11.);
        let [u, w] = c.project([dx, dy]);
        assert!((u * c.scale - 17.).abs() < 0.001);
        if angles.1 != 0. {
            assert!((w * c.scale + 11.).abs() < 0.001);
        }
    }
    scene.hovered = Some(0);
    assert_eq!(scene.node(0, None).state, State::Hover);
    scene.toggle(0);
    assert_eq!(scene.node(0, None).state, State::Selected);
    scene.toggle(1);
    assert_eq!(scene.node(0, None).state, State::Multi);
}
