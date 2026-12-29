//! The numbers and quotation marks that a style sheet writes before and after things: `counter()`, `counters()` and
//! `open-quote`. The engine draws only plain text there, so what these come to is worked out here and given to it.

use std::collections::HashMap;

use blitz_dom::{BaseDocument, NodeId};
use style::counter_style::CounterStyle;
use style::values::computed::{Content, ContentItem};

use crate::fit::Fix;

/// A counter while the page is gone through: its value, and the element it lasts for.
type Counters = HashMap<String, Vec<(NodeId, i32)>>;

struct Count<'a> { doc: &'a BaseDocument, all: Counters, quotes: usize, out: HashMap<NodeId, Fix> }

/// What each `::before` and `::after` with a number or a quotation mark in it says.
pub fn count(doc: &BaseDocument, out: &mut HashMap<NodeId, Fix>) {
    let Some(root) = doc.try_root_element().map(|n| n.id) else { return };
    let mut own = Count { doc, all: HashMap::new(), quotes: 0, out: HashMap::new() };
    own.walk(root, root);
    for (id, fix) in own.out {
        let held = out.entry(id).or_default();
        held.before.push_str(&fix.before);
        held.after.push_str(&fix.after);
        held.said.extend(fix.said);
    }
}

impl Count<'_> {
    fn walk(&mut self, id: NodeId, up: NodeId) {
        let Some(node) = self.doc.get_node(id).filter(|n| n.is_element() && !crate::dom::is_svg(n) && n.primary_styles().is_some()) else { return };
        self.turn(id, up);
        if let Some(made) = node.before() { self.turn(made, id); self.write(id, made, true); }
        for child in node.children.iter().copied() { self.walk(child, id); }
        if let Some(made) = node.after() { self.turn(made, id); self.write(id, made, false); }
        // What was started in here ends here.
        self.all.retain(|_, held| { held.retain(|(of, _)| *of != id); !held.is_empty() });
    }

    /// Starts, moves on and sets the counters that a style names.
    fn turn(&mut self, id: NodeId, up: NodeId) {
        let Some(style) = self.doc.get_node(id).and_then(|n| n.primary_styles()) else { return };
        let own = style.get_counters();
        for one in own.counter_reset.iter() {
            let held = self.all.entry(one.name.0.to_string()).or_default();
            held.retain(|(of, _)| *of != up);
            held.push((up, one.value));
        }
        for (all, adds) in [(own.counter_increment.iter(), true), (own.counter_set.iter(), false)] {
            for one in all {
                let held = self.all.entry(one.name.0.to_string()).or_default();
                if held.is_empty() { held.push((up, 0)); }
                let last = held.last_mut().unwrap();
                last.1 = if adds { last.1.saturating_add(one.value) } else { one.value };
            }
        }
    }

    fn write(&mut self, id: NodeId, made: NodeId, before: bool) {
        let Some(style) = self.doc.get_node(made).and_then(|n| n.primary_styles()) else { return };
        let Content::Items(all) = &style.get_counters().content else { return };
        let items = &all.items[..all.alt_start];
        if items.iter().all(|i| matches!(i, ContentItem::String(_) | ContentItem::Image(_))) { return }
        let of = |name: &str| self.all.get(name).map(|held| held.iter().map(|(_, v)| *v).collect::<Vec<_>>()).unwrap_or(vec![0]);
        let marks = marks(&crate::dom::value_of(self.doc, made, "quotes"));
        let mut text = String::new();
        for item in items {
            match item {
                ContentItem::String(own) => text.push_str(own),
                ContentItem::Counter(name, how) => text += &number(*of(&name.0).last().unwrap(), how),
                ContentItem::Counters(name, between, how) => text += &of(&name.0).iter().map(|v| number(*v, how)).collect::<Vec<_>>().join(between),
                ContentItem::OpenQuote => { text += &marks.get(self.quotes.min(marks.len().saturating_sub(1))).map(|m| m.0.clone()).unwrap_or_default(); self.quotes += 1; }
                ContentItem::CloseQuote => { self.quotes = self.quotes.saturating_sub(1); text += &marks.get(self.quotes.min(marks.len().saturating_sub(1))).map(|m| m.1.clone()).unwrap_or_default(); }
                ContentItem::NoOpenQuote => self.quotes += 1,
                ContentItem::NoCloseQuote => self.quotes = self.quotes.saturating_sub(1),
                _ => {}
            }
        }
        let css = format!("content:\"{}\";", text.chars().map(|c| if c.is_alphanumeric() { c.to_string() } else { format!("\\{:x} ", c as u32) }).collect::<String>());
        let fix = self.out.entry(id).or_default();
        let (part, name) = if before { (&mut fix.before, "::before") } else { (&mut fix.after, "::after") };
        *part = css;
        fix.said.insert(name.into(), crate::dom::value_of(self.doc, made, "content"));
    }
}

/// Pairs of quotation marks, the outermost first.
fn marks(said: &str) -> Vec<(String, String)> {
    let all: Vec<String> = said.split('"').skip(1).step_by(2).map(String::from).collect();
    if said == "none" { return vec![] }
    if all.len() < 2 { return vec![("“".into(), "”".into()), ("‘".into(), "’".into())] }
    all.chunks_exact(2).map(|p| (p[0].clone(), p[1].clone())).collect()
}

fn number(value: i32, how: &CounterStyle) -> String {
    let CounterStyle::Name(name) = how else { return value.to_string() };
    let letters = |first: char, many: i32| {
        let (mut left, mut out) = (value, vec![]);
        while left > 0 { left -= 1; out.push(char::from_u32(first as u32 + (left % many) as u32).unwrap_or(first)); left /= many; }
        out.iter().rev().collect::<String>()
    };
    let roman = || {
        let mut left = value;
        [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")].iter().fold(String::new(), |mut out, (worth, sign)| { while left >= *worth { left -= worth; out += sign; } out })
    };
    match &*name.0 {
        "none" => String::new(),
        "disc" => "•".into(), "circle" => "◦".into(), "square" => "▪".into(),
        "decimal-leading-zero" => if value < 0 { format!("-{:02}", -(value as i64)) } else { format!("{value:02}") },
        "lower-alpha" | "lower-latin" if value > 0 => letters('a', 26),
        "upper-alpha" | "upper-latin" if value > 0 => letters('A', 26),
        "lower-roman" if (1..4000).contains(&value) => roman(),
        "upper-roman" if (1..4000).contains(&value) => roman().to_uppercase(),
        _ => value.to_string(),
    }
}
