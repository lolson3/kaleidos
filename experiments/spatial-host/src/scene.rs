// A fixed orthographic sample, in world units. No window or GPU types.
#[derive(Clone, Copy)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);

pub const EQUIPMENT: Rect = Rect(20., 20., 360., 124.);
pub const RESOURCE: Rect = Rect(20., 256., 360., 124.);
pub const LINK: Rect = Rect(198., 82., 4., 236.);
pub const LABELS: [&str; 5] = [
    "Crystal Equipment",
    "Bowfa · corruption · armour",
    "requires ↓",
    "Crystal Shards",
    "Plan ≈ 2,300 · balance unknown",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Equipment,
    Shards,
    Requires,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}
impl Camera {
    pub fn fit(w: u32, h: u32) -> Self {
        let scale = w.min(h) as f32 / 400.;
        Self {
            scale,
            x: (w as f32 - 400. * scale) / 2.,
            y: (h as f32 - 400. * scale) / 2.,
        }
    }
    pub fn point(self, x: f32, y: f32) -> (f32, f32) {
        (x * self.scale + self.x, y * self.scale + self.y)
    }
    pub fn pick(self, x: f32, y: f32) -> Option<Hit> {
        if self.scale == 0. {
            return None;
        }
        let x = (x - self.x) / self.scale;
        let y = (y - self.y) / self.scale;
        for (Rect(a, b, w, h), hit) in [(EQUIPMENT, Hit::Equipment), (RESOURCE, Hit::Shards)] {
            if x >= a && x <= a + w && y >= b && y <= b + h {
                return Some(hit);
            }
        }
        ((x - 200.).abs() <= 6. / self.scale + 2. && (144.0..256.0).contains(&y))
            .then_some(Hit::Requires)
    }
}
#[test]
fn picks_nearest_face_before_link_at_different_scales() {
    for (w, h) in [(700, 640), (200, 360), (1050, 960)] {
        let c = Camera::fit(w, h);
        for (x, y, want) in [
            (200., 100., Some(Hit::Equipment)),
            (200., 200., Some(Hit::Requires)),
            (200., 300., Some(Hit::Shards)),
            (10., 10., None),
        ] {
            let (x, y) = c.point(x, y);
            assert_eq!(c.pick(x, y), want);
        }
    }
    assert_eq!(Camera::fit(0, 0).pick(0., 0.), None);
}
