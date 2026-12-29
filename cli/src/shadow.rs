//! Shadow roots: a small page of its own inside an element, with style sheets that hold for nothing else, and slots in
//! which the element's own children are shown. The engine knows none of it. So for the layout, and only for as long as
//! nothing changes, a copy of what is in the root is put in the element and its children in the slots of that copy. How the
//! copy looks is worked out in a page by itself and written on it, so that the page's own rules don't reach it. Who asks
//! about the page is told of none of this: see `Folds`.

use crate::dom::{DENSITY, html_name, text_of, value_of};
use blitz_dom::{Attribute, BaseDocument, DocumentConfig, NodeId, UserAgentStylesheet};
use blitz_traits::shell::{ColorScheme, Viewport};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use style::properties::{LonghandId, NonCustomPropertyId, PropertyDeclarationId};

thread_local! {
    /// What is in each shadow root, by its document and the element it is on.
    static ROOTS: RefCell<HashMap<(usize, NodeId), NodeId>> = RefCell::default();
}

/// What was put where, so that it can be taken back and nobody sees it.
#[derive(Default)]
pub struct Folds {
    /// The parts of the copies.
    made: HashSet<NodeId>,
    /// An element's own children, in order, and for each the element it belongs to.
    light: HashMap<NodeId, Vec<NodeId>>,
    home: HashMap<NodeId, NodeId>,
    /// The copy of each node that a script knows.
    copy: HashMap<NodeId, NodeId>,
    sheets: Vec<UserAgentStylesheet>,
    /// How the element's own children looked where the page has them, and what the root says about them.
    were: HashMap<NodeId, (Option<NodeId>, Vec<(LonghandId, String)>)>,
    slotted: String,
}

const MARK: &str = "da-in";

fn tag(doc: &BaseDocument, id: NodeId) -> String { doc.get_node(id).and_then(|n| n.element_data()).map(|e| e.name.local.to_string()).unwrap_or_default() }
fn attr(doc: &BaseDocument, id: NodeId, name: &str) -> Option<String> { doc.get_node(id)?.attrs()?.iter().find(|a| &*a.name.local == name).map(|a| a.value.to_string()) }
fn kids(doc: &BaseDocument, id: NodeId) -> Vec<NodeId> { doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default() }
fn under(doc: &BaseDocument, id: NodeId) -> Vec<NodeId> { let (mut out, mut stack) = (vec![], vec![id]); while let Some(at) = stack.pop() { out.push(at); stack.extend(kids(doc, at).into_iter().rev()); } out }

/// Says that an element has a shadow root, and what is in it.
pub fn attach(doc: &BaseDocument, host: NodeId, root: NodeId) { ROOTS.with_borrow_mut(|all| all.insert((doc.id(), host), root)); }
fn root_of(doc: &BaseDocument, host: NodeId) -> Option<NodeId> { ROOTS.with_borrow(|all| all.get(&(doc.id(), host)).copied()) }

/// Takes the shadow roots that are written in a page out of it, as a browser does while it reads one.
pub fn adopt(doc: &mut BaseDocument) {
    let mut stack = vec![doc.root_node().id];
    while let Some(id) = stack.pop() {
        stack.extend(kids(doc, id));
        if tag(doc, id) != "template" { continue }
        let root = doc.mutate().template_contents(id);
        stack.push(root);
        if attr(doc, id, "shadowrootmode").is_none_or(|m| !matches!(m.to_ascii_lowercase().as_str(), "open" | "closed")) { continue }
        let Some(host) = doc.get_node(id).and_then(|n| n.parent).filter(|up| doc.get_node(*up).is_some_and(|n| n.is_element())) else { continue };
        if root_of(doc, host).is_none() { attach(doc, host, root); doc.mutate().remove_node(id); }
    }
}

/// Keeps their style sheets off the page. The engine takes each for the page's as soon as it is read, and lets go of it when
/// what it is in is taken out.
pub fn quiet(doc: &mut BaseDocument) {
    for root in ROOTS.with_borrow(|all| all.iter().filter(|((own, _), _)| *own == doc.id()).map(|(_, root)| *root).collect::<Vec<_>>()) { if doc.get_node(root).is_some() { doc.mutate().remove_node(root); } }
}

/// Those that have one and are on the page.
fn hosts(doc: &BaseDocument) -> Vec<NodeId> {
    let mut all: Vec<NodeId> = ROOTS.with_borrow(|all| all.keys().filter(|(own, _)| *own == doc.id()).map(|(_, host)| *host).collect());
    all.retain(|host| doc.get_node(*host).is_some_and(|n| n.flags.is_in_document()));
    all.sort_by_key(|id| id.as_u64());
    all
}

/// What a property comes to, in the words that hand it on to what is inside.
fn said(doc: &BaseDocument, id: NodeId, style: &style::properties::ComputedValues, own: LonghandId) -> String {
    use style::values::computed::font::LineHeight;
    let (name, value) = (own.name(), style.computed_value_to_string(PropertyDeclarationId::Longhand(own)));
    // So many times the letters' size, and not a length.
    if name == "line-height" { return match style.get_font().line_height { LineHeight::Number(n) => n.0.to_string(), LineHeight::Normal => "normal".into(), _ => value }; }
    // The colour of the words themselves goes along with them.
    if name.ends_with("-color") && value == value_of(doc, id, "color") { return "currentcolor".into(); }
    value
}

/// Everything a style comes to, as rules that nothing in the page can undo.
fn frozen(doc: &BaseDocument, id: NodeId, skip: &[&str]) -> String {
    // What goes by the way the words run is said by its side as well.
    looks(doc, id).into_iter().filter(|(own, value)| !skip.contains(&own.name()) && !value.is_empty()).map(|(own, value)| format!("{}:{value}!important;", own.name())).collect()
}

/// What each property of a node comes to.
fn looks(doc: &BaseDocument, id: NodeId) -> Vec<(LonghandId, String)> {
    let Some(style) = doc.get_node(id).and_then(|n| n.primary_styles()) else { return vec![] };
    NonCustomPropertyId::iter().filter_map(|one| one.as_longhand()).filter(|own| !own.is_logical() && !["-servo", "-moz", "-x-"].iter().any(|p| own.name().starts_with(p))).map(|own| (own, said(doc, id, &style, own))).collect()
}

/// What `:host(...)` or `::slotted(...)` is about, and what comes after it.
fn inside<'a>(rule: &'a str, name: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let at = rule.find(name)?;
    let (mut deep, from) = (0, at + name.len());
    for (n, c) in rule[from..].char_indices() { match c { '(' => deep += 1, ')' => { deep -= 1; if deep == 0 { return Some((&rule[..at], &rule[from + 1..from + n], &rule[from + n + 1..])) } } _ => {} } }
    None
}

/// The rules of a shadow root's style sheet about what is outside of it: `out` for the element itself and for what is in
/// its slots. In what is left, `:host` is the element round the copy.
fn outward(css: &str, key: usize, out: &mut String) {
    let mut at = 0;
    while let Some(end) = crate::controls::until(css, at, &['{', ';']) {
        let head = css[at..end].trim();
        if css[end..].starts_with(';') { at = end + 1; continue }
        let close = crate::controls::until(css, end + 1, &['}']).unwrap_or(css.len());
        let body = &css[end + 1..close];
        at = (close + 1).min(css.len());
        if head.starts_with('@') {
            if ["@media", "@supports", "@layer"].iter().any(|own| head.starts_with(own)) { let mut more = String::new(); outward(body, key, &mut more); if !more.is_empty() { out.push_str(&format!("{head}{{{more}}}")); } }
            continue;
        }
        for one in crate::controls::split(head, ',') {
            let one = one.trim();
            if let Some((before, own, after)) = inside(one, "::slotted") {
                let slot = before.trim().rsplit([' ', '>']).next().unwrap_or("").to_string();
                let slot = if slot.starts_with("slot") || slot.is_empty() { slot } else { format!("slot{slot}") };
                out.push_str(&format!("{}[{MARK}~=\"s{key}\"]>:is({own}){after}{{{body}}}", if slot.is_empty() { "slot" } else { &slot }));
            } else if let Some(rest) = one.strip_prefix(":host") {
                let (own, after) = match rest.strip_prefix('(').and_then(|_| inside(one, ":host")) { Some((_, own, after)) => (format!(":is({own})"), after), None => (String::new(), rest) };
                if after.trim().is_empty() || after.starts_with(':') { out.push_str(&format!("[{MARK}-host=\"{key}\"]{own}{after}{{{body}}}")); }
            }
        }
    }
}

/// The same style sheet for the page that the copy is worked out in.
fn inward(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(at) = rest.find(":host") {
        out.push_str(&rest[..at]);
        rest = &rest[at + 5..];
        if rest.starts_with('(') && let Some((_, own, _)) = inside(rest, "") { out.push_str(&format!("da-host:is({own})")); rest = &rest[own.len() + 2..]; } else { out.push_str("da-host"); }
    }
    out + rest
}

impl Folds {
    pub fn any(&self) -> bool { !self.light.is_empty() }
    pub fn hides(&self, id: NodeId) -> bool { self.made.contains(&id) }
    /// What stands for a node in the layout.
    pub fn stand(&self, id: NodeId) -> NodeId { self.copy.get(&id).copied().unwrap_or(id) }

    /// The engine keeps what a button says in an `<input>` as words in it, where a page finds nothing.
    pub fn children(&self, doc: &BaseDocument, id: NodeId) -> Vec<NodeId> { if doc.get_node(id).is_some_and(|n| crate::controls::tag(n) == "input") { return vec![] } self.light.get(&id).cloned().unwrap_or_else(|| kids(doc, id)) }
    pub fn parent(&self, doc: &BaseDocument, id: NodeId) -> Option<NodeId> { self.home.get(&id).copied().or_else(|| doc.get_node(id)?.parent) }
    pub fn text(&self, doc: &BaseDocument, id: NodeId) -> String {
        if !doc.get_node(id).is_some_and(|n| n.is_element()) { return text_of(doc, id); }
        self.children(doc, id).into_iter().filter(|c| doc.get_node(*c).is_some_and(|n| n.is_element() || n.is_text_node())).map(|c| self.text(doc, c)).collect()
    }

    /// Puts every shadow root in its place. The page has its styles by now, but for these.
    pub fn fold(&mut self, doc: &mut BaseDocument, first: bool) -> bool {
        if !first { return self.dress(doc); }
        let mut left = hosts(doc);
        if left.is_empty() { return false; }
        self.look(doc, &left);
        let mut key = 0;
        let mut sheet = format!("[{MARK}-off]{{display:none!important}}");
        while let Some(host) = left.pop() {
            let Some(root) = root_of(doc, host).or_else(|| self.copy.iter().find(|(_, c)| **c == host).and_then(|(own, _)| root_of(doc, *own))) else { continue };
            if self.light.contains_key(&host) { continue }
            key += 1;
            let own = kids(doc, host);
            let holder = crate::dom::copy(doc, root);
            for (a, b) in under(doc, root).into_iter().zip(under(doc, holder)) { self.copy.insert(a, b); }
            // The style sheets in it would hold for all of the page.
            for id in under(doc, holder) { if matches!(tag(doc, id).as_str(), "style" | "link") { let css = text_of(doc, id); outward(&crate::controls::without_comments(&css), key, &mut sheet); doc.mutate().remove_node(id); } }
            let parts = under(doc, holder);
            for id in &parts[1..] { self.made.insert(*id); if doc.get_node(*id).is_some_and(|n| n.is_element()) { doc.mutate().set_attribute(*id, html_name(MARK), &format!("s{key} n{}", id.as_u64())); } }
            let off = doc.mutate().create_element(html_name("da-off"), vec![Attribute { name: html_name(&format!("{MARK}-off")), value: String::new() }]);
            self.made.insert(off);
            doc.mutate().set_attribute(host, html_name(&format!("{MARK}-host")), &key.to_string());
            for id in &own { doc.mutate().remove_node(*id); self.home.insert(*id, host); }
            let into = kids(doc, holder);
            doc.mutate().append_children(host, &into);
            doc.mutate().append_children(host, &[off]);
            let slots: Vec<NodeId> = parts[1..].iter().copied().filter(|id| tag(doc, *id) == "slot").collect();
            for id in &own {
                let name = attr(doc, *id, "slot").unwrap_or_default();
                let to = slots.iter().copied().find(|s| attr(doc, *s, "name").unwrap_or_default() == name).unwrap_or(off);
                // The first to come takes the place of what the slot says by itself.
                if to != off { for old in kids(doc, to) { if self.made.contains(&old) { doc.mutate().remove_node(old); } } }
                doc.mutate().append_children(to, &[*id]);
            }
            self.light.insert(host, own);
            // One in the copy may have a root as well.
            for (a, b) in self.copy.iter() { if root_of(doc, *a).is_some() && doc.get_node(*b).is_some_and(|n| n.flags.is_in_document()) && !self.light.contains_key(b) { left.push(*b); } }
        }
        self.slotted = sheet.split("]>:is(").skip(1).filter_map(|r| r.split_once('{')?.1.split_once('}')).map(|(own, _)| format!("{own};")).collect();
        self.wear(doc, &sheet)
    }

    fn wear(&mut self, doc: &mut BaseDocument, sheet: &str) -> bool {
        let own = UserAgentStylesheet::parse(sheet);
        doc.add_user_agent_stylesheet(own.clone());
        self.sheets.push(own);
        true
    }

    /// Notes how the children look while they are still where the page's rules look for them, as in `my-card > p`.
    fn look(&mut self, doc: &mut BaseDocument, hosts: &[NodeId]) {
        let mut sheet = String::new();
        for (n, host) in hosts.iter().enumerate() {
            let Some(root) = root_of(doc, *host) else { continue };
            for id in under(doc, root) { if tag(doc, id) == "style" { outward(&crate::controls::without_comments(&text_of(doc, id)), n + 1, &mut sheet); } }
            doc.mutate().set_attribute(*host, html_name(&format!("{MARK}-host")), &(n + 1).to_string());
        }
        let own = UserAgentStylesheet::parse(&sheet);
        doc.add_user_agent_stylesheet(own.clone());
        doc.resolve_at_frame_time();
        for host in hosts { for id in under(doc, *host) { if doc.get_node(id).is_some_and(|n| n.is_element()) { let up = doc.get_node(id).and_then(|n| n.parent); self.were.insert(id, (up, looks(doc, id))); } } }
        doc.remove_user_agent_stylesheet(&own);
    }

    /// What the children lost by being moved into a slot is given back.
    fn restore(&mut self, doc: &mut BaseDocument) -> bool {
        let were = std::mem::take(&mut self.were);
        let px = |v: &str| v.trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
        let find = |all: &[(LonghandId, String)], name: &str| all.iter().find(|(own, _)| own.name() == name).map(|(_, v)| v.clone()).unwrap_or_default();
        let mut sheet = String::new();
        let mut marked = vec![];
        for (id, (up, old)) in &were {
            // An element with a root is itself where it was, unless it is in the slot of another.
            let Some((_, over)) = up.and_then(|up| were.get(&up)) else { continue };
            let now = looks(doc, *id);
            let round = doc.get_node(*id).and_then(|n| n.parent).map(|up| value_of(doc, up, "font-size")).unwrap_or_default();
            let (then, size) = (px(&find(old, "font-size")), px(&find(&now, "font-size")));
            let grown = (then / px(&find(over, "font-size")).max(0.01) - size / px(&round).max(0.01)).abs() > 0.01;
            let mut css = String::new();
            for ((own, was), (_, is)) in old.iter().zip(&now) {
                let name = own.name();
                if was == is || was.is_empty() || self.slotted.contains(name.split('-').next().unwrap_or(name)) { continue }
                let set = if name == "font-size" { grown } else if own.inherited() { *was != find(over, name) }
                    // A length may go by the size of the letters, which is another one here.
                    else { grown || (then - size).abs() < 0.01 || !was.contains("px") || was == "0px" };
                if set { css.push_str(&format!("{name}:{was}!important;")); }
            }
            if !css.is_empty() { sheet.push_str(&format!("[{MARK}-own=\"{0}\"]{{{css}}}", id.as_u64())); marked.push(*id); }
        }
        if marked.is_empty() { return false }
        for id in marked { doc.mutate().set_attribute(id, html_name(&format!("{MARK}-own")), &id.as_u64().to_string()); }
        self.wear(doc, &sheet)
    }

    /// Works out how each copy looks, from the outermost in, as one in another goes by what that one looks like.
    fn dress(&mut self, doc: &mut BaseDocument) -> bool {
        let deep = |doc: &BaseDocument, id: NodeId| { let (mut n, mut at) = (0, Some(id)); while let Some(up) = at { n += 1; at = doc.get_node(up).and_then(|n| n.parent); } n };
        let mut all: Vec<(usize, NodeId)> = self.light.keys().map(|id| (deep(doc, *id), *id)).filter(|(_, id)| !attr(doc, *id, MARK).is_some_and(|v| v.contains("done")) && attr(doc, *id, &format!("{MARK}-done")).is_none()).collect();
        all.sort_by_key(|(n, id)| (*n, id.as_u64()));
        let Some((least, _)) = all.first().copied() else { return self.restore(doc) };
        let mut sheet = String::new();
        for (_, host) in all.into_iter().filter(|(n, _)| *n == least) {
            doc.mutate().set_attribute(host, html_name(&format!("{MARK}-done")), "");
            let Some(root) = root_of(doc, host).or_else(|| self.copy.iter().find(|(_, c)| **c == host).and_then(|(own, _)| root_of(doc, *own))) else { continue };
            let css: String = under(doc, root).into_iter().filter(|id| tag(doc, *id) == "style").map(|id| text_of(doc, id) + "\n").collect();
            // What it takes over from outside: the inherited part of the element's style, and the variables that it uses.
            let mut round = String::new();
            if let Some(style) = doc.get_node(host).and_then(|n| n.primary_styles()) {
                for one in NonCustomPropertyId::iter() { if let Some(own) = one.as_longhand().filter(|l| l.inherited() && !l.name().starts_with("-x-") && !l.name().starts_with("-moz")) { round.push_str(&format!("{}:{}!important;", own.name(), said(doc, host, &style, own))); } }
            }
            for name in css.split("--").skip(1).map(|r| r.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).next().unwrap_or("")).collect::<HashSet<_>>() { let own = value_of(doc, host, &format!("--{name}")); if !own.trim().is_empty() { round.push_str(&format!("--{name}:{own};")); } }
            let mut words = String::new();
            for id in kids(doc, host) { if self.made.contains(&id) { self.write(doc, id, &mut words); } }
            let given: String = doc.get_node(host).and_then(|n| n.attrs()).unwrap_or(&[]).iter().filter(|a| &*a.name.local != "style").map(|a| format!(" {}=\"{}\"", crate::dom::qualified(&a.name), crate::dom::escaped(&a.value, true))).collect();
            let html = format!("<!DOCTYPE html><style>{}</style><body><da-host{given} style=\"{}\">{words}</da-host>", inward(&css), crate::dom::escaped(&round, true));
            let (w, h) = doc.viewport().logical_size();
            let mut apart = blitz_html::HtmlDocument::from_html(&html, DocumentConfig { viewport: Some(Viewport::new((w * DENSITY) as u32, (h * DENSITY) as u32, DENSITY, ColorScheme::Light)), ua_stylesheets: crate::fonts::sheets(), ..Default::default() });
            apart.add_user_agent_stylesheet(UserAgentStylesheet::parse(&format!("{}{}", crate::fit::DEFAULTS, crate::controls::DEFAULTS)));
            apart.resolve_at_frame_time();
            for id in crate::dom::find(&apart, None, &format!("[{MARK}]"), usize::MAX) {
                let Some(name) = attr(&apart, id, MARK).and_then(|v| v.split(' ').find(|p| p.starts_with('n')).map(str::to_string)) else { continue };
                sheet.push_str(&format!("[{MARK}~=\"{name}\"]{{{}}}", frozen(&apart, id, &["content"])));
                let Some(node) = apart.get_node(id) else { continue };
                for (part, own) in [("before", node.before()), ("after", node.after())] { sheet.push_str(&format!("[{MARK}~=\"{name}\"]::{part}{{{}}}", own.map_or("content:none!important;".into(), |own| frozen(&apart, own, &[])))); }
            }
        }
        self.wear(doc, &sheet)
    }

    /// A part of a copy in writing, without what is in its slots.
    fn write(&self, doc: &BaseDocument, id: NodeId, out: &mut String) {
        if !self.made.contains(&id) { return }
        let Some(node) = doc.get_node(id) else { return };
        if node.is_text_node() { out.push_str(&crate::dom::escaped(&text_of(doc, id), false)); return }
        let Some(own) = node.element_data() else { return };
        out.push_str(&format!("<{}", own.name.local));
        for a in node.attrs().unwrap_or(&[]) { out.push_str(&format!(" {}=\"{}\"", crate::dom::qualified(&a.name), crate::dom::escaped(&a.value, true))); }
        out.push('>');
        if matches!(&*own.name.local, "img" | "input" | "br" | "hr" | "wbr" | "source" | "col") { return }
        for child in self.light.get(&id).cloned().unwrap_or_else(|| kids(doc, id)) { self.write(doc, child, out); }
        out.push_str(&format!("</{}>", own.name.local));
    }

    /// Puts everything back as the page has it.
    pub fn unfold(&mut self, doc: &mut BaseDocument) {
        for id in self.home.keys() { if doc.get_node(*id).is_some() { doc.mutate().remove_node(*id); } }
        for id in under(doc, doc.root_node().id) { if attr(doc, id, &format!("{MARK}-own")).is_some() { doc.mutate().clear_attribute(id, html_name(&format!("{MARK}-own"))); } }
        for (host, own) in &self.light {
            if self.made.contains(host) || doc.get_node(*host).is_none() { continue }
            for old in kids(doc, *host) { doc.mutate().remove_and_drop_node(old); }
            for name in ["host", "done"] { doc.mutate().clear_attribute(*host, html_name(&format!("{MARK}-{name}"))); }
            doc.mutate().append_children(*host, own);
        }
        for own in &self.sheets { doc.remove_user_agent_stylesheet(own); }
        *self = Folds::default();
    }
}

/// An attribute that only this file knows of.
pub fn ours(name: &str) -> bool { name.starts_with(MARK) }
