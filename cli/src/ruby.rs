//! How to say a word, set small over it: `<ruby>`. The engine puts the small letters behind the word. A browser centres
//! them over it, spreads the shorter of the two, and lets long ones reach a little over the words beside it.

use crate::dom::{DENSITY, rect_of, text_boxes, text_of, value_of};
use crate::fit::{Fix, ROOM, Work, elements};
use blitz_dom::{BaseDocument, Node, NodeId};
use std::collections::HashMap;

const SCALE: f64 = DENSITY as f64;
fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }
fn tag(node: &Node) -> &str { node.element_data().map_or("", |e| &e.name.local) }
fn keep(doc: &BaseDocument, id: NodeId, fix: &mut Fix, names: &[&str]) { for name in names { fix.said.insert(name.to_string(), look(doc, id, name)); } }

/// Every `<ruby>` that is shown as one, and the small words in it, each with the text it goes over.
fn all(doc: &BaseDocument, work: &Work) -> Vec<(NodeId, Vec<(NodeId, Vec<NodeId>)>)> {
    let mut out = vec![];
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id).filter(|n| tag(n) == "ruby") else { continue };
        let (mut pairs, mut under) = (vec![], vec![]);
        for child in &node.children {
            let Some(one) = doc.get_node(*child) else { continue };
            match tag(one) {
                "rt" if look(doc, *child, "display") != "none" => pairs.push((*child, std::mem::take(&mut under))),
                "rp" | "rt" | "rtc" => {}
                _ => { let mut stack = vec![*child]; while let Some(at) = stack.pop() { let Some(n) = doc.get_node(at) else { continue }; if n.is_text_node() { if !text_of(doc, at).trim().is_empty() { under.push(at) } } else { stack.extend(n.children.iter().rev()) } } }
            }
        }
        if !pairs.is_empty() { out.push((id, pairs)); }
    }
    out
}

/// How far a typeface goes above and below its line in dots, and how much of that is outside its letters' own square.
fn face(doc: &BaseDocument, text: NodeId) -> Option<(f64, f64, f64, f64)> {
    let root = crate::dom::text_root(doc, text)?;
    let own = root.element_data()?.inline_layout_data.as_ref()?;
    let range = own.offset_map.layout_range(text.as_u64())?;
    let run = own.layout.lines().flat_map(|l| l.items()).find_map(|item| match item { parley::PositionedLayoutItem::GlyphRun(run) if run.run().text_range().start < range.end && run.run().text_range().end > range.start => Some(run), _ => None })?;
    let (over, under) = (run.span_metrics().ascent.round() as f64, run.span_metrics().descent.round() as f64);
    let em = run.run().font_size() as f64 / (over + under);
    Some((over, under, over - (over * em).round(), under - (under * em).round()))
}

/// How many letters can be moved apart: those of a script that has no spaces.
fn loose(words: &str) -> usize { if words.chars().all(|c| c as u32 >= 0x2e80) { words.chars().count().max(1) } else { 1 } }
fn words(doc: &BaseDocument, all: &[NodeId]) -> String { all.iter().map(|t| text_of(doc, *t)).collect::<String>().trim().to_string() }

/// Whether there is something to say on that side of a `<ruby>` for its small letters to reach over.
fn beside(doc: &BaseDocument, id: NodeId, after: bool) -> bool {
    let Some(up) = doc.get_node(id).and_then(|n| n.parent).and_then(|p| doc.get_node(p)) else { return false };
    let Some(at) = up.children.iter().position(|c| *c == id) else { return false };
    let next = if after { up.children.get(at + 1) } else { at.checked_sub(1).and_then(|at| up.children.get(at)) };
    next.is_some_and(|n| doc.get_node(*n).is_some_and(|o| tag(o) != "ruby" && tag(o) != "br") && { let own = text_of(doc, *n); !own.is_empty() && own.trim() != "" })
}

/// Lifts the small words out of the line.
pub fn shape(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for (id, pairs) in all(doc, work) {
        out.insert(id, Fix { said: [("display".into(), "ruby".into())].into(), ..Default::default() });
        for (small, _) in pairs {
            let Some((over, under, ..)) = doc.get_node(small).and_then(|n| n.children.first().copied()).and_then(|t| face(doc, t)) else { continue };
            let mut fix = Fix { own: format!("position:absolute;display:block;white-space:nowrap;text-indent:0px;text-align:center;margin:0px;line-height:{}px;", (over + under) / SCALE), ..Default::default() };
            keep(doc, small, &mut fix, &["position", "display", "white-space", "white-space-collapse", "text-wrap-mode", "text-wrap", "text-indent", "text-align", "line-height", "letter-spacing", "box-sizing"]);
            // It flows with the words, so it has no size, and the layout may still hold what it was given last time.
            for (name, own) in [("display", "ruby-text"), ("width", "auto"), ("height", "auto")] { fix.said.insert(name.into(), own.into()); }
            let Some(style) = doc.get_node(small).and_then(|n| n.primary_styles()) else { continue };
            use style::values::computed::Margin;
            let far = |m: Margin| match m { Margin::LengthPercentage(l) => l.to_length().map_or(0.0, |l| l.px()), _ => 0.0 };
            let (m, p) = (style.get_margin(), style.get_padding());
            let near = |l: &style::values::computed::NonNegativeLengthPercentage| l.0.to_length().map_or(0.0, |l| l.px());
            for (name, four) in [("margin", [far(m.margin_top.clone()), far(m.margin_right.clone()), far(m.margin_bottom.clone()), far(m.margin_left.clone())]), ("padding", [near(&p.padding_top), near(&p.padding_right), near(&p.padding_bottom), near(&p.padding_left)])] {
                let [t, r, b, l] = four.map(|v| format!("{v}px"));
                fix.said.insert(name.into(), if t == r && r == b && b == l { t.clone() } else if t == b && r == l { format!("{t} {r}") } else if r == l { format!("{t} {r} {b}") } else { format!("{t} {r} {b} {l}") });
                for (side, own) in [("top", t), ("right", r), ("bottom", b), ("left", l)] { fix.said.insert(format!("{name}-{side}"), own); }
            }
            out.insert(small, fix);
        }
    }
    out
}

/// Makes room for small words that are longer than what they go over, and spreads those that are shorter.
pub fn space(doc: &BaseDocument, work: &mut Work, fixes: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    work.over.clear();
    for (id, pairs) in all(doc, work) {
        let (mut more, mut count, mut ends) = (0.0, 0, [0.0; 2]);
        let last = pairs.len() - 1;
        for (at, (small, under)) in pairs.iter().enumerate() {
            if !fixes.contains_key(small) { continue }
            let Some(own) = rect_of(doc, *small) else { continue };
            let wide: f64 = under.iter().flat_map(|t| text_boxes(doc, *t, 0, text_of(doc, *t).len())).map(|r| r.width()).sum();
            let n = loose(&words(doc, under));
            count += n;
            let spare = own.width - wide;
            if spare > 0.0 {
                more += spare;
                let reach = (spare / 2.0 / n as f64).min(px(doc, *small, "font-size") / 2.0);
                if at == 0 && beside(doc, id, false) { ends[0] = reach; }
                if at == last && beside(doc, id, true) { ends[1] = reach; }
            } else if spare < 0.0 {
                let say = text_of(doc, *small);
                let each = match loose(say.trim()) { 1 => 0.0, n => -spare / n as f64 };
                out.insert(*small, Fix { own: format!("box-sizing:border-box;width:{wide}px;{}", if each > 0.0 { format!("letter-spacing:{each}px;text-align:left;padding-left:{}px;", each / 2.0) } else { String::new() }), ..Default::default() });
            }
        }
        if more <= 0.0 || count == 0 { continue }
        let (each, single) = (more / count as f64, count == 1 || pairs.iter().all(|(_, u)| loose(&words(doc, u)) == 1));
        // One word stays as it is, with the room at its ends.
        let (mut between, side) = if single { (0.0, more / 2.0) } else { (each, each / 2.0) };
        // The room after the last letter counts too, and none can be taken back behind it.
        if side - ends[1] < between { between = (more - ends[1] - side) / count as f64; }
        if last == 0 { work.over.insert(id, (side, (side - between).max(ends[1]))); }
        let gap = |wide: f64| format!("{ROOM}display:inline;position:static;font-size:0;line-height:0;letter-spacing:{wide}px;");
        let mut fix = Fix { before: gap(side - ends[0]), after: gap((side - ends[1] - between).max(0.0)), ..Default::default() };
        if between > 0.0 { keep(doc, id, &mut fix, &["letter-spacing"]); fix.own = format!("letter-spacing:{between}px;"); for (small, _) in &pairs { out.entry(*small).or_insert_with(|| Fix { own: "letter-spacing:normal;".into(), ..Default::default() }); } }
        out.insert(id, fix);
    }
    out
}

/// Puts the small words over the others, and makes a line taller where they would touch the one above it.
pub fn seat(doc: &BaseDocument, work: &Work, fixes: &HashMap<NodeId, Fix>, out: &mut HashMap<NodeId, Fix>) {
    for (id, pairs) in all(doc, work) {
        let between = if fixes.get(&id).is_some_and(|f| f.own.contains("letter-spacing")) { px(doc, id, "letter-spacing") } else { 0.0 };
        let mut lift: f64 = 0.0;
        for (small, under) in &pairs {
            let (Some(own), Some(first), Some(say)) = (rect_of(doc, *small).filter(|_| fixes.contains_key(small)), under.first(), doc.get_node(*small).and_then(|n| n.children.first().copied())) else { continue };
            let boxes: Vec<_> = under.iter().flat_map(|t| text_boxes(doc, *t, 0, text_of(doc, *t).len())).collect();
            let (Some(from), Some(base), Some(top)) = (boxes.first().copied(), face(doc, *first), face(doc, say)) else { continue };
            let right = boxes.iter().filter(|r| (r.y0 - from.y0).abs() < 1.0).fold(from.x1, |far, r| far.max(r.x1));
            let (left, right) = work.over.get(&id).map_or((from.x0, right - between), |(a, b)| (from.x0 - a, right + b));
            let (x, y) = ((left + right - own.width) / 2.0, from.y0 + (base.2 + top.3) / SCALE - own.height);
            out.insert(*small, Fix { own: format!("margin-left:{}px;margin-top:{}px;", x - own.x, y - own.y), ..Default::default() });
            if let Some(low) = above(doc, *first, from.y0) { lift = lift.max(low - y); }
        }
        if lift > 0.01 && let Some(first) = pairs[0].1.first() && let Some((over, under, ..)) = face(doc, *first) {
            let line = look(doc, id, "line-height").trim_end_matches("px").parse::<f64>().map_or(over + under, |l| l * SCALE);
            // Something with no width that stands on the line and is that much taller.
            let tall = (over + ((line - over - under) / 2.0).floor()) / SCALE + lift;
            let Some(small) = pairs.last().map(|p| p.0) else { continue };
            if let Some(fix) = out.get_mut(&small) { fix.nudge = [0.0; 4]; }
            let had = fixes.get(&id).map(|f| f.before.clone()).unwrap_or_default();
            let wide = had.rsplit("letter-spacing:").next().and_then(|v| v.split("px").next()).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
            out.insert(id, Fix { before: format!("content:\"\";display:inline-block;position:static;letter-spacing:normal;width:{}px;margin-right:{}px;height:{tall}px;vertical-align:baseline;", wide.max(0.0), wide.min(0.0)), ..Default::default() });
        }
    }
}

/// Where the letters end of the line above the one these words are on.
fn above(doc: &BaseDocument, text: NodeId, top: f64) -> Option<f64> {
    let low = |root: &Node, most: f64| {
        let own = root.element_data()?.inline_layout_data.as_ref()?;
        let l = root.unrounded_layout();
        let from = rect_of(doc, root.id)?.y + (l.border.top + l.padding.top) as f64;
        own.layout.lines().filter_map(|line| line.items().filter_map(|i| match i { parley::PositionedLayoutItem::GlyphRun(run) => {
            let (over, under) = (run.span_metrics().ascent.round() as f64, run.span_metrics().descent.round() as f64);
            Some(from + (run.baseline() as f64 + (under * run.run().font_size() as f64 / (over + under)).round()) / SCALE)
        }, _ => None }).reduce(f64::max)).filter(|y| *y < most).last()
    };
    let root = crate::dom::text_root(doc, text)?;
    let here = top + 2.0;
    if let Some(own) = low(root, here) { return Some(own); }
    let up = doc.get_node(root.parent?)?;
    let at = up.children.iter().position(|c| *c == root.id)?;
    let last = up.children[..at].iter().rev().find_map(|c| doc.get_node(*c).filter(|n| n.is_element() && n.has_boxes()))?;
    low(last, here)
}
