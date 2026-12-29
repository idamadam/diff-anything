//! Boxes that a browser makes and the engine has none for: what a closed `<details>` holds, the caption of a table, a
//! text cut off after so many lines. As in `fit.rs`, each is said in CSS that the engine does know. What is cut off or
//! put away is only left out of the picture, in `dress`, after which nobody asks where anything is.

use crate::dom::{DENSITY, Pages, html_name, rect_of, text_of, value_of};
use crate::fit::{Fix, Work, elements};
use blitz_dom::{BaseDocument, Node, NodeId};
use std::collections::{HashMap, HashSet};

/// The engine's own style sheet hides what is in a closed `<details>`. A browser lays it out and doesn't show it.
pub fn sheet() -> String {
    blitz_dom::DEFAULT_CSS.replace("details:not([open])>:not(summary:first-of-type) {\n    display: none !important;", "details:not([open])>:not(summary:first-of-type) {")
}

/// A table with its caption, or a closed `<details>`, whose size is not settled yet.
#[derive(Default)]
pub struct Boxes { left: Vec<NodeId>, started: bool }
impl Boxes { pub fn done(&self) -> bool { self.left.is_empty() } }

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }
fn tag(node: &Node) -> &str { node.element_data().map_or("", |e| &e.name.local) }
fn has(node: &Node, name: &str) -> bool { node.attrs().is_some_and(|all| all.iter().any(|a| &*a.name.local == name)) }
fn keep(doc: &BaseDocument, id: NodeId, fix: &mut Fix, names: &[&str]) { for name in names { fix.said.insert(name.to_string(), look(doc, id, name)); } }
fn kids(doc: &BaseDocument, id: NodeId) -> Vec<NodeId> { doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default() }
fn blank(doc: &BaseDocument, id: NodeId) -> bool { doc.get_node(id).is_none_or(|n| !n.is_element() && (!n.is_text_node() || text_of(doc, id).trim().is_empty())) }

/// Whether this is a `<details>` that is closed, laid out as a plain block.
pub fn shut(doc: &BaseDocument, node: &Node) -> bool {
    tag(node) == "details" && !has(node, "open") && matches!(look(doc, node.id, "display").as_str(), "block" | "flow-root" | "list-item" | "inline-block" | "table-cell")
}
fn summary(doc: &BaseDocument, details: NodeId) -> Option<NodeId> { kids(doc, details).into_iter().find(|c| doc.get_node(*c).is_some_and(|n| tag(n) == "summary")) }
/// What a closed one doesn't show, blank text aside.
fn away(doc: &BaseDocument, details: NodeId) -> Vec<NodeId> {
    let own = summary(doc, details);
    kids(doc, details).into_iter().filter(|c| Some(*c) != own && !blank(doc, *c)).collect()
}
fn caption(doc: &BaseDocument, table: NodeId) -> Option<NodeId> {
    matches!(look(doc, table, "display").as_str(), "table" | "inline-table").then(|| kids(doc, table).into_iter().find(|c| doc.get_node(*c).is_some_and(|n| n.is_element()) && look(doc, *c, "display") == "table-caption")).flatten()
}

/// How narrow a table's caption lets it be.
pub fn narrowest(doc: &mut BaseDocument, table: NodeId) -> f64 {
    let Some(id) = kids(doc, table).into_iter().find(|c| doc.get_node(*c).is_some_and(|n| n.is_element() && tag(n) == "caption")) else { return 0.0 };
    crate::fit::alone(doc, id, true) + px(doc, id, "margin-left") + px(doc, id, "margin-right")
}

/// The first step, by nothing but what the style sheets say.
pub fn shape(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    work.boxes = Boxes::default();
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id) else { continue };
        let display = look(doc, id, "display");
        if display.starts_with("-webkit-") {
            // Of the old flexible boxes, the one that cuts a text off is what pages still have.
            let most = crate::controls::ours(doc, id, "-webkit-line-clamp");
            let (cut, line) = (most.parse::<usize>().is_ok_and(|n| n > 0), display.contains("inline"));
            let own = match (cut, line) { (true, false) => "flow-root", (true, true) => "inline-block", (false, false) => "flex", _ => "inline-flex" };
            out.insert(id, Fix { own: format!("display:{own};{}", if cut { format!("line-clamp:{most};") } else if crate::controls::ours(doc, id, "-webkit-box-orient") == "vertical" { "flex-direction:column;".into() } else { String::new() }), said: [("display".into(), if cut { own.into() } else { display })].into(), ..Default::default() });
        } else if tag(node) == "details" && !has(node, "open") {
            let hidden = away(doc, id);
            if hidden.is_empty() { continue }
            if !shut(doc, node) {
                for child in hidden { let mut fix = Fix { own: "display:none;".into(), ..Default::default() }; keep(doc, child, &mut fix, &["display"]); out.insert(child, fix); }
                continue;
            }
            work.boxes.left.push(id);
            let mut fix = Fix { own: "overflow-x:clip;overflow-y:clip;".into(), ..Default::default() };
            keep(doc, id, &mut fix, &["overflow", "overflow-x", "overflow-y"]);
            // It ends in something that `seat` can pull up to right under the summary.
            if node.after().is_none() { fix.after = "content:\"\";display:block;position:static;float:none;clear:both;box-sizing:border-box;width:0px;height:1px;margin:0px;padding:0px;border:0px;".into(); }
            out.entry(id).or_insert_with(Fix::default).own.push_str(&fix.own);
            if let Some(held) = out.get_mut(&id) { held.after = fix.after; held.said.extend(fix.said); }
            // What is put away keeps its margin to itself.
            let (first, over) = (hidden[0], summary(doc, id).map_or(0.0, |s| px(doc, s, "margin-bottom")));
            if over > 0.0 && doc.get_node(first).is_some_and(|n| n.is_element()) {
                let own = px(doc, first, "margin-top");
                if own > 0.0 { let mut fix = Fix { own: format!("margin-top:{}px;", own + over), ..Default::default() }; keep(doc, first, &mut fix, &["margin", "margin-top"]); out.insert(first, fix); }
            }
        } else if let Some(own) = caption(doc, id) {
            work.boxes.left.push(id);
            let mut fix = Fix { own: "position:absolute;".into(), ..Default::default() };
            keep(doc, own, &mut fix, &["display", "position", "width"]);
            out.insert(own, fix);
        }
    }
    out
}

/// The nearest thing before or after a box that takes up room beside it.
fn beside(doc: &BaseDocument, id: NodeId, after: bool) -> Option<NodeId> {
    let all = kids(doc, doc.get_node(id)?.parent?);
    let at = all.iter().position(|c| *c == id)?;
    let takes = |c: &&NodeId| !blank(doc, **c) && doc.get_node(**c).is_some_and(|n| !n.is_element() || (look(doc, **c, "display") != "none" && look(doc, **c, "float") == "none" && !matches!(look(doc, **c, "position").as_str(), "absolute" | "fixed")));
    if after { all[at + 1..].iter().find(takes).copied() } else { all[..at].iter().rev().find(takes).copied() }
}

/// Puts each caption above or below its table, and closes each `<details>` under its summary: the innermost first, as
/// how tall it is goes into what is round it.
pub fn seat(doc: &BaseDocument, work: &mut Work, fixes: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out: HashMap<NodeId, Fix> = HashMap::new();
    if !work.boxes.started {
        work.boxes.started = true;
        // A caption is as wide as its table, and how wide that is stands by now.
        for table in &work.boxes.left {
            let (Some(own), Some(r)) = (caption_of(doc, *table, fixes), rect_of(doc, *table)) else { continue };
            let edge = if look(doc, own, "box-sizing") == "border-box" { 0.0 } else { ["left", "right"].iter().map(|s| px(doc, own, &format!("padding-{s}")) + px(doc, own, &format!("border-{s}-width"))).sum() };
            out.insert(own, Fix { own: format!("width:{}px;", (r.width - px(doc, own, "margin-left") - px(doc, own, "margin-right") - edge).max(0.0)), ..Default::default() });
        }
        crate::ruby::seat(doc, work, fixes, &mut out);
        if !out.is_empty() { return out; }
    }
    let left: HashSet<NodeId> = work.boxes.left.iter().copied().collect();
    let mut holds = HashSet::new();
    for id in &left {
        let mut at = doc.get_node(*id).and_then(|n| n.parent);
        while let Some(up) = at { if left.contains(&up) { holds.insert(up); } at = doc.get_node(up).and_then(|n| n.parent); }
    }
    work.boxes.left.retain(|id| holds.contains(id));
    for id in left.difference(&holds).copied() {
        let Some(node) = doc.get_node(id).filter(|n| n.has_boxes()) else { continue };
        let Some(r) = rect_of(doc, id) else { continue };
        if tag(node) == "details" {
            let end = match summary(doc, id).map(|s| (s, px(doc, s, "margin-bottom"))).or(node.before().map(|b| (b, 0.0))) { Some((top, more)) => rect_of(doc, top).map(|t| t.y + t.height + more), None => None };
            let Some(end) = end else { continue };
            if fixes.get(&id).is_some_and(|f| !f.after.is_empty()) && let Some(at) = node.after().and_then(|a| rect_of(doc, a)) {
                out.insert(id, Fix { after: format!("margin-top:{}px;", end - 1.0 - at.y), ..Default::default() });
            } else {
                let edge = |s: &str| px(doc, id, &format!("padding-{s}")) + px(doc, id, &format!("border-{s}-width"));
                out.insert(id, Fix { own: format!("height:{}px;", end - r.y + if look(doc, id, "box-sizing") == "border-box" { edge("bottom") } else { -edge("top") }), ..Default::default() });
            }
            continue;
        }
        let (Some(own), Some(up)) = (caption_of(doc, id, fixes), node.parent) else { continue };
        let Some(c) = rect_of(doc, own) else { continue };
        let (over, under) = (px(doc, own, "margin-top"), px(doc, own, "margin-bottom"));
        let (tall, low) = (c.height + over + under, look(doc, own, "caption-side") == "bottom");
        let wanted = if low { r.y + r.height + over } else { r.y - tall + over };
        let mut fix = Fix { own: format!("margin-top:{}px;margin-left:{}px;margin-bottom:0px;", over + wanted - c.y, r.x - c.x + 2.0 * px(doc, own, "margin-left")), ..Default::default() };
        keep(doc, own, &mut fix, &["margin", "margin-top", "margin-left", "margin-bottom"]);
        out.insert(own, fix);
        // The table keeps that much room free. In a block its margin and its neighbour's are one, so it goes by where that is.
        let (side, way) = if low { ("bottom", 3) } else { ("top", 1) };
        let (name, own) = (format!("margin-{side}"), px(doc, id, &format!("margin-{side}")));
        let mut fix = Fix::default();
        fix.nudge[way] = if low { tall } else { -tall };
        keep(doc, id, &mut fix, &["margin", &name]);
        let block = look(doc, id, "display") == "table" && matches!(look(doc, up, "display").as_str(), "block" | "list-item" | "flow-root" | "table-cell" | "inline-block") && look(doc, id, "float") == "none" && !matches!(look(doc, id, "position").as_str(), "absolute" | "fixed");
        let room = match beside(doc, id, low) {
            Some(next) if block => {
                let at = if doc.get_node(next).is_some_and(|n| n.is_element()) { rect_of(doc, next).map(|n| if low { n.y - r.y - r.height } else { r.y - n.y - n.height }) } else { None };
                // One that has a caption on the same side of the gap has not moved off yet.
                at.unwrap_or(own) + tall
            }
            None if block && look(doc, up, "display") == "block" && matches!(look(doc, up, "overflow-y").as_str(), "visible" | "clip") && px(doc, up, &format!("padding-{side}")) + px(doc, up, &format!("border-{side}-width")) == 0.0 && doc.get_node(up).and_then(|n| n.primary_styles()).is_some_and(|s| format!("{:?}", s.slow_clone_height()) == "Auto") => {
                // Its margin is its parent's too, and would take the room outside.
                let mut round = Fix { own: format!("padding-{side}:{tall}px;margin-{side}:{}px;", px(doc, up, &name).max(own)), ..Default::default() };
                keep(doc, up, &mut round, &["padding", &format!("padding-{side}"), "margin", &name]);
                out.insert(up, round);
                0.0
            }
            _ => own + tall,
        };
        fix.own = format!("{name}:{room}px;");
        out.insert(id, fix);
    }
    out
}

/// The caption of a table, now that it is set apart.
fn caption_of(doc: &BaseDocument, table: NodeId, fixes: &HashMap<NodeId, Fix>) -> Option<NodeId> {
    if doc.get_node(table).is_none_or(|n| tag(n) == "details") { return None; }
    kids(doc, table).into_iter().find(|c| fixes.get(c).is_some_and(|f| f.said.get("display").is_some_and(|d| d == "table-caption")))
}

/// How many lines a box shows, where it says so.
pub fn lines(doc: &BaseDocument, id: NodeId) -> Option<usize> { look(doc, id, "line-clamp").split(' ').next()?.parse().ok().filter(|n| *n > 0) }

/// The lines of words in a box, down through the blocks in it: what they are laid out in, which one, and where each ends.
pub fn lines_in(doc: &BaseDocument, id: NodeId) -> Vec<(NodeId, usize, f64)> {
    fn walk(doc: &BaseDocument, id: NodeId, out: &mut Vec<(NodeId, usize, f64)>) {
        let Some(node) = doc.get_node(id) else { return };
        if let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()) {
            let Some(at) = rect_of(doc, id) else { return };
            let l = node.unrounded_layout();
            let mut end = at.y + (l.border.top + l.padding.top) as f64;
            // Where one ends in the layout is a whole dot. How tall they are is not.
            out.extend(text.layout.lines().enumerate().map(|(n, line)| { end += line.metrics().line_height as f64 / DENSITY as f64; (id, n, end) }));
            return;
        }
        for child in node.layout_children.borrow().as_ref().map(|all| all.to_vec()).unwrap_or_default() { walk(doc, child, out); }
    }
    let mut out = vec![];
    walk(doc, id, &mut out);
    out
}

/// Leaves out of the picture what a browser doesn't show, and puts three dots where it cuts a text off.
pub fn dress(pages: &mut Pages, count: usize) {
    for page in 0..=count {
        pages.with(page, |doc| {
            let (mut styles, mut words): (Vec<(NodeId, String)>, Vec<(NodeId, String)>) = Default::default();
            for id in elements(doc, &None) {
                let Some(node) = doc.get_node(id).filter(|n| n.has_boxes()) else { continue };
                if shut(doc, node) {
                    for child in away(doc, id) {
                        if !doc.get_node(child).is_some_and(|n| n.is_element()) {
                            // Loose words have no element to hide, so they are seen through.
                            let ink = look(doc, id, "color");
                            styles.push((id, format!("color:transparent!important;border-color:{};", ["top", "right", "bottom", "left"].map(|s| look(doc, id, &format!("border-{s}-color"))).join(" "))));
                            if let Some(own) = summary(doc, id) && look(doc, own, "color") == ink { styles.push((own, format!("color:{ink};"))); }
                            continue;
                        }
                        let mut stack = vec![child];
                        while let Some(at) = stack.pop() { if doc.get_node(at).is_some_and(|n| n.is_element()) { styles.push((at, "visibility:hidden!important;".into())); stack.extend(kids(doc, at)); } }
                    }
                }
                cut(doc, id, &mut words);
                hyphens(doc, node, &mut words);
            }
            let mut all: HashMap<NodeId, String> = HashMap::new();
            for (id, css) in styles { all.entry(id).or_insert_with(|| doc.get_node(id).and_then(|n| n.attrs()).and_then(|a| a.iter().find(|a| &*a.name.local == "style")).map(|a| a.value.to_string()).unwrap_or_default()).push_str(&format!(";{css}")); }
            for (id, css) in all { doc.mutate().set_attribute(id, html_name("style"), &css); }
            for (id, own) in words { doc.mutate().set_node_text(id, &own); }
        });
    }
}

/// A place where a word may be broken shows its hyphen once a line ends there.
fn hyphens(doc: &BaseDocument, node: &Node, out: &mut Vec<(NodeId, String)>) {
    let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()).filter(|t| t.text.contains('\u{ad}')) else { return };
    let mut made: HashMap<NodeId, String> = HashMap::new();
    for end in text.layout.lines().map(|l| l.text_range().end).filter(|end| *end < text.text.len() && text.text[..*end].ends_with('\u{ad}')) {
        let Some((id, _)) = text.offset_map.source_position(end - 1, blitz_dom::node::Affinity::Downstream) else { continue };
        let id = NodeId::from_u64(id);
        if out.iter().any(|(own, _)| *own == id) { continue }
        let own = made.entry(id).or_insert_with(|| text_of(doc, id));
        // Each before it is still there, or is a hyphen now, one letter for one.
        let nth = text.text[..end].chars().filter(|c| *c == '\u{ad}').count() - text.offset_map.layout_range(id.as_u64()).map_or(0, |r| text.text[..r.start].chars().filter(|c| *c == '\u{ad}').count());
        let mut seen = 0;
        *own = own.chars().map(|c| if matches!(c, '\u{ad}' | '\u{2010}') { seen += 1; if seen == nth { '\u{2010}' } else { c } } else { c }).collect();
    }
    out.extend(made.into_iter().map(|(id, own)| (id, own.replace('\u{2010}', "-"))));
}

/// Where a line is cut off, what its words come to with three dots at the end.
fn cut(doc: &BaseDocument, id: NodeId, out: &mut Vec<(NodeId, String)>) {
    let Some(node) = doc.get_node(id) else { return };
    let clamp = lines(doc, id).map(|most| (most, lines_in(doc, id))).filter(|(most, all)| all.len() > *most);
    let (root, line) = if let Some((most, all)) = &clamp { (all[most - 1].0, all[most - 1].1) }
        else if look(doc, id, "text-overflow").contains("ellipsis") && look(doc, id, "overflow-x") != "visible" && node.element_data().is_some_and(|e| e.inline_layout_data.is_some() && e.text_input_data().is_none()) { (id, usize::MAX) } else { return };
    let Some(base) = doc.get_node(root) else { return };
    let Some(text) = base.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { return };
    let l = base.unrounded_layout();
    let room = (l.size.width - l.padding.left - l.padding.right - l.border.left - l.border.right) * DENSITY;
    let mut nodes = vec![];
    let mut stack = vec![id];
    while let Some(at) = stack.pop() { let Some(n) = doc.get_node(at) else { continue }; if n.is_text_node() { nodes.push(at) } else { stack.extend(n.children.iter().rev()) } }
    for (at, own) in text.layout.lines().enumerate() {
        if line != usize::MAX && at != line { continue }
        let m = own.metrics();
        if line == usize::MAX && m.advance - m.hanging_advance <= room + 0.5 { continue }
        // Three dots are as wide as this in nearly every typeface.
        let dots = own.runs().next().map_or(0.0, |r| r.font_size());
        let (mut end, mut far) = (own.text_range().start, 0.0);
        for run in own.runs() { for c in run.visual_clusters() { let Some(x) = c.visual_offset() else { continue }; let x = x - m.offset + c.advance(); if x + dots <= room + 0.5 && x >= far { far = x; end = c.text_range().end; } } }
        if line != usize::MAX { let all = &text.text[own.text_range().start..end]; end = own.text_range().start + all.trim_end().len(); }
        let stop = own.text_range().end;
        let mut dotted = false;
        for one in &nodes {
            let Some(range) = text.offset_map.layout_range(one.as_u64()) else { if clamp.is_some() && dotted { out.push((*one, String::new())); } continue };
            if range.end <= end && !(range.end == end && !dotted) { continue }
            // In one line everything after it goes, or else only what was in this one.
            if line == usize::MAX && range.start >= stop && text.layout.len() > 1 { continue }
            let words = text_of(doc, *one);
            if dotted { out.push((*one, String::new())); continue }
            let mut keep = 0;
            for (at, c) in words.char_indices() { if text.offset_map.layout_offset(one.as_u64(), at + c.len_utf8()).is_some_and(|o| o <= end) { keep = at + c.len_utf8(); } else { break } }
            out.push((*one, format!("{}\u{2026}", words[..keep].trim_end_matches('\n'))));
            dotted = true;
        }
        break;
    }
}
