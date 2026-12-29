//! Words in columns (`column-count`, `column-width`), split between them line by line. The engine only moves whole
//! paragraphs. So here such a box is laid out as one long strip, as wide as a column, and cut where a browser would: the
//! page is told where each part of the strip went, and in the picture each is drawn there.

use crate::dom::{rect_of, value_of};
use crate::fit::Fix;
use blitz_dom::{BaseDocument, Node, NodeId};
use kurbo::{Affine, Rect};
use std::collections::HashMap;

/// A part of the strip, from one height to another, and how far it went, in the strip's own measure.
#[derive(Clone, Debug)]
struct Part { from: f64, to: f64, over: f64, down: f64, /// Where its column ends.
    foot: f64, /// Up to where the strip shows in it.
    shows: f64, spans: bool }

/// A box with columns, by its strip.
#[derive(Clone, Debug, Default)]
pub struct Fold { wide: f64, gap: f64, whole: f64, count: usize, right: bool, tall: Option<f64>, balanced: bool, border: bool, parts: Vec<Part> }

pub type Folds = HashMap<NodeId, Fold>;

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }

/// What a page says of an element that the engine doesn't read, but for what it only has from the one it is in.
fn said(doc: &BaseDocument, id: NodeId, name: &str) -> String {
    let own = crate::controls::ours(doc, id, name);
    let up = doc.get_node(id).and_then(|n| n.parent).map(|up| look(doc, up, &format!("--da-{name}")).trim().to_string()).unwrap_or_default();
    if own == up { String::new() } else { own }
}

/// Makes a strip of each box with columns.
pub fn lay(doc: &BaseDocument, folds: &mut Folds) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    folds.clear();
    for id in crate::fit::elements(doc, &None) {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(style) = node.primary_styles() else { continue };
        if !style.get_column().is_multicol() || !matches!(look(doc, id, "display").as_str(), "block" | "flow-root" | "list-item" | "inline-block") || over(doc, folds, id).is_some() { continue }
        let l = node.unrounded_layout();
        let whole = (l.size.width - l.padding.left - l.padding.right - l.border.left - l.border.right) as f64;
        let gap = match look(doc, id, "column-gap").trim_end_matches("px").parse::<f64>() { Ok(own) => own, _ => px(doc, id, "font-size") };
        let (count, wide) = (look(doc, id, "column-count").parse::<usize>().ok(), look(doc, id, "column-width").trim_end_matches("px").parse::<f64>().ok());
        let count = match wide { Some(wide) => ((((whole + gap) / (wide + gap)).floor()).max(1.0) as usize).min(count.unwrap_or(usize::MAX)), None => count.unwrap_or(1) }.max(1);
        let wide = ((whole + gap) / count as f64 - gap).max(0.0);
        let right = look(doc, id, "direction") == "rtl";
        let own = |auto: bool| (!auto).then(|| (l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom) as f64);
        let tall = own(format!("{:?}", style.slow_clone_height()) == "Auto");
        let (side, pad) = if right { ("left", l.padding.left) } else { ("right", l.padding.right) };
        let mut fix = Fix { own: format!("column-count:auto;column-width:auto;box-sizing:border-box;width:{}px;min-width:0px;max-width:none;padding-{side}:{}px;", l.size.width, pad as f64 + whole - wide), ..Default::default() };
        if look(doc, id, "display") == "block" { fix.own += "display:flow-root;"; }
        for name in ["display", "column-count", "column-width", "columns", "box-sizing", "min-width", "max-width", "padding", if right { "padding-left" } else { "padding-right" }] { fix.said.insert(name.into(), look(doc, id, name)); }
        fix.said.insert("width".into(), format!("{}px", if look(doc, id, "box-sizing") == "border-box" { l.size.width } else { whole as f32 }));
        out.insert(id, fix);
        let balanced = tall.is_none() || said(doc, id, "column-fill") != "auto";
        for child in node.children.iter().copied().filter(|c| spans(doc, *c)) {
            let mut fix = Fix { own: format!("width:{}px;box-sizing:border-box;", whole - px(doc, child, "margin-left") - px(doc, child, "margin-right")), ..Default::default() };
            fix.said.insert("box-sizing".into(), look(doc, child, "box-sizing"));
            out.insert(child, fix);
        }
        folds.insert(id, Fold { wide, gap, whole, count, right, tall, balanced, border: look(doc, id, "box-sizing") == "border-box", parts: vec![] });
    }
    out
}

fn spans(doc: &BaseDocument, id: NodeId) -> bool { doc.get_node(id).is_some_and(|n| n.is_element()) && look(doc, id, "column-span") == "all" }

/// The box with columns that this is in.
fn over(doc: &BaseDocument, folds: &Folds, id: NodeId) -> Option<NodeId> {
    if folds.is_empty() { return None }
    let mut at = doc.get_node(id)?.parent;
    while let Some(up) = at { if folds.contains_key(&up) { return Some(up) } at = doc.get_node(up)?.parent; }
    None
}

/// Where the strip of a box starts on the page.
fn start(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    let (at, l) = (rect_of(doc, id)?, doc.get_node(id)?.unrounded_layout());
    Some((at.x + (l.border.left + l.padding.left) as f64, at.y + (l.border.top + l.padding.top) as f64))
}

/// A place where the strip can be cut: the end of what comes before it, the start of what follows, and whether a
/// browser would rather not.
struct Cut { end: f64, next: f64, bad: bool, must: bool }

fn cuts(doc: &BaseDocument, node: &Node, top: f64, avoid: bool, out: &mut Vec<Cut>) {
    if let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()) {
        let Some((_, y)) = start(doc, node.id) else { return };
        let scale = text.layout.scale() as f64;
        let at = |v: f32| y - top + text.block_offset as f64 + v as f64 / scale;
        let lines: Vec<_> = text.layout.lines().map(|l| (at(l.metrics().block_min_coord), at(l.metrics().block_max_coord))).collect();
        // Two lines stay together at the end of a column. Two at the start of the next one only where the first two can: of
        // three lines, Chrome takes the last one over.
        for n in 1..lines.len() { out.push(Cut { end: lines[n - 1].1, next: lines[n].0, bad: avoid || n < 2 || (lines.len() - n < 2 && lines.len() > 3), must: false }); }
        return;
    }
    let all = node.layout_children.borrow().as_ref().map(|all| all.to_vec()).unwrap_or_default();
    let mut last: Option<(f64, bool, bool)> = None;
    for id in all {
        let Some(node) = doc.get_node(id) else { continue };
        let named = node.is_element();
        if matches!(look(doc, id, "position").as_str(), "absolute" | "fixed") || look(doc, id, "float") != "none" { continue }
        let Some(at) = rect_of(doc, id) else { continue };
        let of = |name: &str| if named { [said(doc, id, name), said(doc, id, &format!("page-{name}")), said(doc, id, &format!("-webkit-column-{name}"))].concat() } else { String::new() };
        let (before, after) = (of("break-before"), of("break-after"));
        let must = |v: &str| v.contains("column") || v.contains("always");
        if let Some((end, bad, forced)) = last { out.push(Cut { end, next: at.y - top, bad: avoid || bad || before.contains("avoid"), must: forced || must(&before) }); }
        last = Some((at.y + at.height - top, after.contains("avoid"), must(&after)));
        let display = look(doc, id, "display");
        let one = !matches!(display.as_str(), "block" | "flow-root" | "list-item") || (named && look(doc, id, "overflow-y") != "visible") || node.element_data().is_some_and(|e| matches!(&*e.name.local, "img" | "svg" | "video" | "canvas" | "iframe"));
        if !one || !named { cuts(doc, node, top, avoid || of("break-inside").contains("avoid"), out); }
    }
}

/// Cuts from one height of the strip to another into columns this tall. Gives where each starts, and by how much more
/// height something would have fitted that did not.
fn fill(cuts: &[Cut], from: f64, to: f64, tall: f64) -> (Vec<f64>, f64) {
    let (mut starts, mut more) = (vec![from], f64::INFINITY);
    loop {
        let at = *starts.last().unwrap();
        let left = || cuts.iter().filter(|c| c.next > at + 0.01 && c.end > at + 0.01 && c.next < to - 0.01);
        let forced = left().find(|c| c.must && c.end - at <= tall + 0.1);
        if forced.is_none() && to - at <= tall + 0.1 { return (starts, more) }
        let fits = |c: &&Cut| c.end - at <= tall + 0.1;
        let best = forced.or_else(|| left().filter(fits).filter(|c| !c.bad).last()).or_else(|| left().filter(fits).last()).or_else(|| left().next());
        if forced.is_none() {
            let next = left().find(|c| c.end - at > tall + 0.1).map_or(to, |c| c.end);
            more = more.min(next - at - tall);
        }
        match best { Some(cut) => starts.push(cut.next), None => return (starts, more) }
    }
}

/// Cuts each strip, and says how tall its box is with its columns side by side.
pub fn cut(doc: &BaseDocument, folds: &mut Folds) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for (id, fold) in folds.iter_mut() {
        let (Some(node), Some((_, top))) = (doc.get_node(*id), start(doc, *id)) else { continue };
        let l = node.unrounded_layout();
        let round = (l.padding.top + l.padding.bottom + l.border.top + l.border.bottom) as f64;
        // The room below the last of it is not counted.
        let low = |c: &NodeId| (!matches!(look(doc, *c, "position").as_str(), "absolute" | "fixed")).then(|| rect_of(doc, *c)).flatten().map(|r| r.y + r.height - top);
        let total = match &node.element_data().and_then(|e| e.inline_layout_data.as_ref()) {
            Some(text) => text.layout.height() as f64 / text.layout.scale() as f64,
            None => node.layout_children.borrow().iter().flatten().filter_map(low).fold(0.0, f64::max),
        };
        let mut all = vec![];
        cuts(doc, node, top, false, &mut all);
        // What stands across all the columns comes between two rows of them.
        let mut rows: Vec<(f64, f64, bool)> = vec![];
        let mut from = 0.0;
        for child in node.children.iter().copied().filter(|c| spans(doc, *c)) {
            let Some(at) = rect_of(doc, child) else { continue };
            let (high, low) = (at.y - top, at.y + at.height - top);
            if let Some(end) = all.iter().filter(|c| c.next <= high + 0.01).map(|c| c.end).reduce(f64::max).filter(|end| *end > from) { rows.push((from, end, false)); }
            rows.push((high - px(doc, child, "margin-top"), low + px(doc, child, "margin-bottom"), true));
            from = all.iter().find(|c| c.next >= low - 0.01).map_or(total, |c| c.next);
        }
        if from < total - 0.01 { rows.push((from, total, false)); }
        fold.parts.clear();
        let mut down = 0.0;
        for (from, to, across) in rows {
            if across { fold.parts.push(Part { from, to, over: 0.0, down: down - from, foot: down + to - from, shows: to, spans: true }); down += to - from; continue }
            let most = fold.tall.map(|t| (t - down).max(1.0));
            let mut tall = if fold.balanced { (to - from) / fold.count as f64 } else { most.unwrap_or(to - from) };
            let mut starts = vec![];
            for _ in 0..500 {
                tall = most.map_or(tall, |most| tall.min(most));
                let more;
                (starts, more) = fill(&all, from, to, tall);
                if starts.len() <= fold.count && more >= 0.0 && starts.windows(2).all(|w| all.iter().any(|c| c.next == w[1] && c.end - w[0] <= tall + 0.1)) || !more.is_finite() || most.is_some_and(|most| tall >= most) { break }
                tall += more.max(1.0 / 64.0);
            }
            for (n, start) in starts.iter().enumerate() {
                let over = n as f64 * (fold.wide + fold.gap) * if fold.right { -1.0 } else { 1.0 };
                let shows = starts.get(n + 1).map_or(to, |next| all.iter().find(|c| c.next == *next).map_or(*next, |c| (c.end + c.next) / 2.0));
                fold.parts.push(Part { from: *start, to: starts.get(n + 1).copied().unwrap_or(to), over, down: down - start, foot: down + tall, shows, spans: false });
            }
            down += tall;
        }
        let mut fix = Fix { own: format!("height:{}px;overflow-x:clip;overflow-y:clip;", fold.tall.unwrap_or(down) + round), ..Default::default() };
        for name in ["overflow", "overflow-x", "overflow-y"] { fix.said.insert(name.into(), look(doc, *id, name)); }
        fix.said.insert("height".into(), format!("{}px", (fold.tall.unwrap_or(down) + if fold.border { round } else { 0.0 }) as f32));
        out.insert(*id, fix);
    }
    out
}

/// Where the boxes of something on the page went. Those of words are never split, as each is on one line.
pub fn folded(doc: &BaseDocument, folds: &Folds, id: NodeId, all: Vec<Rect>, words: bool) -> Vec<Rect> {
    let Some((fold, (_, top))) = over(doc, folds, id).and_then(|up| Some((&folds[&up], start(doc, up)?))) else { return all };
    if fold.parts.is_empty() { return all }
    let mut out = vec![];
    for r in all {
        let (high, low) = (r.y0 - top, r.y1 - top);
        let mid = if words { (high + low) / 2.0 } else { high + 0.02 };
        let first = fold.parts.iter().rposition(|p| p.from <= mid).unwrap_or(0);
        let last = if words { first } else { fold.parts.iter().rposition(|p| p.from < low - 0.02).unwrap_or(first).max(first) };
        for (n, p) in fold.parts.iter().enumerate().take(last + 1).skip(first) {
            let y0 = if n == first { high + p.down } else { p.from + p.down };
            let y1 = if n == last { low + p.down } else { p.foot };
            out.push(Rect::new(r.x0 + p.over, top + y0, r.x1 + p.over, top + y1));
        }
    }
    out
}

/// How far the start of something went from where it is in its strip.
pub fn moved(doc: &BaseDocument, folds: &Folds, id: NodeId) -> (f64, f64) {
    let of = |id: NodeId| rect_of(doc, id).and_then(|r| { let r = Rect::new(r.x, r.y, r.x + r.width, r.y + r.height); folded(doc, folds, id, vec![r], false).first().map(|own| (own.x0 - r.x0, own.y0 - r.y0)) }).unwrap_or_default();
    let mut at = doc.get_node(id).and_then(|n| n.parent);
    while let Some(up) = at.filter(|up| look(doc, *up, "position") == "static") { at = doc.get_node(up).and_then(|n| n.parent); }
    let (own, up) = (of(id), at.map(of).unwrap_or_default());
    (own.0 - up.0, own.1 - up.1)
}

/// Draws a page: what is in columns apart from the rest, each part of a strip in its place.
pub fn paint(scene: &mut impl anyrender::PaintScene, doc: &mut BaseDocument, folds: &Folds, (w, h): (u32, u32)) {
    use style::values::computed::Color;
    const SCALE: f64 = crate::dom::DENSITY as f64;
    let turned: Vec<_> = crate::turns::all(doc).into_iter().filter(|(id, _)| over(doc, folds, *id).is_none()).collect();
    if folds.is_empty() && turned.is_empty() { return blitz_paint::paint_scene(scene, doc, 1.0, w, h, 0, 0) }
    type Styles = style::servo_arc::Arc<style::properties::ComputedValues>;
    fn restyle(doc: &mut BaseDocument, id: NodeId, kept: &mut Vec<(NodeId, Styles)>, act: impl FnOnce(&mut style::properties::ComputedValues)) {
        let Some(mut data) = doc.get_node_mut(id).and_then(|n| n.try_stylo_element_data_mut()).and_then(|d| d.get_mut()) else { return };
        let Some(own) = data.styles.primary.as_mut() else { return };
        kept.push((id, own.clone()));
        act(style::servo_arc::Arc::make_mut(own));
    }
    fn back(doc: &mut BaseDocument, kept: Vec<(NodeId, Styles)>) {
        for (id, own) in kept.into_iter().rev() {
            if let Some(mut data) = doc.get_node_mut(id).and_then(|n| n.try_stylo_element_data_mut()).and_then(|d| d.get_mut()) { data.styles.primary = Some(own); }
        }
    }
    // Something with a place of its own is drawn with what that goes by, and not with what it is in.
    fn hide(doc: &mut BaseDocument, id: NodeId, kept: &mut Vec<(NodeId, Styles)>) {
        restyle(doc, id, kept, |s| s.mutate_effects().opacity = 0.0);
        let mut stack = doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default();
        while let Some(id) = stack.pop() {
            let Some(node) = doc.get_node(id).filter(|n| n.is_element()) else { continue };
            stack.extend(node.children.iter().copied());
            if node.primary_styles().is_some_and(|s| s.get_box().position != style::values::computed::PositionProperty::Static) { restyle(doc, id, kept, |s| s.mutate_effects().opacity = 0.0); }
        }
    }
    let inside = |doc: &BaseDocument, id: NodeId| doc.get_node(id).and_then(|n| n.layout_children.borrow().as_ref().map(|all| all.to_vec())).unwrap_or_default();
    // Leaves nothing to be seen but these and what is in them. Says how it was.
    let only = |doc: &mut BaseDocument, these: &[NodeId], bare: bool| {
        let (mut kept, mut round) = (vec![], std::collections::HashSet::new());
        for id in these {
            let mut at = if bare { Some(*id) } else { doc.get_node(*id).and_then(|n| n.layout_parent.get()) };
            while let Some(up) = at { round.insert(up); at = doc.get_node(up).and_then(|n| n.layout_parent.get()); }
        }
        // Their ground is the whole page's.
        let ground = [doc.try_root_element().map(|n| n.id), doc.find_body_node().map(|n| n.id)].into_iter().flatten().filter(|id| !round.contains(id)).collect::<Vec<_>>();
        for id in ground { restyle(doc, id, &mut kept, |s| { s.mutate_background().background_color = Color::TRANSPARENT_BLACK; s.mutate_background().background_image.0 = vec![style::values::generics::image::GenericImage::None].into(); }); }
        for up in &round {
            restyle(doc, *up, &mut kept, |s| {
                let ground = s.mutate_background();
                ground.background_color = Color::TRANSPARENT_BLACK;
                ground.background_image.0 = vec![style::values::generics::image::GenericImage::None].into();
                let edge = s.mutate_border();
                for side in [&mut edge.border_top_color, &mut edge.border_right_color, &mut edge.border_bottom_color, &mut edge.border_left_color] { *side = Color::TRANSPARENT_BLACK; }
                s.mutate_effects().box_shadow.0 = vec![].into();
                let own = s.mutate_box();
                own.overflow_x = style::values::computed::Overflow::Visible;
                own.overflow_y = style::values::computed::Overflow::Visible;
            });
            if these.contains(up) { continue }
            for other in inside(doc, *up) { if !round.contains(&other) && !these.contains(&other) { hide(doc, other, &mut kept); } }
        }
        kept
    };
    // What lies over the page, such as the marks, comes last.
    let lies = |doc: &BaseDocument, id: NodeId| doc.get_node(id).is_some_and(|n| n.has_boxes()) && matches!(look(doc, id, "position").as_str(), "absolute" | "fixed") && !look(doc, id, "z-index").starts_with('-');
    let mut above: Vec<NodeId> = vec![];
    let mut stack = doc.try_root_element().map(|n| n.children.to_vec()).unwrap_or_default();
    while let Some(id) = stack.pop() {
        if folds.contains_key(&id) || turned.iter().any(|(own, _)| *own == id) || !doc.get_node(id).is_some_and(|n| n.is_element() && !crate::dom::is_svg(n)) { continue }
        if lies(doc, id) && !folds.keys().chain(turned.iter().map(|(id, _)| id)).any(|f| { let mut at = Some(*f); while let Some(up) = at { if up == id { return true } at = doc.get_node(up).and_then(|n| n.parent); } false }) { above.push(id); continue }
        // What is cut off at the edge of a box stays in it.
        if ["overflow-x", "overflow-y"].iter().any(|side| look(doc, id, side) != "visible") { continue }
        stack.extend(doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default());
    }
    // First everything else.
    let mut kept = vec![];
    let mut words = vec![];
    let mut ids: Vec<NodeId> = folds.keys().copied().collect();
    ids.sort_by_key(|id| id.as_u64());
    for id in above.iter().chain(turned.iter().map(|(id, _)| id)) { hide(doc, *id, &mut kept); }
    for id in &ids {
        for child in inside(doc, *id) { hide(doc, child, &mut kept); }
        if let Some(node) = doc.get_node_mut(*id) && node.flags.is_inline_root() {
            node.flags.remove(blitz_dom::node::NodeFlags::IS_INLINE_ROOT);
            words.push(*id);
        }
    }
    blitz_paint::paint_scene(scene, doc, 1.0, w, h, 0, 0);
    back(doc, kept);
    for id in words { if let Some(node) = doc.get_node_mut(id) { node.flags.insert(blitz_dom::node::NodeFlags::IS_INLINE_ROOT); } }
    for id in ids {
        let fold = &folds[&id];
        let (Some((x, y)), Some(end)) = (start(doc, id), fold.parts.last().map(|p| p.to)) else { continue };
        let kept = only(doc, &[id], true);
        let mut strip = anyrender::Scene::new();
        blitz_paint::paint_scene(&mut strip, doc, 1.0, w, h.max(((y + end) * SCALE).ceil() as u32 + 200), 0, 0);
        back(doc, kept);
        for p in &fold.parts {
            let wide = if p.spans { fold.whole } else { fold.wide };
            let room = fold.gap / 2.0;
            let last = p.to == end;
            let clip = Rect::new(x + p.over - room, y + p.from + p.down - if p.from == 0.0 { room } else { 0.0 }, x + p.over + wide + room, y + p.shows.min(p.foot - p.down) + p.down + if last { room } else { 0.0 });
            let clip = Rect::new(clip.x0 * SCALE, (clip.y0 * SCALE).round(), clip.x1 * SCALE, (clip.y1 * SCALE).round());
            scene.push_clip_layer(peniko::Fill::NonZero, Affine::IDENTITY, &clip);
            scene.append_scene(strip.clone(), Affine::translate((p.over * SCALE, (p.down * SCALE).round())));
            scene.pop_layer();
        }
        rules(scene, doc, id, fold, (x, y));
    }
    for (id, inside) in turned {
        let mut kept = only(doc, &[id], false);
        for id in inside { hide(doc, id, &mut kept); }
        let mut flat = anyrender::Scene::new();
        blitz_paint::paint_scene(&mut flat, doc, 1.0, w, h, 0, 0);
        back(doc, kept);
        crate::turns::draw(scene, doc, id, flat, (w, h));
    }
    if above.is_empty() { return }
    let kept = only(doc, &above, false);
    blitz_paint::paint_scene(scene, doc, 1.0, w, h, 0, 0);
    back(doc, kept);
}

/// The lines between the columns.
fn rules(scene: &mut impl anyrender::PaintScene, doc: &BaseDocument, id: NodeId, fold: &Fold, (x, y): (f64, f64)) {
    const SCALE: f64 = crate::dom::DENSITY as f64;
    let all = said(doc, id, "column-rule");
    let (mut wide, mut style, mut colour) = (3.0, "none".to_string(), look(doc, id, "color"));
    for one in crate::controls::split(&all, ' ').into_iter().chain([said(doc, id, "column-rule-width").as_str(), &said(doc, id, "column-rule-style"), &said(doc, id, "column-rule-color")]).map(str::trim).filter(|o| !o.is_empty()) {
        if let Some(own) = one.strip_suffix("px").and_then(|v| v.parse().ok()) { wide = own; }
        else if matches!(one, "solid" | "dotted" | "dashed" | "double" | "none" | "hidden" | "groove" | "ridge" | "inset" | "outset") { style = one.into(); }
        else if matches!(one, "thin" | "medium" | "thick") { wide = match one { "thin" => 1.0, "medium" => 3.0, _ => 5.0 }; }
        else { colour = one.into(); }
    }
    if matches!(style.as_str(), "none" | "hidden") || wide == 0.0 { return }
    let c = crate::script::colour(doc, &colour);
    if c.len() < 4 { return }
    let ink = blitz_dom::util::Color::new([c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0]);
    for pair in fold.parts.windows(2).filter(|p| !p[0].spans && !p[1].spans) {
        let mid = x + if fold.right { pair[1].over + fold.wide } else { pair[0].over + fold.wide } + fold.gap / 2.0;
        let (top, foot) = (y + pair[0].from + pair[0].down, y + pair[0].foot);
        let line = kurbo::Line::new((mid * SCALE, top * SCALE), (mid * SCALE, foot * SCALE));
        let own = wide * SCALE;
        let stroke = kurbo::Stroke::new(own).with_caps(kurbo::Cap::Butt);
        let stroke = match style.as_str() { "dashed" => stroke.with_dashes(0.0, [own * 2.0, own]), "dotted" => stroke.with_caps(kurbo::Cap::Round).with_dashes(0.0, [0.0, own * 2.0]), _ => stroke };
        scene.stroke(&stroke, Affine::IDENTITY, ink, None, &line, anyrender::AntiAliasing::default());
    }
}
