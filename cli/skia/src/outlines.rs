//! Letters as Chrome shapes them. Chrome reads a font's outlines with Fontations and fills them itself. The Skia that is
//! there ready built has FreeType do both, which comes out up to a third of a shade different along the curves. A typeface
//! made of outlines goes through the same code as Chrome's.
use std::collections::HashMap;

use skia_safe::utils::CustomTypefaceBuilder;
use skia_safe::{FontMetrics, PathBuilder, Typeface};
use skrifa::instance::{LocationRef, NormalizedCoord, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{GlyphId, MetadataProvider};

/// Every letter used so far of one font. A typeface cannot grow, so a new letter makes a new one.
#[derive(Default)]
struct Face {
    glyphs: Vec<u32>,
    made: Option<Typeface>,
}

#[derive(Default)]
pub struct Outlines(HashMap<(u64, u32, Vec<i16>), Face>);

impl Outlines {
    /// A typeface with these glyphs in it, or none for a font that is more than outlines, such as one with emoji.
    pub fn typeface(&mut self, font: &peniko::FontData, coords: &[i16], wanted: &[anyrender::Glyph]) -> Option<Typeface> {
        let face = self.0.entry((font.data.id(), font.index, coords.to_vec())).or_default();
        let new: Vec<u32> = wanted.iter().map(|g| g.id).filter(|id| !face.glyphs.contains(id)).collect();
        if new.is_empty() && face.made.is_some() { return face.made.clone(); }
        let read = skrifa::FontRef::from_index(font.data.data(), font.index).ok()?;
        if read.colr().is_ok() || read.cbdt().is_ok() || read.sbix().is_ok() || read.svg().is_ok() { return None; }
        face.glyphs.extend(new);
        face.glyphs.sort();
        face.glyphs.dedup();
        let coords: Vec<_> = coords.iter().map(|c| NormalizedCoord::from_bits(*c)).collect();
        let em = 1.0 / read.head().ok()?.units_per_em() as f32;
        let mut builder = CustomTypefaceBuilder::new();
        builder.set_metrics(&FontMetrics::default(), None);
        let all = read.outline_glyphs();
        for id in &face.glyphs {
            let mut pen = Pen(PathBuilder::new(), em);
            if let Some(glyph) = all.get(GlyphId::new(*id)) {
                glyph.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::new(&coords)), &mut pen).ok()?;
            }
            builder.set_glyph(*id as u16, 0.0, &pen.0.detach());
        }
        face.made = builder.detach();
        face.made.clone()
    }
}

struct Pen(PathBuilder, f32);
impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) { self.0.move_to((x * self.1, -y * self.1)); }
    fn line_to(&mut self, x: f32, y: f32) { self.0.line_to((x * self.1, -y * self.1)); }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) { self.0.quad_to((cx * self.1, -cy * self.1), (x * self.1, -y * self.1)); }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) { self.0.cubic_to((ax * self.1, -ay * self.1), (bx * self.1, -by * self.1), (x * self.1, -y * self.1)); }
    fn close(&mut self) { self.0.close(); }
}
