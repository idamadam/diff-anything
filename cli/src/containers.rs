//! `@container` and the units that go by a container (`cqi`, `cqw`, ...). The engine reads both and never says how big a
//! container is, so each question is asked here. The page's style sheets are read again with a mark in the place of each
//! question, which is put on the elements whose nearest container says yes.

use crate::controls::{split, until, without_comments};
use crate::fit::{FIT, Fix, elements};
use blitz_dom::{BaseDocument, NodeId};
use std::collections::HashMap;
use style::stylesheets::{DocumentStyleSheet, Origin};

/// A question that a style sheet asks: of a container with this name, if it has one.
struct Ask { name: String, query: String, wide: bool, tall: bool }

fn css_ends(css: &str, at: usize) -> bool { css[at..].starts_with(';') }

#[derive(Default)]
pub struct Held { sheets: HashMap<NodeId, (String, DocumentStyleSheet)>, asks: Vec<Ask>, units: bool }

const UNITS: [(&str, &str); 6] = [("cqmin", "min(var(--da-cqw,1vw),var(--da-cqh,1vh))"), ("cqmax", "max(var(--da-cqw,1vw),var(--da-cqh,1vh))"), ("cqi", "var(--da-cqw,1vw)"), ("cqw", "var(--da-cqw,1vw)"), ("cqb", "var(--da-cqh,1vh)"), ("cqh", "var(--da-cqh,1vh)")];

/// The units, with what each comes to in their place.
fn units(css: &str) -> String {
    let (mut out, mut from, bytes) = (String::new(), 0, css.as_bytes());
    for (at, _) in css.match_indices("cq") {
        let Some((unit, own)) = UNITS.iter().find(|(unit, _)| css[at..].starts_with(unit) && !css[at + unit.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_')) else { continue };
        let start = bytes[..at].iter().rposition(|b| !b.is_ascii_digit() && *b != b'.').map_or(0, |b| b + 1);
        if start == at || at < from { continue }
        let start = if start > 0 && matches!(bytes[start - 1], b'-' | b'+') && !(start > 1 && bytes[start - 2].is_ascii_alphanumeric()) { start - 1 } else { start };
        if start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || matches!(bytes[start - 1], b'-' | b'_' | b'#')) { continue }
        out += &css[from..start];
        out += &format!("calc({}*{own})", &css[start..at]);
        from = at + unit.len();
    }
    out + &css[from..]
}

/// `container: name / kind`, which the engine only knows as two properties.
fn longer(css: &str) -> String {
    let (mut out, mut rest) = (String::new(), css);
    while let Some(at) = rest.find("container:") {
        let from = at + "container:".len();
        let end = from + rest[from..].find([';', '}']).unwrap_or(rest.len() - from);
        out += &rest[..at];
        if rest[..at].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_')) { out += &rest[at..end]; }
        else { let (name, kind) = rest[from..end].split_once('/').unwrap_or((&rest[from..end], "normal")); out += &format!("container-name:{name};container-type:{kind}"); }
        rest = &rest[end..];
    }
    out + rest
}

/// Puts what an element must be marked with on what each selector is about, in front of a `::before` on it.
fn marked(head: &str, asks: &[usize]) -> String {
    split(head, ',').into_iter().map(|one| {
        let one = one.trim_end();
        let end = one.rfind("::").or_else(|| [":before", ":after", ":first-letter"].iter().find(|p| one.ends_with(**p)).map(|p| one.len() - p.len()));
        let (way, end) = (if end.is_some() { 'p' } else { 'q' }, end.unwrap_or(one.len()));
        let marks: String = asks.iter().map(|at| format!("[{FIT}~=\"{way}{at}\"]")).collect();
        format!("{}{}:where({marks}){}", &one[..end], if one[..end].trim().is_empty() || one[..end].ends_with([' ', '>', '+', '~']) { "*" } else { "" }, &one[end..])
    }).collect::<Vec<_>>().join(",")
}

impl Held {
    /// A style sheet, or what is in a rule, with each question turned into the mark of an element that it is so for.
    fn rewrite(&mut self, css: &str, asks: &[usize], inside: bool) -> String {
        let (mut out, mut own, mut at) = (String::new(), String::new(), 0);
        loop {
            let end = until(css, at, &['{', ';']);
            let Some(end) = end.filter(|end| css[*end..].starts_with('{')) else {
                let to = end.map_or(css.len(), |end| end + 1);
                if inside { own += &css[at..to]; } else { out += &css[at..to]; }
                at = to;
                if end.is_none() { break }
                continue;
            };
            let close = until(css, end + 1, &['}']).unwrap_or(css.len());
            let (head, body) = (css[at..end].trim(), &css[end + 1..close]);
            at = (close + 1).min(css.len());
            if let Some(said) = head.strip_prefix("@container") {
                let said = said.trim();
                let open = [" not", "not", " style(", "style(", "("].iter().filter_map(|w| said.find(w).filter(|at| !w.starts_with(['n', 's']) || *at == 0)).min().unwrap_or(said.len());
                let (name, query) = (said[..open].trim().to_string(), said[open..].trim().to_string());
                let tall = ["height", "block-size", "orientation", "aspect-ratio"].iter().any(|own| query.contains(own));
                let wide = tall || query.replace("style(", "").contains("width") || query.contains("inline-size");
                let n = self.asks.iter().position(|a| a.name == name && a.query == query).unwrap_or_else(|| { self.asks.push(Ask { name, query, wide, tall }); self.asks.len() - 1 });
                let more = [asks, &[n]].concat();
                out += &if inside { self.rewrite(body, &more, true) } else { format!("@media all{{{}}}", self.rewrite(body, &more, false)) };
            } else if ["@media", "@supports", "@layer", "@scope", "@starting-style"].iter().any(|own| head.starts_with(own)) {
                out += &format!("{head}{{{}}}", self.rewrite(body, asks, inside));
            } else if head.starts_with('@') || (asks.is_empty() && !body.contains("@container")) {
                out += &format!("{head}{{{body}}}");
            } else {
                // What a rule says itself goes by its own element, and the rules in it by theirs.
                let (all, nested) = self.parts(body, asks);
                if !all.trim().is_empty() { out += &format!("{}{{{all}}}", if asks.is_empty() { head.into() } else { marked(head, asks) }); }
                if !nested.is_empty() { out += &format!("{head}{{{nested}}}"); }
            }
        }
        if own.trim().is_empty() { return out }
        if asks.is_empty() { own + &out } else { format!("{}{{{own}}}{out}", marked("&", asks)) }
    }

    /// What a rule says, and the rules in it.
    fn parts(&mut self, body: &str, asks: &[usize]) -> (String, String) {
        let (mut own, mut nested, mut at) = (String::new(), String::new(), 0);
        while let Some(end) = until(body, at, &['{', ';']) {
            if css_ends(body, end) { own += &body[at..=end]; at = end + 1; continue }
            let close = until(body, end + 1, &['}']).unwrap_or(body.len());
            let to = (close + 1).min(body.len());
            nested += &body[at..to];
            at = to;
        }
        own += &body[at..];
        let nested = if nested.is_empty() { nested } else { self.rewrite(&nested, asks, true) };
        (own, nested)
    }

    /// Whether the page asks anything of its containers.
    pub fn asked(&self) -> bool { !self.asks.is_empty() || self.units }

    /// Reads the page's style sheets that ask about containers again. Says whether there was a new one.
    pub fn read(&mut self, doc: &mut BaseDocument, sheets: &[(NodeId, String)]) -> bool {
        use blitz_dom::node::SpecialElementData;
        let mut any = false;
        for (id, css) in sheets {
            if !css.contains("container:") && !css.contains("@container") && !UNITS.iter().any(|(unit, _)| css.contains(unit)) { continue }
            let on = doc.get_node(*id).and_then(|n| n.element_data()).and_then(|e| match &e.special_data { SpecialElementData::Stylesheet(own) => Some(own.clone()), _ => None });
            let Some(on) = on else { continue };
            if self.sheets.get(id).is_some_and(|(own, sheet)| own == css && *sheet == on) { continue }
            let css = without_comments(css);
            let new = units(&self.rewrite(&longer(&css), &[], false));
            self.units |= new.contains("--da-cqw") || new.contains("--da-cqh");
            let sheet = doc.make_stylesheet(&new, Origin::Author);
            doc.add_stylesheet_for_node(sheet.clone(), *id);
            self.sheets.insert(*id, (sheets.iter().find(|(own, _)| own == id).map(|(_, css)| css.clone()).unwrap_or_default(), sheet));
            any = true;
        }
        any
    }

    /// What each container answers, as it is laid out now, and only what is new since `held`.
    pub fn answer(&self, doc: &BaseDocument, held: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
        let mut out: HashMap<NodeId, Fix> = HashMap::new();
        let look = |id: NodeId, name: &str| crate::dom::value_of(doc, id, name);
        // What the nearest container that can be asked says, for what is in each element.
        let mut told: HashMap<NodeId, Vec<Option<bool>>> = HashMap::new();
        let none = vec![None; self.asks.len()];
        let root = doc.try_root_element().map(|n| n.id).into_iter();
        for id in root.chain(elements(doc, &None)) {
            let Some(node) = doc.get_node(id) else { continue };
            // Where an element says it by itself, there is no style sheet to read again.
            if let Some(own) = node.attrs().and_then(|all| all.iter().find(|a| &*a.name.local == "style")).map(|a| &*a.value).filter(|s| s.contains("cq")) {
                let own: String = split(own, ';').into_iter().filter(|one| units(one) != *one).map(|one| format!("{};", units(one).trim())).collect();
                out.entry(id).or_default().own += &own;
            }
            let kind = look(id, "container-type");
            let (across, down) = (kind.contains("size"), kind.split(' ').any(|k| k == "size"));
            let up = node.parent.and_then(|up| told.get(&up)).unwrap_or(&none).clone();
            let mut own = up.clone();
            let l = node.unrounded_layout();
            let wide = (l.size.width - l.padding.left - l.padding.right - l.border.left - l.border.right).max(0.0) as f64;
            let tall = (l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom).max(0.0) as f64;
            let names = look(id, "container-name");
            let size = |name: &str, from: NodeId| look(from, name).trim_end_matches("px").parse::<f64>().unwrap_or(16.0);
            let ems = (size("font-size", id), doc.try_root_element().map_or(16.0, |root| size("font-size", root.id)));
            for (at, ask) in self.asks.iter().enumerate() {
                if (ask.wide && !across) || (ask.tall && !down) || !ask.name.split(' ').filter(|n| !n.is_empty()).all(|own| names.split(' ').any(|n| n == own)) { continue }
                own[at] = Some(ask.query.is_empty() || whether(&ask.query, wide, tall, ems, &|name| look(id, name)));
            }
            let marks: Vec<String> = [('q', &up), ('p', &own)].into_iter().flat_map(|(way, all)| all.iter().enumerate().filter(|(_, own)| **own == Some(true)).map(move |(at, _)| format!("{way}{at}"))).collect();
            told.insert(id, own);
            let fix = out.entry(id).or_default();
            fix.marks = Some(marks.join(" "));
            if !across { continue }
            // What is in a container is laid out by itself, and has no say in how wide it is.
            if look(id, "display") == "block" { fix.own += "display:flow-root;"; fix.said.insert("display".into(), "block".into()); }
            if look(id, "min-width") == "auto" { fix.own += "min-width:0px;"; fix.said.insert("min-width".into(), "auto".into()); }
            if !self.units { continue }
            for child in node.children.iter().filter(|c| doc.get_node(**c).is_some_and(|n| n.is_element())) {
                let own = &mut out.entry(*child).or_default().own;
                *own += &format!("--da-cqw:{}px;", wide / 100.0);
                if down { *own += &format!("--da-cqh:{}px;", tall / 100.0); }
            }
        }
        out.retain(|id, fix| match held.get(id) { Some(h) => !h.own.ends_with(&fix.own) || h.marks != fix.marks, None => !fix.own.is_empty() || fix.marks.as_ref().is_some_and(|m| !m.is_empty()) });
        out
    }
}

/// Whether a box this big is what a query asks for.
fn whether(query: &str, wide: f64, tall: f64, ems: (f64, f64), say: &dyn Fn(&str) -> String) -> bool {
    let query = query.trim();
    let own = |part: &str| whether(part, wide, tall, ems, say);
    for (word, all) in [("or", false), ("and", true)] {
        // Between brackets, a word on its own.
        let (mut deep, mut from, mut parts) = (0, 0, vec![]);
        for (at, c) in query.char_indices() {
            match c { '(' => deep += 1, ')' => deep -= 1, _ => {} }
            if deep == 0 && at >= from && query[at..].starts_with(word) && query[..at].ends_with([' ', ')']) && query[at + word.len()..].starts_with([' ', '(']) { parts.push(&query[from..at]); from = at + word.len(); }
        }
        if !parts.is_empty() { parts.push(&query[from..]); return if all { parts.into_iter().all(own) } else { parts.into_iter().any(own) }; }
    }
    if let Some(rest) = query.strip_prefix("not") { return !own(rest); }
    if let Some(inside) = query.strip_prefix("style(").and_then(|q| q.strip_suffix(')')) {
        let (name, said) = inside.split_once(':').map_or((inside, None), |(n, v)| (n, Some(v.trim())));
        let own = say(name.trim());
        return said.map_or(!own.trim().is_empty(), |said| own.trim() == said);
    }
    let Some(inside) = query.strip_prefix('(').and_then(|q| q.strip_suffix(')')) else { return false };
    if inside.trim_start().starts_with(['(']) || inside.trim_start().starts_with("not") { return own(inside); }
    let value = |said: &str| -> Option<f64> {
        let said = said.trim();
        match said { "width" | "inline-size" => return Some(wide), "height" | "block-size" => return Some(tall), "aspect-ratio" => return Some(wide / tall), _ => {} }
        if let Some((a, b)) = said.split_once('/') { return Some(a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?); }
        for (unit, by) in [("rem", ems.1), ("em", ems.0), ("px", 1.0), ("ch", ems.0 / 2.0), ("pt", 4.0 / 3.0), ("cm", 96.0 / 2.54), ("mm", 9.6 / 2.54), ("in", 96.0)] {
            if let Some(own) = said.strip_suffix(unit) { return own.trim().parse::<f64>().ok().map(|v| v * by); }
        }
        said.parse().ok()
    };
    if let Some((name, said)) = inside.split_once(':') {
        let (name, said) = (name.trim(), said.trim());
        if name == "orientation" { return (said == "portrait") == (tall >= wide); }
        let (side, name) = name.strip_prefix("min-").map(|n| (1, n)).or(name.strip_prefix("max-").map(|n| (-1, n))).unwrap_or((0, name));
        let (Some(own), Some(said)) = (value(name), value(said)) else { return false };
        return match side { 1 => own >= said - 0.001, -1 => own <= said + 0.001, _ => (own - said).abs() < 0.01 };
    }
    // As a sum: a < b, or a < b < c.
    let (mut parts, mut signs, mut from) = (vec![], vec![], 0);
    let bytes = inside.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if matches!(bytes[at], b'<' | b'>' | b'=') {
            let long = 1 + (bytes.get(at + 1) == Some(&b'=')) as usize;
            parts.push(&inside[from..at]); signs.push(&inside[at..at + long]);
            at += long; from = at;
        } else { at += 1; }
    }
    parts.push(&inside[from..]);
    if signs.is_empty() { return value(inside).is_some_and(|v| v > 0.0); }
    signs.iter().enumerate().all(|(at, sign)| match (value(parts[at]), value(parts[at + 1])) {
        (Some(a), Some(b)) => match *sign { "<" => a < b, "<=" => a <= b + 0.001, ">" => a > b, ">=" => a >= b - 0.001, _ => (a - b).abs() < 0.01 },
        _ => false,
    })
}
