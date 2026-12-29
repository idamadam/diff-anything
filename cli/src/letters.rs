//! `::first-letter`: the big letter that a text starts with. The engine reads the rule and does nothing with it. Here the
//! letter is put before the text by itself, dressed as the page says, and a sign that takes no room holds its place in the
//! text. Whoever reads the text is given what it said.

use crate::fit::Fix;
use blitz_dom::{BaseDocument, NodeId, node::NodeData};
use std::cell::RefCell;
use std::collections::HashMap;

/// Takes up no room, and as much of the text as a letter does.
const HOLD: char = '\u{ad}';

/// A letter that was taken out: the element it stands before, what the text said and says now, and which part of it that is.
struct Taken { of: NodeId, said: String, now: String, from: usize, to: usize }

thread_local! { static TAKEN: RefCell<HashMap<(usize, NodeId), Taken>> = RefCell::new(HashMap::new()); }

/// The words of a text as the page has them.
pub fn said(doc: &BaseDocument, id: NodeId, now: &str) -> String {
    if !now.contains(HOLD) { return now.into() }
    TAKEN.with_borrow(|all| all.get(&(doc.id(), id)).filter(|t| t.now == now).map(|t| t.said.clone())).unwrap_or_else(|| now.into())
}

/// Which element the letter of a text stands before, which part of the text it is, and how much longer the text is
/// for the sign in its place. All in bytes.
pub fn of(doc: &BaseDocument, id: NodeId) -> Option<(NodeId, usize, usize, isize)> {
    TAKEN.with_borrow(|all| all.get(&(doc.id(), id)).map(|t| (t.of, t.from, t.to, t.now.len() as isize - t.said.len() as isize)))
}

pub fn any(doc: &BaseDocument) -> bool { TAKEN.with_borrow(|all| all.keys().any(|(page, _)| *page == doc.id())) }

/// Puts every letter back.
pub fn back(doc: &mut BaseDocument) -> bool {
    let page = doc.id();
    let all: Vec<_> = TAKEN.with_borrow_mut(|all| all.extract_if(|(own, _), _| *own == page).collect());
    for ((_, id), taken) in &all {
        if doc.get_node(*id).is_some_and(|n| matches!(&n.data, NodeData::Text(t) if t.content == taken.now)) { doc.mutate().set_node_text(*id, &taken.said); }
    }
    !all.is_empty()
}

/// The first words in an element that flow.
fn first(doc: &BaseDocument, id: NodeId) -> Option<NodeId> {
    for child in doc.get_node(id)?.children.iter().copied() {
        let node = doc.get_node(child)?;
        match &node.data {
            NodeData::Text(text) if text.content.trim().is_empty() => continue,
            NodeData::Text(_) => return Some(child),
            _ if !node.is_element() => continue,
            _ if crate::dom::value_of(doc, child, "display") == "none" || matches!(crate::dom::value_of(doc, child, "position").as_str(), "absolute" | "fixed") || crate::dom::value_of(doc, child, "float") != "none" => continue,
            _ if crate::dom::value_of(doc, child, "display").starts_with("inline-") || crate::dom::is_svg(node) => return None,
            _ => return first(doc, child),
        }
    }
    None
}

/// Takes out the first letter wherever the page has something to say about it.
pub fn take(doc: &mut BaseDocument, names: &[String]) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    if !names.iter().any(|n| n.starts_with("letter-")) { return out }
    for id in crate::fit::elements(doc, &None) {
        if !matches!(crate::dom::value_of(doc, id, "display").as_str(), "block" | "flow-root" | "list-item" | "inline-block" | "table-cell") { continue }
        let css = crate::controls::part(doc, id, "letter", names);
        let up = doc.get_node(id).and_then(|n| n.parent);
        // Only from what it is in.
        if css.is_empty() || up.is_some_and(|up| crate::controls::part(doc, up, "letter", names) == css) { continue }
        let Some(text) = first(doc, id).filter(|_| doc.get_node(id).is_some_and(|n| n.before().is_none())) else { continue };
        let Some(NodeData::Text(own)) = doc.get_node(text).map(|n| &n.data) else { continue };
        let said = own.content.to_string();
        // With the quotation marks and such round it.
        let all: Vec<char> = said.chars().collect();
        let sign = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
        let from = all.iter().take_while(|c| c.is_whitespace()).count();
        let mut to = from + all[from..].iter().take_while(|c| sign(**c)).count();
        if to >= all.len() || all[to].is_whitespace() { continue }
        to += 1;
        while to < all.len() && sign(all[to]) && !matches!(all[to], '-' | '–' | '—' | '(' | '[' | '{' | '“' | '‘') { to += 1; }
        let letter: String = all[from..to].iter().collect();
        let (first, last) = (all[..from].iter().map(|c| c.len_utf8()).sum(), all[..to].iter().map(|c| c.len_utf8()).sum());
        let now: String = all.iter().enumerate().map(|(at, c)| if (from..to).contains(&at) { HOLD } else { *c }).collect();
        out.insert(id, Fix { before: format!("content:\"{}\";{css}", letter.replace('\\', "\\\\").replace('"', "\\\"")), ..Default::default() });
        doc.mutate().set_node_text(text, &now);
        TAKEN.with_borrow_mut(|held| held.insert((doc.id(), text), Taken { of: id, said, now, from: first, to: last }));
    }
    out
}
