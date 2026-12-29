//! Pictures in and out: what a browser does to one before anybody sees its dots, and writing one down.
use anyrender::{ImageRenderer, PaintScene};
use blitz_dom::node::ImageData;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader};

/// What turns a drawing into dots.
#[cfg(feature = "skia")]
pub type Renderer = anyrender_skia::SkiaImageRenderer;
#[cfg(not(feature = "skia"))]
pub type Renderer = anyrender_vello_cpu::VelloCpuImageRenderer;

/// Puts the letters where Chrome puts them, and draws them as it does. At two dots to a pixel Chrome does not bend letters
/// to the dots. And on Linux, where a typeface that is installed goes further below the line than the whole dots kept for
/// it, Chrome takes a dot from above the line for it, so the words stand one dot higher: AscentDescentWithHacks in its
/// font_metrics.cc. A page's own fonts stay where they are.
pub fn like_chrome(scene: &mut anyrender::Scene) {
    use skrifa::MetadataProvider;
    let mut letters = crate::letters::Letters::default();
    let installed = crate::fonts::from_files();
    for command in &mut scene.commands {
        let anyrender::recording::RenderCommand::GlyphRun(run) = command else { continue };
        if run.pixel_snap.hints() { run.pixel_snap = anyrender::GlyphPixelSnap::Baseline; }
        if !cfg!(target_os = "linux") { continue; }
        let Ok(font) = skrifa::FontRef::from_index(run.font_data.data.data(), run.font_data.index) else { continue };
        let coords: Vec<_> = run.normalized_coords.iter().map(|c| skrifa::instance::NormalizedCoord::from_bits(*c)).collect();
        let own = font.metrics(skrifa::instance::Size::new(run.font_size), skrifa::instance::LocationRef::new(&coords));
        if installed(run.font_data.data.data()) && own.ascent.round() >= 1.0 && own.descent.abs().round() < own.descent.abs() {
            for glyph in &mut run.glyphs { glyph.y -= 1.0; }
        }
        if !cfg!(feature = "skia") && let Some(drawn) = letters.drawn(run) { *command = drawn; }
    }
}

/// The same picture the right way up and in the colours of the web. A photo says which way up it is, and a Mac writes
/// the colours of its own screen into a screenshot. One that says neither comes back as it is.
pub fn plain(bytes: Vec<u8>) -> Vec<u8> {
    turned(&bytes).unwrap_or(bytes)
}

fn turned(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?;
    let way = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let colours = decoder.icc_profile().ok().flatten().and_then(|p| moxcms::ColorProfile::new_from_slice(&p).ok()).filter(|p| !is_web(p));
    if way == Orientation::NoTransforms && colours.is_none() { return None; }
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(way);
    let mut dots = picture.into_rgba8();
    if let Some(from) = colours {
        let layout = moxcms::Layout::Rgba;
        let change = from.create_transform_8bit(layout, &moxcms::ColorProfile::new_srgb(), layout, Default::default()).ok()?;
        let mut out = vec![0; dots.as_raw().len()];
        change.transform(dots.as_raw(), &mut out).ok()?;
        dots = image::RgbaImage::from_raw(dots.width(), dots.height(), out)?;
    }
    let mut out = vec![];
    write(&mut out, dots.width(), dots.height(), dots.as_raw()).ok()?;
    Some(out)
}

/// Whether these are the web's own colours already, by what they do to a few.
fn is_web(profile: &moxcms::ColorProfile) -> bool {
    let layout = moxcms::Layout::Rgb;
    let some: Vec<u8> = (0..=8).flat_map(|n| { let v = (n * 31) as u8; [v, v, v, v, 0, 0, 0, v, 0, 0, 0, v] }).collect();
    let mut out = vec![0; some.len()];
    profile.create_transform_8bit(layout, &moxcms::ColorProfile::new_srgb(), layout, Default::default()).ok()
        .is_some_and(|t| t.transform(&some, &mut out).is_ok() && some.iter().zip(&out).all(|(a, b)| a.abs_diff(*b) <= 2))
}

/// How big a picture says it is.
pub fn size(image: &ImageData) -> Option<Vec<f64>> {
    match image {
        ImageData::Raster(r) => Some(vec![r.width as f64, r.height as f64]),
        ImageData::Svg(s) => { let (w, h) = s.intrinsic_size(); Some(vec![w.round() as f64, h.round() as f64]) }
        ImageData::None => None,
    }
}

/// Every dot of a picture, at its own size, on a ground of one colour.
pub fn dots(image: &ImageData, ground: [u8; 4]) -> Option<Vec<u8>> {
    let mut out = match image {
        ImageData::Raster(r) => r.data.data().to_vec(),
        ImageData::Svg(s) => {
            let ((w, h), own) = (s.intrinsic_size(), s.tree.size());
            let fit = kurbo::Affine::scale_non_uniform((w / own.width()) as f64, (h / own.height()) as f64);
            let mut out = vec![];
            crate::picture::Renderer::new(w.round() as u32, h.round() as u32).render_to_vec(|scene| {
                let [r, g, b, a] = ground;
                let all = kurbo::Rect::new(0.0, 0.0, w as f64, h as f64);
                scene.fill(peniko::Fill::NonZero, kurbo::Affine::IDENTITY, blitz_dom::util::Color::from_rgba8(r, g, b, a), None, &all, anyrender::AntiAliasing::default());
                anyrender_svg::render_svg_tree(scene, &s.tree, fit);
            }, &mut out);
            out
        }
        ImageData::None => return None,
    };
    if ground[3] == 255 {
        for dot in out.chunks_exact_mut(4).filter(|dot| dot[3] < 255) {
            let own = dot[3] as u32;
            for at in 0..3 { dot[at] = ((dot[at] as u32 * own + ground[at] as u32 * (255 - own) + 127) / 255) as u8; }
            dot[3] = 255;
        }
    }
    Some(out)
}

pub fn write(to: impl std::io::Write, width: u32, height: u32, pixels: &[u8]) -> Result<(), png::EncodingError> {
    let mut out = png::Encoder::new(to, width, height);
    out.set_color(png::ColorType::Rgba);
    out.set_depth(png::BitDepth::Eight);
    out.set_compression(png::Compression::Fast);
    let mut out = out.write_header()?;
    out.write_image_data(pixels)?;
    out.finish()
}
