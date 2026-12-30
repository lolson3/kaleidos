//! One volume in a right-handed world. XY is the plane and +Z points out of it.
//! Face UV starts at the upper left as seen from outside. The camera never
//! changes the footprint, ports or the location of the reading surface.
mod ink;
pub(crate) use ink::Measurements;
pub(crate) use ink::Printer;
mod render;
pub use render::{Renderer, Scene, WorkspaceFrame, WorkspaceRenderer};

use std::ops::{Add, Mul, Sub};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl V {
    pub const X: Self = Self(1., 0., 0.);
    pub const Z: Self = Self(0., 0., 1.);
    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> Self {
        self * (1. / self.length().max(1e-6))
    }
}
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self(self.0 * b, self.1 * b, self.2 * b)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Top,
    Bottom,
    Front,
    Right,
    Back,
    Left,
}
pub const FACES: [Face; 6] = [
    Face::Top,
    Face::Bottom,
    Face::Front,
    Face::Right,
    Face::Back,
    Face::Left,
];

#[derive(Clone, Copy)]
pub struct Surface {
    pub center: V,
    pub across: V,
    pub down: V,
}
impl Surface {
    pub fn normal(self) -> V {
        self.down.cross(self.across).unit()
    }
    pub fn at(self, u: f32, v: f32) -> V {
        self.center + self.across * (u - 0.5) + self.down * (v - 0.5)
    }
    pub fn corners(self) -> [V; 4] {
        [
            self.at(0., 0.),
            self.at(1., 0.),
            self.at(1., 1.),
            self.at(0., 1.),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Muted,
    Neighbor,
    Default,
    Hover,
    Selected,
    Multi,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    None,
    Add,
    Edit,
    Remove,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Content {
    pub status: Option<String>,
    pub title: String,
    pub kind: String,
    pub preview: String,
    pub properties: [(String, String); 2],
}
#[derive(Clone, Copy)]
pub struct Material {
    pub glass_opacity: f32,
    pub line_px: f32,
    pub tint: [f32; 3],
    pub ink: [f32; 3],
    pub accent: [f32; 3],
    pub inset: f32,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            glass_opacity: 0.072,
            line_px: 1.2,
            tint: [0.095, 0.385, 0.36],
            ink: [0.045, 0.19, 0.18],
            accent: [0.006, 0.32, 0.245],
            inset: 0.033,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Node {
    pub content: usize,
    pub center: V,
    pub size: V,
    pub yaw: f32,
    pub state: State,
    pub change: Change,
}
impl Node {
    fn axes(self) -> [V; 3] {
        let (s, c) = self.yaw.sin_cos();
        [V(c, s, 0.), V(-s, c, 0.), V::Z]
    }
    pub fn face(self, face: Face) -> Surface {
        let [a, b, c] = self.axes();
        let (x, y, z) = (a * self.size.0, b * self.size.1, c * self.size.2);
        let (out, across, down) = match face {
            Face::Top => (z, x, y * -1.),
            Face::Bottom => (z * -1., x, y),
            Face::Front => (y * -1., x, z * -1.),
            Face::Right => (x, y, z * -1.),
            Face::Back => (y, x * -1., z * -1.),
            Face::Left => (x * -1., y * -1., z * -1.),
        };
        Surface {
            center: self.center + out * 0.5,
            across,
            down,
        }
    }
    pub fn sheet(self, view: View, m: Material) -> Surface {
        // A square's extent on each local axis is the sum of the projected
        // camera basis lengths times its side. Respect the tightest bound.
        let side = self
            .axes()
            .into_iter()
            .zip([self.size.0, self.size.1, self.size.2])
            .map(|(axis, len)| {
                len / (view.right.dot(axis).abs() + view.up.dot(axis).abs()).max(1e-6)
            })
            .fold(f32::INFINITY, f32::min)
            * (1. - 2. * m.inset.clamp(0., 0.22));
        Surface {
            center: self.center,
            across: view.right * side,
            down: view.up * (-side),
        }
    }
    pub fn hit(self, origin: V, ray: V) -> Option<f32> {
        let (mut lo, mut hi) = (0.0f32, f32::INFINITY);
        for (axis, len) in self
            .axes()
            .into_iter()
            .zip([self.size.0, self.size.1, self.size.2])
        {
            let d = ray.dot(axis);
            let a = (self.center - origin).dot(axis);
            if d.abs() < 1e-5 {
                if a.abs() > len * 0.5 {
                    return None;
                }
                continue;
            }
            let (u, v) = ((a - len * 0.5) / d, (a + len * 0.5) / d);
            lo = lo.max(u.min(v));
            hi = hi.min(u.max(v));
        }
        (lo <= hi).then_some(lo)
    }
}

#[derive(Clone, Copy)]
pub struct Anchor {
    pub node: usize,
    pub face: Face,
    pub uv: [f32; 2],
}
impl Anchor {
    pub fn resolve(self, nodes: &[Node]) -> (V, V) {
        let f = nodes[self.node].face(self.face);
        (f.at(self.uv[0], self.uv[1]), f.normal())
    }
}
pub struct Connection(pub Anchor, pub Anchor);

#[derive(Clone, Copy)]
pub struct View {
    pub right: V,
    pub up: V,
    pub eye: V,
    pub pixels: f32,
    pub target: V,
}
impl View {
    pub fn orthographic(azimuth: f32, elevation: f32, pixels: f32, target: V) -> Self {
        let (s, c) = azimuth.to_radians().sin_cos();
        let (v, h) = elevation.to_radians().sin_cos();
        let right = V(c, s, 0.);
        let eye = V(s * h, -c * h, v);
        Self {
            right,
            eye,
            up: eye.cross(right),
            pixels,
            target,
        }
    }
    pub fn ray(self, x: f32, y: f32) -> (V, V) {
        (
            self.target + self.eye * 16. + self.right * (x / self.pixels)
                - self.up * (y / self.pixels),
            self.eye * -1.,
        )
    }
    pub fn projected(self, f: Surface) -> f32 {
        let area = f.normal().dot(self.eye).max(0.) * f.across.length() * f.down.length();
        self.pixels * area.sqrt()
    }
}

#[cfg(test)]
mod tests;
