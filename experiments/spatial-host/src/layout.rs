//! Renderer-independent XY placement. Only measured rectangles and semantic affinities enter.
use crate::scene::{Plane, Rect};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Point = [f32; 2];
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Placement {
    pub center: Point,
    pub pinned: bool,
}
pub type Layout = BTreeMap<String, Placement>;
pub const GAP: f32 = 46.;

impl Rect {
    pub fn centered([x, y]: Point, [w, h]: Point) -> Self {
        Self(x - w / 2., y - h / 2., w, h)
    }
    pub fn center(self) -> Point {
        [self.0 + self.2 / 2., self.1 + self.3 / 2.]
    }
    pub fn overlaps(self, b: Self, gap: f32) -> bool {
        self.0 < b.0 + b.2 + gap
            && b.0 < self.0 + self.2 + gap
            && self.1 < b.1 + b.3 + gap
            && b.1 < self.1 + self.3 + gap
    }
    // Slab intersection in segment coordinates.
    pub fn blocks(self, a: Point, b: Point, p: f32) -> bool {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for (i, min, max) in [
            (0, self.0 - p, self.0 + self.2 + p),
            (1, self.1 - p, self.1 + self.3 + p),
        ] {
            let d = b[i] - a[i];
            if d.abs() < 0.0001 {
                if a[i] < min || a[i] > max {
                    return false;
                }
            } else {
                let (u, v) = ((min - a[i]) / d, (max - a[i]) / d);
                lo = lo.max(u.min(v));
                hi = hi.min(u.max(v));
            }
        }
        lo <= hi
    }
    fn port(self, [x, y]: Point, to: Point) -> Point {
        let (dx, dy) = (to[0] - x, to[1] - y);
        let tx = if dx == 0. {
            f32::INFINITY
        } else {
            (self.0 + if dx > 0. { self.2 } else { 0. } - x) / dx
        };
        let ty = if dy == 0. {
            f32::INFINITY
        } else {
            (self.1 + if dy > 0. { self.3 } else { 0. } - y) / dy
        };
        let t = tx.min(ty);
        [x + t * dx, y + t * dy]
    }
}
pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn cross(a: Point, b: Point, c: Point) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    cross(a, b, c) * cross(a, b, d) < 0. && cross(c, d, a) * cross(c, d, b) < 0.
}
pub fn sizes(plane: &Plane) -> Vec<Point> {
    plane
        .blocks
        .iter()
        .map(|b| {
            let title = b.title.chars().count() as f32;
            let text = b.summary.chars().count() as f32;
            let width = (240. + (title * 3.4).min(94.) + (text * 0.14).min(34.)).min(364.);
            // Reserve the volume's entire top projection for placement and routing.
            [width, width]
        })
        .collect()
}

// Insert high-degree anchors first, then grow the best connected frontier.
// Existing centers are constraints, never seeds for another global simulation.
pub fn solve(
    plane: &Plane,
    layout: &mut Layout,
    canceled: &impl Fn() -> bool,
) -> Option<Vec<Rect>> {
    let gap = plane.hints.gap();
    let size = sizes(plane);
    let n = size.len();
    let ids: BTreeMap<_, _> = plane
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (&b.id, i))
        .collect();
    let mut adj = vec![BTreeMap::new(); n];
    for (a, b, w) in &plane.affinities {
        if let (Some(&i), Some(&j)) = (ids.get(a), ids.get(b)) {
            if i != j && *w > 0. {
                *adj[i].entry(j).or_insert(0.) += w.clamp(0., 5.);
                *adj[j].entry(i).or_insert(0.) += w.clamp(0., 5.);
            }
        }
    }
    // Combine every shallower relationship, including non-primary parents.
    // The ordering of planes makes this a bounded pass even for cyclic input.
    let mut guides = vec![([0., 0.], 0.); n];
    for (id, parent, _, weight) in &plane.hints.guides {
        if let (Some(&i), Some(p)) = (ids.get(id), layout.get(parent)) {
            if !p.center.iter().all(|v| v.is_finite() && v.abs() < 1e6) {
                continue;
            }
            let w = weight.clamp(0., 5.);
            let (sum, total) = &mut guides[i];
            for (v, x) in sum.iter_mut().zip(p.center) {
                *v += x * w;
            }
            *total += w;
        }
    }
    let guides: Vec<_> = guides
        .into_iter()
        .map(|(sum, w)| (w > 0.).then(|| sum.map(|x| x / w)))
        .collect();
    let mut cells = vec![None; n];
    let mut pending: Vec<usize> = ids.values().copied().collect();
    pending.sort_by_key(|&i| !layout.get(&plane.blocks[i].id).is_some_and(|p| p.pinned));
    for &i in &pending {
        if canceled() {
            return None;
        }
        if let Some(p) = layout.get(&plane.blocks[i].id) {
            let r = Rect::centered(p.center, size[i]);
            if p.center.iter().all(|v| v.is_finite() && v.abs() < 1e6)
                && !cells.iter().flatten().any(|&b| r.overlaps(b, gap))
            {
                cells[i] = Some(r);
            }
        }
    }
    pending.retain(|&i| cells[i].is_none());
    let movable = pending.clone();
    let mut edges = Vec::new();
    for (i, links) in adj.iter().enumerate() {
        for &j in links.keys().filter(|&&j| j < i) {
            if let (Some(a), Some(b)) = (cells[i], cells[j]) {
                edges.push((a.center(), b.center()));
            }
        }
    }
    while !pending.is_empty() {
        if canceled() {
            return None;
        }
        let best = pending
            .iter()
            .enumerate()
            .max_by_key(|&(_, &i)| {
                let attached: f32 = adj[i]
                    .iter()
                    .filter(|(j, _)| cells[**j].is_some())
                    .map(|(_, w)| w)
                    .sum();
                (
                    (attached * 100.) as i32,
                    (adj[i].values().sum::<f32>() * 100.) as i32,
                    std::cmp::Reverse(&plane.blocks[i].id),
                )
            })
            .unwrap()
            .0;
        let i = pending.remove(best);
        let neighbors: Vec<_> = adj[i]
            .iter()
            .filter_map(|(&j, &w)| cells[j].map(|r| (j, r.center(), w)))
            .collect();
        let relatives: Vec<_> = cells
            .iter()
            .enumerate()
            .filter(|(j, _)| {
                plane.blocks[i].parent.is_some()
                    && plane.blocks[*j].parent == plane.blocks[i].parent
            })
            .filter_map(|(_, r)| r.map(Rect::center))
            .collect();
        let old = layout.get(&plane.blocks[i].id);
        let anchor = old
            .filter(|p| p.center.iter().all(|v| v.is_finite() && v.abs() < 1e6))
            .map(|p| p.center)
            .or(guides[i])
            .or_else(|| {
                let total: f32 = neighbors.iter().map(|n| n.2).sum();
                (total > 0.).then(|| {
                    std::array::from_fn(|k| {
                        neighbors.iter().map(|n| n.1[k] * n.2).sum::<f32>() / total
                    })
                })
            })
            .or_else(|| relatives.first().copied())
            .unwrap_or([0., 0.]);
        let mut winner = None;
        let mut cost = f32::INFINITY;
        // Score a bounded set of clear seeds before local force relaxation.
        let mut valid = 0;
        for k in 0..(160 + 24 * n) {
            if k % 64 == 0 && canceled() {
                return None;
            }
            let angle = k as f32 * 2.3999631 + i as f32 * 0.71;
            let radius = 104. * (k as f32).sqrt();
            let p = [
                anchor[0] + angle.cos() * radius * 1.22,
                anchor[1] + angle.sin() * radius,
            ];
            let rect = Rect::centered(p, size[i]);
            if cells.iter().flatten().any(|&b| {
                rect.overlaps(
                    b,
                    gap + if neighbors.is_empty() && guides[i].is_none() {
                        155.
                    } else {
                        26.
                    },
                )
            }) {
                continue;
            }
            let mut score = radius * 0.13 + (p[0] * 0.7).hypot(p[1]) * 0.06;
            if let Some(target) = guides[i] {
                score += distance(p, target) * 0.96;
            }
            if old.is_some() {
                score += distance(anchor, p) * 5.;
            }
            if !relatives.is_empty() {
                score += 0.25 * relatives.iter().map(|&q| distance(p, q)).sum::<f32>()
                    / relatives.len() as f32;
            }
            for &(j, q, w) in &neighbors {
                let d = distance(p, q);
                score += (d - (size[i][0] + size[j][0]) * 0.5 - gap - 95.).abs() * w.sqrt();
                if cells
                    .iter()
                    .enumerate()
                    .any(|(k, r)| k != j && r.is_some_and(|b| b.blocks(p, q, 18.)))
                {
                    score += 740.;
                }
                for &(a, b) in &edges {
                    if intersects(p, q, a, b) {
                        score += 500.;
                    }
                }
            }
            if score < cost {
                cost = score;
                winner = Some(rect);
            }
            valid += 1;
            if valid >= 22 || (k == 0 && cost < 1.) {
                break;
            }
        }
        let r = winner.unwrap_or_else(|| {
            Rect(
                cells
                    .iter()
                    .flatten()
                    .map(|b| b.0 + b.2 + gap)
                    .fold(0., f32::max),
                0.,
                size[i][0],
                size[i][1],
            )
        });
        for (_, q, _) in neighbors {
            edges.push((r.center(), q));
        }
        cells[i] = Some(r);
        layout.insert(
            plane.blocks[i].id.clone(),
            Placement {
                center: r.center(),
                pinned: old.is_some_and(|p| p.pinned),
            },
        );
    }
    let mut cards: Vec<_> = cells.into_iter().flatten().collect();
    if movable.is_empty() {
        return Some(cards);
    }
    // Project each bounded XY step immediately. Previously accepted centres
    // (including manual placements) remain immutable, even during insertion.
    for pass in 0..32 {
        let cooling = 1. - pass as f32 / 34.;
        for &i in &movable {
            if canceled() {
                return None;
            }
            let p = cards[i].center();
            let mut force = [0.; 2];
            if let Some(g) = guides[i] {
                for k in 0..2 {
                    force[k] += (g[k] - p[k]) * 0.11;
                }
            }
            for (j, rect) in cards.iter().enumerate() {
                if i == j {
                    continue;
                }
                let q = rect.center();
                let d = distance(p, q).max(0.01);
                let dir = [(p[0] - q[0]) / d, (p[1] - q[1]) / d];
                let clearance = (0..2)
                    .map(|k| ((size[i][k] + size[j][k]) * 0.5 + gap) / dir[k].abs().max(0.001))
                    .fold(f32::INFINITY, f32::min);
                let space = d - clearance;
                let sibling = plane.blocks[i].parent.is_some()
                    && plane.blocks[i].parent == plane.blocks[j].parent;
                let spring = adj[i].get(&j).copied().unwrap_or(0.).sqrt();
                let buffer = if spring > 0. {
                    102.
                } else if sibling {
                    144.
                } else {
                    248.
                };
                let push = (buffer - space).max(0.) * 0.24;
                let pull =
                    (space - 96.).max(0.) * spring * 0.10 / (adj[i].len() as f32).sqrt().max(1.);
                for k in 0..2 {
                    force[k] += dir[k] * (push - pull);
                }
            }
            let scale = cooling * (44. / force[0].hypot(force[1]).max(44.));
            for step in [scale, scale * 0.5, scale * 0.2] {
                let target = [p[0] + force[0] * step, p[1] + force[1] * step];
                let r = Rect::centered(target, size[i]);
                if cards
                    .iter()
                    .enumerate()
                    .all(|(j, &b)| i == j || !r.overlaps(b, gap + 22.))
                {
                    cards[i] = r;
                    break;
                }
            }
        }
    }
    for i in movable {
        layout.get_mut(&plane.blocks[i].id)?.center = cards[i].center();
    }
    Some(cards)
}

// Shortest visible path around inflated rectangles. Most pairs take the direct fast path.
pub fn route(cards: &[Rect], a: usize, b: usize, offset: f32) -> Vec<Point> {
    let (start, end) = (cards[a].center(), cards[b].center());
    let clear = |p, q| {
        !cards
            .iter()
            .enumerate()
            .any(|(i, r)| i != a && i != b && r.blocks(p, q, 11.))
    };
    let d = distance(start, end);
    let shift = |[x, y]: Point| {
        [
            x + offset * (end[1] - start[1]) / d,
            y - offset * (end[0] - start[0]) / d,
        ]
    };
    let (start, end) = if clear(shift(start), shift(end)) {
        (shift(start), shift(end))
    } else {
        (start, end)
    };
    let mut path = vec![start, end];
    if !clear(start, end) {
        let mut points = path.clone();
        for (i, &Rect(x, y, w, h)) in cards.iter().enumerate() {
            if i == a || i == b {
                continue;
            }
            for u in [x - 15., x + w + 15.] {
                for v in [y - 15., y + h + 15.] {
                    points.push([u, v]);
                }
            }
        }
        let mut dist = vec![f32::INFINITY; points.len()];
        let mut prev = vec![0; points.len()];
        let mut done = vec![false; points.len()];
        dist[0] = 0.;
        while let Some(i) = (0..points.len())
            .filter(|&i| !done[i] && dist[i].is_finite())
            .min_by(|&i, &j| {
                (dist[i] + distance(points[i], end))
                    .total_cmp(&(dist[j] + distance(points[j], end)))
            })
        {
            if i == 1 {
                break;
            }
            done[i] = true;
            for j in 1..points.len() {
                if done[j] {
                    continue;
                }
                let d = dist[i] + distance(points[i], points[j]);
                if d < dist[j] && clear(points[i], points[j]) {
                    dist[j] = d;
                    prev[j] = i;
                }
            }
        }
        let mut j = 1;
        path.clear();
        while j != 0 {
            path.push(points[j]);
            j = prev[j];
        }
        path.push(start);
        path.reverse();
    }
    let last = path.len() - 1;
    path[0] = cards[a].port(start, path[1]);
    path[last] = cards[b].port(end, path[last - 1]);
    path
}
