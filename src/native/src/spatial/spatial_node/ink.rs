//! Fixed-resolution, face-local ink. Shape once per content revision and
//! density, never at the current screen angle. Layers share the same UVs.
use super::Content;
use cosmic_text::{
    Attrs, Buffer, Color, Ellipsize, EllipsizeHeightLimit, Family, FontSystem, Metrics, Shaping,
    SwashCache, Weight,
};
pub const SIZE: usize = 768;
pub const LEVELS: u32 = 4;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Detail {
    Title,
    Compact,
    Reading,
}
pub(super) const TEXT: [Detail; 3] = [Detail::Title, Detail::Compact, Detail::Reading];
pub const PAGES: u32 = TEXT.len() as u32;
const DARK: [u8; 3] = [22, 51, 53];
const BODY: [u8; 3] = [59, 80, 82];
const TEAL: [u8; 3] = [14, 112, 95];
const SUB: [u8; 3] = [79, 103, 103];
// Premultiply in linear space so mip filtering cannot introduce a paper fringe.
fn linear(rgb: [u8; 3]) -> [u8; 3] {
    rgb.map(|v| {
        let c = v as f32 / 255.;
        let l = if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        };
        (l * 255.).round() as u8
    })
}

pub(crate) struct Printer<'a> {
    pub fonts: &'a mut FontSystem,
    pub cache: &'a mut SwashCache,
}
struct Page(Vec<u8>, usize);
impl Page {
    fn new(size: usize) -> Self {
        Self(vec![0; size * size * 4], size)
    }
    fn paint(&mut self, p: usize, rgb: [u8; 3], a: u8) {
        let a = u32::from(a);
        for (dst, src) in self.0[p..p + 4]
            .iter_mut()
            .zip(rgb.into_iter().chain([255]))
        {
            *dst = ((a * u32::from(src) + (255 - a) * u32::from(*dst) + 127) / 255) as u8;
        }
    }
    fn rule(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        let color = linear(color);
        let [x, y, w, h] = [x, y, w, h].map(|v| v * self.1 / SIZE);
        for row in y..y + h {
            for col in x..x + w {
                let pos = (row * self.1 + col) * 4;
                self.paint(pos, color, 255);
            }
        }
    }
    fn append(mut self, out: &mut Vec<u8>) {
        let mut width = self.1;
        for level in 0..LEVELS {
            out.extend_from_slice(&self.0);
            if level + 1 == LEVELS {
                break;
            }
            for y in 0..width / 2 {
                for x in 0..width / 2 {
                    for c in 0..4 {
                        let start = (y * 2 * width + x * 2) * 4 + c;
                        let a = &self.0[start..];
                        let b = &a[4 * width..];
                        let sum = a[0] as u16 + a[4] as u16 + b[0] as u16 + b[4] as u16;
                        self.0[(y * (width / 2) + x) * 4 + c] = (sum / 4) as u8;
                    }
                }
            }
            width /= 2;
            self.0.truncate(width * width * 4);
        }
    }
}

type Style = (f32, f32, u16, [u8; 3]);
const TITLE: Style = (66., 81., 600, DARK);
const PREVIEW: Style = (36., 49., 400, BODY);
const KEY: Style = (29., 38., 600, SUB);
const VALUE: Style = (40., 56., 600, DARK);

// The last argument is the field's share of the 124 extra world units.
// Use exactly the same wrapped title height to position the preview in both passes.
fn reading_fields(c: &Content, mut field: impl FnMut(&str, [usize; 4], Style, f32) -> usize) {
    let used = field(&c.title, [52, 130, 664, 168], TITLE, 80.);
    let y = 130 + used + 29;
    field(&c.preview, [56, y, 656, 556 - y], PREVIEW, 32.);

    for (i, (key, value)) in c.properties.iter().enumerate() {
        let x = 56 + i * 338;
        field(&key.to_uppercase(), [x, 610, 318, 44], KEY, 3.);
        field(value, [x, 650, 318, 70], VALUE, 3.);
    }
}

fn shape(
    fonts: &mut FontSystem,
    text: &str,
    w: usize,
    h: usize,
    style: Style,
    ratio: f32,
) -> Buffer {
    let (em, line, weight, _) = style;
    let (em, line) = (em * ratio, line * ratio);
    let mut buf = Buffer::new(fonts, Metrics::new(em, line));
    buf.set_size(Some(w as f32), Some(h as f32));
    buf.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(
        (h as f32 / line).floor().max(1.) as usize,
    )));
    buf.set_text(
        text,
        &Attrs::new()
            .family(Family::Name("Segoe UI"))
            .weight(Weight(weight)),
        Shaping::Advanced,
        None,
    );
    buf.shape_until_scroll(fonts, false);

    buf
}

// Fraction of available line space occupied at the reference reading scale.
fn coverage(fonts: &mut FontSystem, text: &str, w: usize, h: usize, style: Style) -> (f32, usize) {
    let buf = shape(fonts, text, w, h, style, 1.);
    let mut width = 0.;
    let mut height = 0.;
    for run in buf.layout_runs() {
        width += run.line_w.min(w as f32);
        height = run.line_top + run.line_height;
    }
    let lines = (h as f32 / style.1).floor();
    (
        (width / (w as f32 * lines)).clamp(0., 1.),
        height.ceil() as usize,
    )
}

#[derive(Default)]
pub(crate) struct Measurements {
    fonts: Option<FontSystem>,
    cache: std::collections::HashMap<Content, f32>,
}
impl Measurements {
    pub fn side(&mut self, c: &Content) -> f32 {
        if let Some(side) = self.cache.get(c) {
            return *side;
        }
        let fonts = self.fonts.get_or_insert_with(FontSystem::new);
        let mut side = 240.;
        reading_fields(c, |text, [_, _, w, h], style, budget| {
            let (fraction, used) = coverage(fonts, text, w, h, style);
            side += fraction * budget;
            used
        });
        let side = side.ceil().min(364.);
        if self.cache.len() >= 2048 {
            self.cache.clear();
        }
        self.cache.insert(c.clone(), side);
        side
    }
}

impl Printer<'_> {
    pub(super) fn raster(&mut self, c: &Content, detail: Detail, size: usize) -> Vec<u8> {
        let mut out = Vec::new();
        self.reading(c, detail, size).append(&mut out);
        out
    }
    fn field(&mut self, page: &mut Page, text: &str, rect: [usize; 4], style: Style) -> usize {
        let ratio = page.1 as f32 / SIZE as f32;
        let [x, y, w, h] = rect.map(|v| v * page.1 / SIZE);
        let ink = style.3;
        let mut buf = shape(self.fonts, text, w, h, style, ratio);
        let used = buf
            .layout_runs()
            .map(|r| r.line_top + r.line_height)
            .last()
            .unwrap_or_default();
        let rgb = linear(ink);
        buf.draw(
            self.fonts,
            self.cache,
            Color::rgb(ink[0], ink[1], ink[2]),
            |ix, iy, iw, ih, color| {
                for dy in iy..iy + ih as i32 {
                    for dx in ix..ix + iw as i32 {
                        if dx < 0 || dy < 0 || dx as usize >= w || dy as usize >= h {
                            continue;
                        }
                        let p = ((y + dy as usize) * page.1 + x + dx as usize) * 4;
                        page.paint(p, rgb, color.a());
                    }
                }
            },
        );
        (used / ratio).ceil() as usize
    }

    fn reading(&mut self, c: &Content, detail: Detail, size: usize) -> Page {
        let mut p = Page::new(size);
        if detail == Detail::Title {
            self.field(
                &mut p,
                &c.title,
                [36, 98, 696, 584],
                (110., 137., 600, DARK),
            );
            return p;
        }
        p.rule(56, 68, 24, 24, TEAL);
        self.field(
            &mut p,
            &c.kind.to_uppercase(),
            [102, 48, 545, 72],
            if detail == Detail::Compact {
                (47., 60., 600, TEAL)
            } else {
                (32., 44., 600, TEAL)
            },
        );
        if detail == Detail::Compact {
            self.field(
                &mut p,
                &c.title,
                [52, 193, 664, 342],
                (84., 103., 600, DARK),
            );
            if let Some(status) = c.status.as_deref() {
                self.field(&mut p, status, [56, 550, 658, 148], (49., 65., 500, SUB));
            }
        } else {
            reading_fields(c, |text, rect, style, _| {
                self.field(&mut p, text, rect, style)
            });
        }
        p
    }
}

pub fn pages(content: &[Content]) -> Vec<u8> {
    let mut printer = Printer {
        fonts: &mut FontSystem::new(),
        cache: &mut SwashCache::new(),
    };
    let mut out = Vec::new();
    for c in content {
        for detail in TEXT {
            printer.reading(c, detail, SIZE).append(&mut out);
        }
    }
    out
}

#[test]
fn blank_texels_stay_transparent_through_filtering() {
    let mut page = Page::new(SIZE);
    page.rule(56, 68, 24, 24, TEAL);
    let mut pixels = Vec::new();
    page.append(&mut pixels);
    let mut offset = 0;
    for level in 0..LEVELS {
        let width = SIZE >> level;
        assert_eq!(&pixels[offset..offset + 4], &[0; 4]);
        let mark = offset + ((72 >> level) * width + (64 >> level)) * 4;
        assert_eq!(pixels[mark + 3], 255);
        offset += width * width * 4;
    }
}

#[test]
fn only_the_requested_fields_change_each_page() {
    let mut printer = Printer {
        fonts: &mut FontSystem::new(),
        cache: &mut SwashCache::new(),
    };
    let mut note = Content {
        title: "Network services".into(),
        kind: "Component".into(),
        status: None,
        preview: "Public endpoint".into(),
        properties: Default::default(),
    };
    let mut draw = |c: &Content, d| printer.reading(c, d, 192).0;
    let title = draw(&note, Detail::Title);
    let compact = draw(&note, Detail::Compact);
    let full = draw(&note, Detail::Reading);
    note.preview = "New excerpt".into();
    note.properties[0] = ("Owner".into(), "Review team".into());
    assert!(draw(&note, Detail::Reading) != full);
    assert!(draw(&note, Detail::Compact) == compact);
    note.status = Some("In review".into());
    assert!(draw(&note, Detail::Compact) != compact);
    note.kind = "Service".into();
    assert!(draw(&note, Detail::Title) == title);
    note.title = "Network storage".into();
    assert!(draw(&note, Detail::Title) != title);
}
