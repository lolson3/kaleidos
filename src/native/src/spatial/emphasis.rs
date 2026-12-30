//! Disposable visual neighborhood. Neither graph discovery nor placement reads it.
use crate::spatial::scene::Scene;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tier {
    Seed,
    Direct,
    Indirect,
    Surrounding,
    Normal,
}

pub struct Emphasis {
    pub nodes: Vec<Tier>,
    pub edges: Vec<Tier>,
}
impl Emphasis {
    pub fn label(&self, s: &Scene, owner: usize, selected: Option<usize>) -> bool {
        selected == Some(owner)
            || (s.show_label(owner)
                && matches!(
                    self.edges[owner - s.cards.len()],
                    Tier::Normal | Tier::Direct
                ))
    }
}
impl Scene {
    pub fn emphasis(&self, picked: Option<usize>) -> Emphasis {
        use Tier::*;
        let n = self.cards.len();
        let mut nodes = vec![Normal; n];
        let mut edges = vec![Normal; self.routes.len()];
        if !self.hints.contextual {
            return Emphasis { nodes, edges };
        }
        if let Some(i) = picked {
            if i < n {
                nodes[i] = Seed;
            } else if let Some(r) = self.routes.get(i - n) {
                for &j in &r.ends {
                    nodes[j] = Seed;
                }
            }
        }
        if !self.selection.is_empty() || !self.hints.seeds.is_empty() {
            let mut index: HashMap<_, _> = self
                .ids
                .iter()
                .take(n)
                .enumerate()
                .map(|(i, id)| (id, i))
                .collect();
            for (id, p) in &self.hints.proxies {
                if let Some(&i) = index.get(p) {
                    index.insert(id, i);
                }
            }
            for key in self.selection.iter().chain(&self.hints.seeds) {
                if let Some(&i) = index.get(key) {
                    nodes[i] = Seed;
                }
            }
        }
        if !nodes.contains(&Seed) {
            return Emphasis { nodes, edges };
        }
        // Separate passes keep distance independent of route order and cycles.
        for (from, to) in [(Seed, Direct), (Direct, Indirect)] {
            for r in &self.routes {
                let [a, b] = r.ends;
                if nodes[a] == from && nodes[b] == Normal {
                    nodes[b] = to;
                }
                if nodes[b] == from && nodes[a] == Normal {
                    nodes[a] = to;
                }
            }
        }
        for (tier, r) in edges.iter_mut().zip(&self.routes) {
            let ends = r.ends.map(|i| nodes[i]);
            *tier = if ends.contains(&Seed) {
                Direct
            } else if ends.contains(&Direct) {
                Indirect
            } else {
                Surrounding
            };
        }
        for t in &mut nodes {
            if *t == Normal {
                *t = Surrounding;
            }
        }
        Emphasis { nodes, edges }
    }
}

// Blend against the linear workspace clear colour without changing depth ownership.
pub fn stroke(
    kind: &str,
    rolled: bool,
    tier: Tier,
    stacked: bool,
    selected: bool,
) -> ([f32; 3], f32) {
    use Tier::*;
    if selected {
        return ([0.88, 0.31, 0.04], 1.9);
    }
    let (ink, weight) = if rolled {
        ([0.28, 0.18, 0.49], 1.28)
    } else {
        match kind {
            "contains" => ([0.19, 0.40, 0.37], 0.75),
            "depends_on" => ([0.09, 0.25, 0.58], 1.),
            "constrains" => ([0.48, 0.16, 0.32], 1.),
            "references" => ([0.23, 0.38, 0.36], 0.72),
            _ => ([0.035, 0.40, 0.32], 1.),
        }
    };
    let (opacity, width) = match tier {
        Direct | Seed => (0.96, 1.3),
        Indirect => (0.48, 0.84),
        Surrounding => (0.13, 0.52),
        Normal if stacked && kind == "contains" => (0.27, 0.56),
        Normal if stacked => (0.53, 0.72),
        Normal => (0.72, 0.91),
    };
    let rgb = std::array::from_fn(|i| ink[i] * opacity + [0.84, 0.89, 0.88][i] * (1. - opacity));
    (rgb, width * weight)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::scene::{Rect, Route};
    use Tier::*;
    #[test]
    fn distance_scope_and_selection_do_not_mutate_routes() {
        let mut s = Scene {
            cards: vec![Rect(0., 0., 1., 1.); 6],
            ids: (0..6).map(|i| i.to_string()).collect(),
            routes: [[2, 3], [3, 4], [0, 1], [1, 2], [4, 5]]
                .map(|ends| Route {
                    ends,
                    points: vec![],
                    kind: "depends_on".into(),
                })
                .into(),
            ..Default::default()
        };
        s.hints.contextual = true;
        s.hints.seeds.push("nested".into());
        s.hints.proxies.push(("nested".into(), "0".into()));
        let focus = s.emphasis(None);
        assert_eq!(
            focus.nodes,
            [
                Seed,
                Direct,
                Indirect,
                Surrounding,
                Surrounding,
                Surrounding
            ]
        );
        assert_eq!(
            focus.edges,
            [Surrounding, Surrounding, Direct, Indirect, Surrounding]
        );
        s.selection.insert("5".into());
        assert_eq!(
            s.emphasis(None).nodes,
            [Seed, Direct, Indirect, Indirect, Direct, Seed]
        );
        assert_eq!(
            s.emphasis(Some(6)).nodes,
            [Seed, Direct, Seed, Seed, Direct, Seed]
        );
        s.hints.contextual = false;
        assert_eq!(s.emphasis(Some(1)).edges, vec![Normal; 5]);
        assert_eq!(s.routes.len(), 5);
        assert_ne!(
            stroke("contains", false, Direct, true, false),
            stroke("depends_on", true, Direct, true, false)
        );
    }
}
