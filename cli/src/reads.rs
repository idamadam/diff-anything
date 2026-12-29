//! An element's words as they are read (`innerText`): what is not shown is left out, and what starts on a line of its own
//! does. Script asks this of every element there is, so of a long page everything is read many times over.
use std::collections::HashMap;

use blitz_dom::NodeId;

use crate::dom::Pages;

#[derive(Clone, Copy, PartialEq)]
enum Turn { None, Up, Down }

/// How an element shows what is in it.
#[derive(Clone, Copy)]
struct Look { none: bool, block: bool, cell: bool, seen: bool, keeps: bool, turn: Option<Turn> }

#[derive(Default)]
pub struct Known(HashMap<usize, HashMap<NodeId, Look>>);
impl Known {
    pub fn forget(&mut self, page: usize) { self.0.remove(&page); }
    pub fn clear(&mut self) { self.0.clear(); }
}

/// What JavaScript takes for a space.
fn space(c: char) -> bool { (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}' }

enum Kind { Words(String), Element(String), Other }

impl Pages {
    fn look(&mut self, page: usize, id: NodeId) -> Look {
        if let Some(own) = self.read.0.get(&page).and_then(|all| all.get(&id)) { return *own; }
        let shown = self.style(page, id, "display", "");
        let mut space = self.style(page, id, "white-space-collapse", "");
        if space.is_empty() { space = self.style(page, id, "white-space", ""); }
        let own = Look {
            none: shown == "none",
            block: !["inline", "contents", "ruby", "table-cell", "table-column"].iter().any(|own| shown.starts_with(own)),
            cell: shown == "table-cell",
            seen: self.style(page, id, "visibility", "") == "visible",
            keeps: space.contains("pre") || space.contains("break-spaces"),
            turn: match self.style(page, id, "text-transform", "").as_str() { "uppercase" => Some(Turn::Up), "lowercase" => Some(Turn::Down), "capitalize" => None, _ => Some(Turn::None) },
        };
        self.read.0.entry(page).or_default().insert(id, own);
        own
    }

    /// The words, or nothing where dom.js has to work them out: capitals for first letters, and what can be folded away.
    pub fn reads(&mut self, page: usize, id: NodeId) -> Option<String> {
        self.settle();
        let mut out = String::new();
        self.read_in(page, id, &mut out).then(|| out.trim_start_matches('\n').trim_end_matches([' ', '\n']).to_string())
    }

    fn read_in(&mut self, page: usize, id: NodeId, out: &mut String) -> bool {
        let folds = self.folds.remove(&page);
        let none = Default::default();
        let kids = self.with(page, |doc| {
            let own = folds.as_ref().unwrap_or(&none);
            own.children(doc, id).into_iter().filter_map(|id| {
                let node = doc.get_node(id)?;
                Some((id, if node.is_text_node() { Kind::Words(own.text(doc, id)) }
                    else if let Some(e) = node.element_data() { Kind::Element(e.name.local.to_ascii_lowercase().to_string()) }
                    else { Kind::Other }))
            }).collect::<Vec<_>>()
        }).unwrap_or_default();
        let folded = self.with(page, |doc| doc.get_node(id).and_then(|n| n.element_data()).is_some_and(|e| &*e.name.local == "details")).unwrap_or(false);
        if let Some(own) = folds { self.folds.insert(page, own); }
        if folded { return false; }
        fn line(out: &mut String) {
            out.truncate(out.trim_end_matches(' ').len());
            if !out.is_empty() && !out.ends_with('\n') { out.push('\n'); }
        }
        let mut first = true;
        for (id_in, kind) in kids {
            match kind {
                Kind::Other => {}
                Kind::Words(words) => {
                    let own = self.look(page, id);
                    if !own.seen { continue; }
                    let Some(turn) = own.turn else { return false };
                    let mut words = words;
                    if !own.keeps {
                        let mut flat = String::with_capacity(words.len());
                        let mut gap = out.is_empty() || out.ends_with(space);
                        let mut run = false;
                        for c in words.chars() {
                            if matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                                if !run && !gap { flat.push(' '); }
                                run = true;
                            } else { flat.push(c); run = false; }
                            gap = false;
                        }
                        words = flat;
                    }
                    match turn { Turn::None => out.push_str(&words), Turn::Up => out.push_str(&words.to_uppercase()), Turn::Down => out.push_str(&words.to_lowercase()) }
                }
                Kind::Element(tag) => {
                    let before = !std::mem::take(&mut first);
                    if matches!(tag.as_str(), "script" | "style" | "noscript" | "template" | "textarea" | "input" | "title") { continue; }
                    if tag == "br" { out.push('\n'); continue; }
                    let own = if matches!(tag.as_str(), "option" | "optgroup") { Look { none: false, block: true, cell: false, ..self.look(page, id_in) } } else { self.look(page, id_in) };
                    if own.none { continue; }
                    if own.block { line(out); }
                    if own.cell && before { out.push('\t'); }
                    if !self.read_in(page, id_in, out) { return false; }
                    if own.block { line(out); }
                }
            }
        }
        true
    }
}
