//! A picture that could not be loaded. A browser shows what its `alt` says, after a small sign, and no longer goes by the
//! size that the page gives a picture in a line of words. The engine leaves a gap of that size.

use crate::dom::{DENSITY, Pages, html_name, make, value_of};
use crate::fit::{Fits, Fix, elements};
use blitz_dom::{BaseDocument, Node, NodeId};
use kurbo::{Affine, Rect};
use std::collections::HashMap;

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }
fn attr<'a>(node: &'a Node, name: &str) -> Option<&'a str> { node.attrs()?.iter().find(|a| &*a.name.local == name).map(|a| &*a.value) }
fn around(doc: &BaseDocument, id: NodeId, ways: [&str; 2]) -> f64 { ways.iter().map(|w| px(doc, id, &format!("padding-{w}")) + px(doc, id, &format!("border-{w}-width"))).sum() }
/// The sign is as wide and as high as this.
const SIGN: f64 = 16.0;

/// One of them: whether it has a size of its own, and is shown at it with a line round it, and what it has in it.
struct Gap { id: NodeId, words: String, boxed: bool, sign: bool, flows: bool, shaped: bool, shape: Option<(f64, f64)>, auto: [bool; 2], link: bool }

fn gaps(doc: &BaseDocument, within: &Option<Vec<NodeId>>) -> Vec<Gap> {
    elements(doc, within).into_iter().filter_map(|id| {
        let node = doc.get_node(id).filter(|n| crate::controls::tag(n) == "img" && n.has_boxes())?;
        if node.element_data()?.image_data().is_some() { return None }
        let words = attr(node, "alt").unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
        let style = node.primary_styles()?;
        let auto = [format!("{:?}", style.slow_clone_width()) == "Auto", format!("{:?}", style.slow_clone_height()) == "Auto"];
        let number = |name| attr(node, name).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok()).filter(|v| *v > 0.0);
        let ratio = look(doc, id, "aspect-ratio");
        // The size that the page gives in the tag is its shape too, where a style sheet takes one side of it away.
        let shape = if !ratio.contains(|c: char| c.is_ascii_digit()) && let (Some(w), Some(h)) = (number("width"), number("height")) { Some((w, h)) } else { None };
        let shaped = shape.is_some() || ratio.contains(|c: char| c.is_ascii_digit());
        let boxed = words.is_empty() && (auto == [false, false] || (shaped && auto != [true, true]));
        let link = attr(node, "src").is_some_and(|s| !s.trim().is_empty()) || attr(node, "srcset").is_some();
        let sign = if words.is_empty() { link && (boxed || attr(node, "alt").is_none()) } else { true };
        let flows = look(doc, id, "display") == "inline";
        Some(Gap { id, words, boxed, sign, flows, shaped, shape, auto, link })
    }).collect()
}

/// How wide the box is that an element is in, inside.
fn room(doc: &BaseDocument, id: NodeId) -> f64 {
    let mut at = doc.get_node(id).and_then(|n| n.parent);
    while let Some(up) = at {
        let Some(node) = doc.get_node(up) else { break };
        if look(doc, up, "display") != "inline" && look(doc, up, "display") != "contents" { return (node.unrounded_layout().size.width as f64 - around(doc, up, ["left", "right"])).max(0.0); }
        at = node.parent;
    }
    f64::INFINITY
}

/// Puts what a picture says out of sight on the page, in its own type, `wide` across or as wide as it likes.
fn probe(doc: &mut BaseDocument, gap: &Gap, wide: Option<f64>) -> Option<NodeId> {
    let body = doc.find_body_node()?.id;
    let mut css = String::from("all:initial;position:absolute;left:0;top:0;visibility:hidden;");
    for name in ["font-family", "font-size", "font-weight", "font-style", "font-stretch", "letter-spacing", "word-spacing", "text-transform", "text-align", "direction", "line-height"] {
        let mut value = look(doc, gap.id, name);
        if name == "line-height" && value == "normal" && let Some(own) = crate::fit::line(doc, gap.id) { value = format!("{own}px"); }
        if !value.is_empty() { css.push_str(&format!("{name}:{value};")); }
    }
    let out = make(doc, "", "div");
    match wide {
        None => css.push_str("display:block;white-space:nowrap;"),
        Some(wide) => {
            css.push_str(&format!("display:flow-root;white-space:{};width:{wide}px;", if look(doc, gap.id, "white-space").starts_with("nowrap") { "nowrap" } else { "normal" }));
            let side = if look(doc, gap.id, "direction") == "rtl" { "right" } else { "left" };
            if gap.sign { let sign = make(doc, "", "i"); doc.mutate().set_attribute(sign, html_name("style"), &format!("all:initial;display:block;float:{side};width:{SIGN}px;height:{SIGN}px")); doc.mutate().append_children(out, &[sign]); }
        }
    }
    doc.mutate().set_attribute(out, html_name("style"), &css);
    let text = doc.mutate().create_text_node(&gap.words);
    doc.mutate().append_children(out, &[text]);
    doc.mutate().append_children(body, &[out]);
    Some(out)
}

fn size(doc: &BaseDocument, id: NodeId) -> (f64, f64) { doc.get_node(id).map_or((0.0, 0.0), |n| (n.unrounded_layout().size.width as f64, n.unrounded_layout().size.height as f64)) }

/// Whether there is one, or was.
pub fn any(doc: &BaseDocument, own: &Fits) -> bool { !own.missing.is_empty() || !gaps(doc, &own.work.within).is_empty() }

/// Gives them all the size that a browser does. `step` does something to the page and lays it out.
pub fn lay(own: &mut Fits, step: &mut dyn FnMut(&mut dyn FnMut(&mut BaseDocument))) {
    let within = own.work.within.clone();
    if within.is_none() { own.missing.clear(); own.work.drops.clear(); }
    let mut all = vec![];
    step(&mut |doc| all = gaps(doc, &within));
    if within.is_some() { step(&mut |doc| for id in elements(doc, &within) { own.missing.remove(&id); own.work.drops.remove(&id); }); }
    if all.is_empty() { return }
    // How wide each would like to be, first.
    let mut probes: Vec<Option<NodeId>> = vec![];
    step(&mut |doc| probes = all.iter().map(|gap| if gap.words.is_empty() { None } else { probe(doc, gap, None) }).collect());
    step(&mut |doc| {
        let mut fixes = HashMap::new();
        for (gap, own) in all.iter().zip(&probes) {
            let likes = own.map_or(0.0, |own| size(doc, own).0) + if gap.sign { SIGN } else { 0.0 };
            if let Some(own) = own { doc.mutate().remove_and_drop_node(*own); }
            if gap.boxed || (gap.shaped && !gap.flows) {
                if let Some((w, h)) = gap.shape && gap.auto != [false, false] {
                    let mut fix = Fix { own: format!("aspect-ratio:{w} / {h};"), ..Default::default() };
                    fix.said.insert("aspect-ratio".into(), look(doc, gap.id, "aspect-ratio"));
                    fixes.insert(gap.id, fix);
                }
                if gap.boxed { continue }
            }
            // One that asks for no picture is as big as the page says, and nothing where it says nothing.
            if !gap.link && gap.words.is_empty() {
                let up = doc.get_node(gap.id).and_then(|n| n.parent).map(|up| look(doc, up, "display")).unwrap_or_default();
                let own = [("width", 0), ("height", 1)].iter().filter(|(_, at)| gap.auto[*at] && (*at == 0 || !(up.contains("flex") || up.contains("grid")))).map(|(name, _)| format!("{name}:0px;")).collect::<String>();
                fixes.insert(gap.id, Fix { own, ..Default::default() });
                continue
            }
            let mut fix = Fix::default();
            let mut set = |doc: &BaseDocument, css: String, names: &[&str]| { fix.own.push_str(&css); for name in names { fix.said.insert(name.to_string(), look(doc, gap.id, name)); } };
            let edges = around(doc, gap.id, ["left", "right"]);
            if gap.flows {
                // No more than there is room for, but for what goes by what is in it.
                let beside = edges + px(doc, gap.id, "margin-left") + px(doc, gap.id, "margin-right");
                set(doc, format!("box-sizing:content-box;min-width:0px;max-width:calc(100% - {beside}px);min-height:0px;max-height:none;aspect-ratio:auto;width:{likes}px;"), &["box-sizing", "min-width", "max-width", "min-height", "max-height", "aspect-ratio"]);
            } else {
                if gap.auto[0] {
                    let up_id = doc.get_node(gap.id).and_then(|n| n.parent).unwrap_or(gap.id);
                    let (up, column) = (look(doc, up_id, "display"), look(doc, up_id, "flex-direction").starts_with("column"));
                    let fills = look(doc, gap.id, "display") == "block" && !matches!(look(doc, gap.id, "position").as_str(), "absolute" | "fixed") && look(doc, gap.id, "float") == "none" && (!up.contains("flex") || (column && matches!(look(doc, gap.id, "align-self").as_str(), "auto" | "normal" | "stretch") && matches!(look(doc, up_id, "align-items").as_str(), "normal" | "stretch")));
                    let wide = if fills { (room(doc, gap.id) - px(doc, gap.id, "margin-left") - px(doc, gap.id, "margin-right") - edges).max(0.0) } else { likes };
                    if !(fills && up.contains("grid")) { set(doc, format!("width:{}px;", wide + if look(doc, gap.id, "box-sizing") == "border-box" { edges } else { 0.0 }), &[]); }
                }
            }
            if !fix.own.is_empty() { let held = fixes.entry(gap.id).or_default(); held.own.push_str(&fix.own); held.said.extend(fix.said); }
        }
        own.put(doc, fixes);
    });
    // Then how high its words are at the width it has.
    step(&mut |doc| probes = all.iter().map(|gap| {
        if gap.words.is_empty() { return None }
        let inside = size(doc, gap.id).0 - around(doc, gap.id, ["left", "right"]);
        // A trace more, or its last word would go to the next line.
        probe(doc, gap, Some(inside + 0.05))
    }).collect());
    let (mut shown, mut drops) = (HashMap::new(), vec![]);
    step(&mut |doc| {
        let mut fixes = HashMap::new();
        for (gap, own) in all.iter().zip(&probes) {
            let high = own.map_or(if gap.sign { SIGN } else { 0.0 }, |own| size(doc, own).1);
            let line = own.and_then(|own| crate::dom::baseline(doc, own));
            shown.insert(gap.id, Shown { lines: own.map(|own| lines(doc, own)).unwrap_or_default(), sign: gap.sign, boxed: gap.boxed, right: look(doc, gap.id, "direction") == "rtl", left: 0.0, top: 0.0, ink: vec![] });
            if let Some(own) = own { doc.mutate().remove_and_drop_node(*own); }
            if gap.boxed || (!gap.link && gap.words.is_empty()) { continue }
            let mut fix = Fix::default();
            if !gap.flows && gap.auto[1] && !gap.shaped && doc.get_node(gap.id).and_then(|n| n.parent).is_some_and(|up| { let up_is = look(doc, up, "display"); up_is.contains("grid") || (up_is.contains("flex") && !look(doc, up, "flex-direction").starts_with("column")) }) {
                // It may be made as high as what is beside it.
                let least = look(doc, gap.id, "min-height");
                fix.own = format!("min-height:max({high}px,{});", if least.ends_with("px") || least.ends_with('%') { least.as_str() } else { "0px" });
                fix.said.insert("min-height".into(), least);
            } else if gap.flows || (gap.auto[1] && !gap.shaped) {
                fix.own = format!("height:{}px;", high + if !gap.flows && look(doc, gap.id, "box-sizing") == "border-box" { around(doc, gap.id, ["top", "bottom"]) } else { 0.0 });
            }
            // It stands on the line with its last words.
            if look(doc, gap.id, "display").starts_with("inline") && look(doc, gap.id, "vertical-align") == "baseline" && let Some(line) = line {
                let full = if gap.flows || gap.auto[1] { high } else { size(doc, gap.id).1 - around(doc, gap.id, ["top", "bottom"]) };
                drops.push((gap.id, full - line + px(doc, gap.id, "padding-bottom") + px(doc, gap.id, "border-bottom-width") + px(doc, gap.id, "margin-bottom")));
            }
            if !fix.own.is_empty() { fixes.insert(gap.id, fix); }
        }
        own.put(doc, fixes);
    });
    own.missing.extend(shown);
    own.work.drops.extend(drops);
}

/// The words of one line in one font, each letter at its place.
#[derive(Clone)]
struct Run { font: peniko::FontData, size: f32, coords: Vec<i16>, lean: Option<f32>, glyphs: Vec<anyrender::Glyph> }

/// What is drawn in the place of a picture.
#[derive(Clone)]
pub struct Shown { lines: Vec<Run>, sign: bool, boxed: bool, right: bool, left: f64, top: f64, ink: Vec<f64> }

fn lines(doc: &BaseDocument, id: NodeId) -> Vec<Run> {
    let Some(text) = doc.get_node(id).and_then(|n| n.element_data()).and_then(|e| e.inline_layout_data.as_ref()) else { return vec![] };
    text.layout.lines().flat_map(|line| line.items()).filter_map(|item| {
        let parley::PositionedLayoutItem::GlyphRun(own) = item else { return None };
        let run = own.run();
        Some(Run { font: run.font().clone(), size: run.font_size(), coords: run.normalized_coords().iter().map(|c| c.to_bits()).collect(), lean: run.synthesis().skew(), glyphs: own.positioned_glyphs().map(|g| anyrender::Glyph { id: g.id as _, x: g.x, y: g.y }).collect() })
    }).collect()
}

/// Hands them over to be drawn, now that everything is where it will be.
pub fn dress(pages: &mut Pages, count: usize) {
    for page in 0..=count {
        let all = pages.missing(page);
        if all.is_empty() { continue }
        let ready = pages.with(page, |doc| all.into_iter().filter(|(id, _)| doc.get_node(*id).is_some_and(|n| n.has_boxes())).map(|(id, mut own)| {
            own.ink = crate::script::colour(doc, &look(doc, id, "color")); own.left = px(doc, id, "padding-left"); own.top = px(doc, id, "padding-top");
            (id, own)
        }).collect::<Vec<_>>()).unwrap_or_default();
        for (id, own) in ready { pages.laid.push((page, id, Box::new(own))); }
    }
}

const DRAWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><path d="M.5.5H11L15.5 5V15.5H.5Z" fill="#c6d9f7"/><path d="M3 6.2a1.6 1.6 0 0 1 2.7-1.6A1.7 1.7 0 0 1 8.3 6.2Z" fill="#fff"/><path d="M1 15.5V13Q5 8.500 9 9.500L12 12 8.500 15.500Z" fill="#54a93b"/><path d="M9 16 16 9V11.500L11.500 16Z" fill="#fff"/><path d="M10.500 1V5.500H15" fill="#fff"/><path d="M.5 16V.5H10.800L15.500 5.200V9M10.500.5V5.500H15.500M15.500 12V15.500H12M0 15.500H8.500" fill="none" stroke="#a5a5a5"/></svg>"##;

impl blitz_dom::Widget for Shown {
    fn paint(&mut self, _: &mut dyn anyrender::RenderContext, _: &blitz_dom::node::ComputedStyles, width: u32, height: u32, _: f64) -> anyrender::Scene {
        use anyrender::PaintScene;
        let (mut scene, one) = (anyrender::Scene::new(), DENSITY as f64);
        let (w, h) = (width as f64, height as f64);
        scene.push_clip_layer(peniko::Fill::NonZero, Affine::IDENTITY, &Rect::new(-self.left * one, -self.top * one, w, h));
        let mut inside = 0.0;
        if self.boxed {
            inside = 2.0;
            if w > 2.0 * one && h > 2.0 * one { scene.stroke(&kurbo::Stroke::new(1.0), Affine::IDENTITY, peniko::Color::from_rgb8(192, 192, 192), None, &Rect::new(0.5, 0.5, w - 0.5, h - 0.5), anyrender::AntiAliasing::Enabled); }
        }
        if self.sign && (!self.boxed || (w >= (SIGN + 4.0) * one && h >= (SIGN + 4.0) * one)) && let Ok(tree) = usvg::Tree::from_str(DRAWN, &usvg::Options::default(), &usvg::Resolvers::default()) {
            let x = if self.right { w / one - SIGN - inside } else { inside };
            anyrender_svg::render_svg_tree(&mut scene, &tree, Affine::scale(one) * Affine::translate((x, inside)));
        }
        let [r, g, b, a] = self.ink[..] else { scene.pop_layer(); return scene };
        let ink = peniko::Color::from_rgba8(r as u8, g as u8, b as u8, a as u8);
        for run in &self.lines {
            scene.draw_glyphs(&run.font, run.size, anyrender::GlyphPixelSnap::Hinted, &run.coords, kurbo::Vec2::default(), peniko::Fill::NonZero, ink, 1.0, Affine::IDENTITY, run.lean.map(|a| Affine::skew(-a.to_radians().tan() as f64, 0.0)), run.glyphs.iter().copied(), anyrender::AntiAliasing::Enabled);
        }
        scene.pop_layer();
        scene
    }
}
