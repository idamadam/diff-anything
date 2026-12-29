//! Letters as Chrome on Linux draws them, to within a hair. Chrome has Skia fill a letter's outline. Skia stands it on a
//! whole dot down the page and a quarter of one across, turns its curves into few lines that end on quarters of a dot, and
//! thickens it a little by how dark its colour is. This does the same without Skia, which would add megabytes.
use std::collections::HashMap;

use anyrender::recording::{FillCommand, GlyphRunCommand, RenderCommand};
use kurbo::{Affine, Rect, Shape};
use peniko::{Blob, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality};
use skrifa::instance::{LocationRef, NormalizedCoord, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};

/// What Chrome builds Skia with on Linux: SK_GAMMA_CONTRAST and SK_GAMMA_EXPONENT in its skia/BUILD.gn.
const CONTRAST: f32 = 0.2;
const GAMMA: f32 = 1.2;

/// One letter: where its dots start from where it stands, how many there are, and how full each is.
struct Letter { left: i32, top: i32, wide: u32, tall: u32, dots: Vec<u8> }

/// The font, how it is varied, its size and its slant.
type Face = (u64, u32, Vec<i16>, [u32; 3]);

/// What was drawn before: for each face its letters, by which it is and the quarter of a dot it stands on.
#[derive(Default)]
pub struct Letters(HashMap<Face, HashMap<(u32, u8), Option<Letter>>>);

impl Letters {
    /// The same words as a picture of them, or none where Chrome would not do it this way: turned, very large, in a font
    /// with colours of its own, or filled with more than a colour.
    pub fn drawn(&mut self, run: &GlyphRunCommand) -> Option<RenderCommand> {
        let anyrender::Paint::Solid(colour) = &run.brush else { return None };
        let [a, b, c, d, e, f] = run.transform.as_coeffs();
        if b != 0.0 || c != 0.0 || a <= 0.0 || d <= 0.0 || !matches!(run.style, peniko::Style::Fill(_)) || run.embolden != kurbo::Vec2::ZERO { return None; }
        let own = run.glyph_transform.unwrap_or_default().as_coeffs();
        if own[1] != 0.0 || own[3] <= 0.0 || own[4] != 0.0 || own[5] != 0.0 { return None; }
        let size = run.font_size as f64 * d * own[3];
        // Skia fills a letter larger than this on the page itself.
        if !(0.0..=256.0).contains(&size) { return None; }
        let shape = [size as f32, (own[0] * a / (own[3] * d)) as f32, (own[2] * a / (own[3] * d)) as f32];
        let font = FontRef::from_index(run.font_data.data.data(), run.font_data.index).ok()?;
        if font.colr().is_ok() || font.cbdt().is_ok() || font.sbix().is_ok() || font.svg().is_ok() { return None; }

        let known = self.0.entry((run.font_data.data.id(), run.font_data.index, run.normalized_coords.clone(), shape.map(f32::to_bits))).or_default();
        let mut placed = Vec::with_capacity(run.glyphs.len());
        for glyph in &run.glyphs {
            let (x, y) = (glyph.x as f64 * a + e + 0.125, (glyph.y as f64 * d + f + 0.5).floor());
            let quarter = ((x - x.floor()) * 4.0) as u8;
            let key = (glyph.id, quarter);
            known.entry(key).or_insert_with(|| letter(&font, &run.normalized_coords, glyph.id, shape, quarter));
            placed.push((key, x.floor() as i32, y as i32));
        }
        let all: Vec<_> = placed.iter().filter_map(|(key, x, y)| known[key].as_ref().map(|l| (l, x + l.left, y + l.top))).collect();
        let (left, top) = (all.iter().map(|l| l.1).min()?, all.iter().map(|l| l.2).min()?);
        let (right, bottom) = (all.iter().map(|l| l.1 + l.0.wide as i32).max()?, all.iter().map(|l| l.2 + l.0.tall as i32).max()?);
        let (wide, tall) = ((right - left) as usize, (bottom - top) as usize);

        let [red, green, blue, alpha] = colour.components;
        let thicker = thicker([red, green, blue]);
        let mut full = vec![0u8; wide * tall];
        for (letter, x, y) in all {
            for (row, line) in letter.dots.chunks_exact(letter.wide as usize).enumerate() {
                let at = (y - top) as usize * wide + row * wide + (x - left) as usize;
                for (to, dot) in full[at..].iter_mut().zip(line) {
                    let (one, two) = (*to as u32, thicker[*dot as usize] as u32);
                    *to = (one + two - (one * two + 127) / 255) as u8;
                }
            }
        }
        let [red, green, blue] = [red, green, blue].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        let alpha = alpha * run.brush_alpha;
        let faint: [u8; 256] = std::array::from_fn(|dot| (dot as f32 * alpha).round() as u8);
        let mut dots = vec![0; full.len() * 4];
        for (to, dot) in dots.as_chunks_mut::<4>().0.iter_mut().zip(&full) { *to = [red, green, blue, faint[*dot as usize]]; }
        let image = ImageData { data: Blob::from(dots), format: ImageFormat::Rgba8, alpha_type: ImageAlphaType::Alpha, width: wide as u32, height: tall as u32 };
        Some(RenderCommand::Fill(FillCommand {
            fill: peniko::Fill::NonZero,
            transform: Affine::translate((left as f64, top as f64)),
            brush: anyrender::Paint::Image(ImageBrush::new(image).with_quality(ImageQuality::Low)),
            brush_transform: None,
            shape: Rect::new(0.0, 0.0, wide as f64, tall as f64).into_path(0.1),
            anti_aliasing: Default::default(),
        }))
    }
}

fn letter(font: &FontRef, coords: &[i16], id: u32, [size, across, slant]: [f32; 3], quarter: u8) -> Option<Letter> {
    let coords: Vec<_> = coords.iter().map(|c| NormalizedCoord::from_bits(*c)).collect();
    let mut pen = Pen { across, slant, over: quarter as f32 / 4.0, ..Default::default() };
    font.outline_glyphs().get(GlyphId::new(id))?.draw(DrawSettings::unhinted(Size::new(size), LocationRef::new(&coords)), &mut pen).ok()?;
    let ends = || pen.lines.iter().flatten();
    let least = |at: usize| ends().map(|p| p[at]).reduce(f32::min);
    let most = |at: usize| ends().map(|p| p[at]).reduce(f32::max);
    let (left, top) = (least(0)?.floor(), least(1)?.floor());
    let (wide, tall) = ((most(0)?.ceil() - left).max(1.0) as usize, (most(1)?.ceil() - top).max(1.0) as usize);
    // Each line adds what it covers to the dots it crosses, and all of its height to those right of it: a sum along the
    // row then says how full each dot is.
    let mut sums = vec![0f32; (wide + 2) * tall];
    for [from, to] in &pen.lines {
        let way = if from[1] < to[1] { 1.0 } else { -1.0 };
        let (from, to) = if way > 0.0 { (from, to) } else { (to, from) };
        let slope = (to[0] - from[0]) / (to[1] - from[1]);
        for row in (from[1] - top) as usize..((to[1] - top).ceil() as usize).min(tall) {
            let (y0, y1) = ((top + row as f32).max(from[1]), (top + row as f32 + 1.0).min(to[1]));
            if y1 <= y0 { continue; }
            let at = |y: f32| (from[0] + (y - from[1]) * slope - left).clamp(0.0, wide as f32);
            let (x0, x1) = (at(y0).min(at(y1)), at(y0).max(at(y1)));
            let line = &mut sums[row * (wide + 2)..][..wide + 2];
            // The share of this piece's height that is left of a place, added up from the left edge to it.
            let gone = |x: f32| if x <= x0 { 0.0 } else if x >= x1 { x - (x0 + x1) / 2.0 } else { (x - x0) * (x - x0) / (2.0 * (x1 - x0)) };
            let (mut before, mut last) = (0.0, 0.0);
            for dot in x0 as usize..(x1.ceil() as usize + 1).min(wide + 2) {
                let full = gone(dot as f32 + 1.0) - before;
                before += full;
                line[dot] += way * (y1 - y0) * (full - last);
                last = full;
            }
        }
    }
    let dots = sums.chunks_exact(wide + 2).flat_map(|line| line[..wide].iter().scan(0.0, |sum, dot| { *sum += dot; Some((sum.abs().min(1.0) * 255.0).round() as u8) })).collect();
    Some(Letter { left: left as i32, top: top as i32, wide: wide as u32, tall: tall as u32, dots })
}

/// How full a dot of a letter in this colour ends up, for how full its outline makes it: SkMaskGamma in Skia.
fn thicker(colour: [f32; 3]) -> [u8; 256] {
    let [r, g, b] = colour.map(|c| c.clamp(0.0, 1.0).powf(GAMMA));
    let light = (r * 0.2126 + g * 0.7152 + b * 0.0722).powf(1.0 / GAMMA);
    // Skia keeps eight of these, by the first three bits of how light the colour is.
    let bits = ((light * 255.0).round() as u32) >> 5;
    let own = ((bits << 5) | (bits << 2) | (bits >> 1)) as f32 / 255.0;
    let ground = 1.0 - own;
    let (own_light, ground_light) = (own.powf(GAMMA), ground.powf(GAMMA));
    let contrast = CONTRAST * ground_light;
    std::array::from_fn(|dot| {
        let dot = dot as f32 / 255.0;
        let full = dot + (1.0 - dot) * contrast * dot;
        let out = if (ground - own).abs() < 1.0 / 256.0 { full } else {
            ((own_light * full + ground_light * (1.0 - full)).powf(1.0 / GAMMA) - ground) / (own - ground)
        };
        (out * 255.0 + 0.5).clamp(0.0, 255.0) as u8
    })
}

type Spot = [f32; 2];

/// Turns an outline into lines as Skia does: SkAnalyticEdge.cpp and SkEdge.cpp.
#[derive(Default)]
struct Pen { across: f32, slant: f32, over: f32, start: Spot, at: Spot, lines: Vec<[Spot; 2]> }

impl Pen {
    fn spot(&self, x: f32, y: f32) -> Spot { [x * self.across - y * self.slant + self.over, -y] }

    fn line(&mut self, from: Spot, to: Spot) {
        let [from, to] = [from, to].map(|[x, y]| [x, (y * 4.0 + 0.5).floor() / 4.0]);
        if from[1] != to[1] { self.lines.push([from, to]); }
    }

    /// In how many halvings Skia follows a curve this far from straight, in dots.
    fn halvings(x: f32, y: f32) -> u32 {
        let (x, y) = ((x.abs() * 256.0) as u32, (y.abs() * 256.0) as u32);
        let far = (x.max(y) + x.min(y) / 2 + 16) >> 5;
        (32 - far.leading_zeros()) / 2
    }

    fn cubic(&mut self, p: [Spot; 4]) {
        let off = |at: usize| {
            let [a, b, c, d] = p.map(|p| p[at]);
            let (one, two) = ((8.0 * a - 15.0 * b + 6.0 * c + d) * 19.0 / 512.0, (a + 6.0 * b - 15.0 * c + 8.0 * d) * 19.0 / 512.0);
            one.abs().max(two.abs())
        };
        let steps = 1 << (Self::halvings(off(0), off(1)) + 1).min(6);
        let mut from = p[0];
        for step in 1..=steps {
            let (t, u) = (step as f32 / steps as f32, 1.0 - step as f32 / steps as f32);
            let to = if step == steps { p[3] } else { [0, 1].map(|at| u * u * u * p[0][at] + 3.0 * u * u * t * p[1][at] + 3.0 * u * t * t * p[2][at] + t * t * t * p[3][at]) };
            self.line(from, to);
            from = to;
        }
    }

    fn quad(&mut self, p: [Spot; 3]) {
        let off = |at: usize| (2.0 * p[1][at] - p[0][at] - p[2][at]) / 4.0;
        let steps = 1 << Self::halvings(off(0), off(1)).clamp(1, 6);
        let mut from = p[0];
        for step in 1..=steps {
            let (t, u) = (step as f32 / steps as f32, 1.0 - step as f32 / steps as f32);
            let to = if step == steps { p[2] } else { [0, 1].map(|at| u * u * p[0][at] + 2.0 * u * t * p[1][at] + t * t * p[2][at]) };
            self.line(from, to);
            from = to;
        }
    }
}

fn between(a: Spot, b: Spot, t: f32) -> Spot { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.spot(x, y);
        self.at = self.start;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let to = self.spot(x, y);
        self.line(self.at, to);
        self.at = to;
    }
    // Skia first cuts a curve where it turns from going up to going down.
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let p = [self.at, self.spot(cx, cy), self.spot(x, y)];
        self.at = p[2];
        let turn = (p[0][1] - p[1][1]) / (p[0][1] - 2.0 * p[1][1] + p[2][1]);
        if turn > 0.0 && turn < 1.0 {
            let (a, b) = (between(p[0], p[1], turn), between(p[1], p[2], turn));
            let mid = between(a, b, turn);
            self.quad([p[0], [a[0], mid[1]], mid]);
            self.quad([mid, [b[0], mid[1]], p[2]]);
        } else { self.quad(p); }
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let mut p = [self.at, self.spot(ax, ay), self.spot(bx, by), self.spot(x, y)];
        self.at = p[3];
        let [y0, y1, y2, y3] = p.map(|p| p[1]);
        let (a, b, c) = (y3 - y0 + 3.0 * (y1 - y2), 2.0 * (y0 - 2.0 * y1 + y2), y1 - y0);
        let root = (b * b - 4.0 * a * c).max(0.0).sqrt();
        let q = -0.5 * (b + if b < 0.0 { -root } else { root });
        let mut turns: Vec<f32> = [q / a, c / q].into_iter().filter(|t| *t > 0.0 && *t < 1.0).collect();
        turns.sort_by(f32::total_cmp);
        let mut done = 0.0;
        for turn in turns {
            let t = (turn - done) / (1.0 - done);
            if t <= 0.0 { continue; }
            let (a, b, c) = (between(p[0], p[1], t), between(p[1], p[2], t), between(p[2], p[3], t));
            let (d, e) = (between(a, b, t), between(b, c, t));
            let mid = between(d, e, t);
            self.cubic([p[0], a, [d[0], mid[1]], mid]);
            p = [mid, [e[0], mid[1]], c, p[3]];
            done = turn;
        }
        self.cubic(p);
    }
    fn close(&mut self) {
        self.line(self.at, self.start);
        self.at = self.start;
    }
}
