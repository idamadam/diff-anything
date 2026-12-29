//! A gradient that is repeated many times over, such as a grid of dots or thin lines. The engine leaves one out that
//! would take more than 500 strokes, so it gets a picture of one tile, which it can repeat as often as it likes.

use crate::dom::{DENSITY, Pages, html_name, value_of};
use blitz_dom::{BaseDocument, DocumentConfig, NodeId, UserAgentStylesheet};
use blitz_traits::shell::{ColorScheme, Viewport};
use std::collections::HashMap;

const MANY: f64 = 400.0;

/// Parts between commas or spaces that are not in brackets.
fn split(value: &str, by: char) -> Vec<&str> {
    let (mut out, mut deep, mut from) = (vec![], 0, 0);
    for (at, c) in value.char_indices() {
        match c { '(' => deep += 1, ')' => deep -= 1, c if c == by && deep == 0 => { out.push(value[from..at].trim()); from = at + c.len_utf8(); } _ => {} }
    }
    out.push(value[from..].trim());
    out
}

/// One tile, as a picture in a link.
fn tile(gradient: &str, wide: f64, tall: f64) -> Option<String> {
    use anyrender::ImageRenderer;
    let (w, h) = (((wide * DENSITY as f64).round() as u32).max(1), ((tall * DENSITY as f64).round() as u32).max(1));
    let html = format!("<!DOCTYPE html><body style='margin:0'><div style='width:{wide}px;height:{tall}px;background-size:100% 100%;background-image:{}'></div>", gradient.replace('\'', if gradient.contains("url(") { "&#39;" } else { "\"" }));
    let mut doc = blitz_html::HtmlDocument::from_html(&html, DocumentConfig { net_provider: Some(std::sync::Arc::new(crate::shot::Inside)), viewport: Some(Viewport::new(w, h, DENSITY, ColorScheme::Light)), ..Default::default() });
    doc.resolve_at_frame_time();
    doc.handle_messages();
    doc.resolve_at_frame_time();
    let mut pixels = vec![];
    anyrender_vello_cpu::VelloCpuImageRenderer::new(w, h).render_to_vec(|scene| blitz_paint::paint_scene(scene, &mut doc, 1.0, w, h, 0, 0), &mut pixels);
    let mut out = vec![];
    crate::picture::write(&mut out, w, h, &pixels).ok()?;
    Some(format!("url(\"data:image/png;base64,{}\")", crate::inline::base64(&out)))
}

/// How big a drawing in a link says it is.
fn svg_size(image: &str) -> Option<(f64, f64)> {
    let link = image.trim().strip_prefix("url(")?.strip_suffix(')')?.trim_matches(['"', '\'']).replace("\\\"", "\"");
    let bytes = data_url::DataUrl::process(&link).ok()?.decode_to_vec().ok()?.0;
    let size = usvg::Tree::from_data(&bytes, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?.size();
    Some((size.width() as f64, size.height() as f64))
}

/// What a box's background is with a picture for each gradient that is repeated too often, if one is.
fn drawn(doc: &BaseDocument, id: NodeId, made: &mut HashMap<String, Option<String>>) -> Option<String> {
    let images = value_of(doc, id, "background-image");
    if !images.contains("gradient(") && !images.contains("image/svg+xml") { return None; }
    let (sizes, repeats) = (value_of(doc, id, "background-size"), value_of(doc, id, "background-repeat"));
    let (sizes, repeats) = (split(&sizes, ','), split(&repeats, ','));
    let own = doc.get_node(id)?.unrounded_layout().size;
    let mut any = false;
    let mut wide: Vec<String> = vec![];
    let all: Vec<String> = split(&images, ',').iter().enumerate().map(|(at, image)| {
        let said = split(sizes[at % sizes.len()], ' ');
        wide.push(sizes[at % sizes.len()].to_string());
        let svg = image.contains("image/svg+xml").then(|| svg_size(image)).flatten();
        let of = |n: usize, whole: f64| { let v = said.get(n).copied().unwrap_or("auto"); v.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()).or_else(|| v.strip_suffix('%').and_then(|v| v.parse::<f64>().ok()).map(|v| v * whole / 100.0)).unwrap_or(whole) };
        let (w, h) = (of(0, own.width as f64), of(1, own.height as f64));
        // A drawing that does not say how big it is gets its own size, and with one side the other goes along.
        let (w, h) = match svg {
            Some((sw, sh)) => {
                let auto = |n: usize| said.get(n).copied().unwrap_or("auto") == "auto";
                match (said[0], auto(0), auto(1)) {
                    ("cover" | "contain", ..) => return image.to_string(),
                    (_, true, true) => (sw, sh),
                    (_, true, false) => (h * sw / sh, h),
                    (_, false, true) => (w, w * sh / sw),
                    _ => (w, h),
                }
            }
            None => (w, h),
        };
        let often = |repeats: bool, whole: f64, one: f64| if repeats { (whole / one).ceil() + 1.0 } else { 1.0 };
        let way = repeats[at % repeats.len()];
        let (across, down) = (!matches!(way, "no-repeat" | "repeat-y") && !way.starts_with("no-repeat "), !matches!(way, "no-repeat" | "repeat-x") && !way.ends_with(" no-repeat"));
        let many = often(across, own.width as f64, w) * often(down, own.height as f64, h);
        if w <= 0.0 || h <= 0.0 || many < MANY || svg.is_none() && !image.contains("gradient(") { return image.to_string(); }
        match made.entry(format!("{image}/{w}/{h}")).or_insert_with(|| tile(image, w, h)) { Some(link) => { any = true; wide[at] = format!("{w}px {h}px"); link.clone() } None => image.to_string() }
    }).collect();
    any.then(|| format!("{}!important;background-size:{}", all.join(","), wide.join(",")))
}

/// For the picture, and nothing asks after it.
pub fn dress(pages: &mut Pages, count: usize) {
    let mut made = HashMap::new();
    for page in 0..=count {
        pages.with(page, |doc| {
            let mut found = vec![];
            for (id, node) in doc.tree().iter().filter(|(_, n)| n.is_element() && n.has_boxes() && !crate::dom::is_svg(n)) {
                for (part, own) in [("", Some(id)), ("::before", node.before()), ("::after", node.after())] {
                    if let Some(css) = own.and_then(|own| drawn(doc, own, &mut made)) { found.push((id, part, css)); }
                }
            }
            if found.is_empty() { return; }
            let mut sheet = String::new();
            for (id, part, css) in found {
                doc.mutate().set_attribute(id, html_name("da-tile"), &id.as_u64().to_string());
                sheet.push_str(&format!("[da-tile=\"{}\"]{part}{{background-image:{css}!important}}", id.as_u64()));
            }
            doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(&sheet));
        });
    }
}
