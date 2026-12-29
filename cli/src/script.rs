//! Runs a page's own script against its layout, and hands back what it came to.
use std::cell::RefCell;
use std::rc::Rc;

use blitz_dom::{BaseDocument, NodeId};
use rquickjs::{CatchResultExt, Context, Ctx, Function, Object, Runtime, TypedArray, Value};

use blitz_dom::node::ImageData;
use crate::dom::{self, Pages};
use crate::guest::{self, At, Found, Guests, Id, Own, Spot};
use crate::picture;

pub type Shared = Rc<RefCell<Pages>>;

fn node(id: f64) -> NodeId {
    NodeId::from_u64(id as u64)
}
fn number(id: NodeId) -> f64 {
    id.as_u64() as f64
}
fn some(id: Option<NodeId>) -> f64 {
    id.map_or(-1.0, number)
}

/// The functions `dom.js` is built on. A script of a compared page gets them too, and may name only its own page and what
/// is in it: what `At` and `Id` refuse comes back empty.
pub fn offer<'js>(c: &Ctx<'js>, pages: &Shared) -> rquickjs::Result<Object<'js>> {
    let out = Object::new(c.clone())?;
    macro_rules! give {
        ($name:literal, |$p:ident $(, $arg:ident : $kind:ty)*| $body:expr) => {{
            let shared = pages.clone();
            out.set($name, Function::new(c.clone(), move |$($arg: $kind),*| { let _span = crate::times::span(concat!("$.", $name)); #[allow(unused_mut)] let mut $p = shared.borrow_mut(); if false $(|| !$arg.own(&mut $p))* { return Default::default(); } $(let $arg = $arg.plain();)* $body })?)?;
        }};
    }
    fn ask<R: Default>(p: &mut Pages, at: usize, act: impl FnOnce(&mut BaseDocument) -> R) -> R {
        p.with(at, act).unwrap_or_default()
    }
    /// The same, for what goes by where a node is on the page and not in the layout.
    fn asked<R: Default>(p: &mut Pages, at: usize, act: impl FnOnce(&mut BaseDocument, &crate::shadow::Folds) -> R) -> R {
        let own = p.folds.remove(&at);
        let none = Default::default();
        let out = p.with(at, |d| act(d, own.as_ref().unwrap_or(&none))).unwrap_or_default();
        if let Some(own) = own { p.folds.insert(at, own); }
        out
    }
    give!("root", |p, at: At| ask(&mut p, at, |d| Found(number(d.root_node().id))));
    give!("kind", |p, at: At, id: Id| ask(&mut p, at, |d| match d.get_node(node(id)) {
        Some(n) if n.is_text_node() => 3,
        Some(n) if n.is_element() => 1,
        Some(n) if n.id == d.root_node().id => 9,
        _ => 8,
    }));
    give!("tag", |p, at: At, id: Id| ask(&mut p, at, |d| d.get_node(node(id)).and_then(|n| n.element_data()).map(|e| e.name.local.to_string()).unwrap_or_default()));
    give!("space", |p, at: At, id: Id| ask(&mut p, at, |d| d.get_node(node(id)).and_then(|n| n.element_data()).map(|e| e.name.ns.to_string()).unwrap_or_default()));
    give!("parent", |p, at: At, id: Id| asked(&mut p, at, |d, f| Found(some(f.parent(d, node(id))))));
    give!("children", |p, at: At, id: Id, elements: bool| asked(&mut p, at, |d, f| {
        f.children(d, node(id)).iter().filter(|c| d.get_node(**c).is_some_and(|c| c.is_element() || (!elements && !c.is_anonymous()))).map(|c| number(*c)).collect::<Vec<f64>>()
    }));
    give!("within", |p, at: At, id: Id, up: Id| asked(&mut p, at, |d, f| {
        let mut own = Some(node(id));
        while let Some(at) = own { if at == node(up) { return true } own = f.parent(d, at); }
        false
    }));
    // What stands right after or before it.
    give!("beside", |p, at: At, id: Id, back: bool, elements: bool| asked(&mut p, at, |d, f| {
        let all = f.parent(d, node(id)).map(|up| f.children(d, up)).unwrap_or_default();
        let mut from = all.iter().position(|c| *c == node(id)).map_or(-1, |at| at as i32 + if back { -1 } else { 1 });
        while from >= 0 && let Some(c) = all.get(from as usize) {
            if d.get_node(*c).is_some_and(|c| c.is_element() || (!elements && !c.is_anonymous())) { return Found(number(*c)) }
            from += if back { -1 } else { 1 };
        }
        Found(some(None))
    }));
    give!("text", |p, at: At, id: Id| asked(&mut p, at, |d, f| f.text(d, node(id))));
    // Script gave an element a shadow root.
    give!("shade", |p, at: At, id: Id, root: Id| { p.change(at, |d| crate::shadow::attach(d, node(id), node(root))); });
    give!("setText", |p, at: At, id: Id, value: Said| {
        if !p.may_write(at, node(id), true) || !p.may_make(at, 1) { return; }
        p.change_in(at, node(id), |d| {
            let id = node(id);
            if d.get_node(id).is_some_and(|n| n.is_text_node() || matches!(n.data, blitz_dom::NodeData::Comment { .. })) {
                d.mutate().set_node_text(id, &value);
                return;
            }
            let old: Vec<NodeId> = d.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default();
            let new = if value.is_empty() { None } else { Some(d.create_text_node(&value)) };
            let mut change = d.mutate();
            for child in old { change.remove_node(child); }
            if let Some(new) = new { change.append_children(id, &[new]); }
        });
    });
    give!("make", |p, at: At, space: Said, tag: Said| {
        if !p.may_make(at, 1) { return Found::default(); }
        let made = p.with(at, |d| dom::make(d, &space, &tag));
        if let Some(id) = made { p.made(at, id); }
        Found(some(made))
    });
    give!("makeText", |p, at: At, value: Said| if p.may_make(at, 1) { ask(&mut p, at, |d| Found(number(d.create_text_node(&value)))) } else { Found::default() });
    give!("clone", |p, at: At, id: Id| if { p.unfold(at); p.may_copy(at, node(id)) } { ask(&mut p, at, |d| Found(number(dom::copy(d, node(id))))) } else { Found::default() });
    give!("insert", |p, at: At, up: Id, id: Id, before: Spot| {
        p.unfold(at);
        if !p.may_insert(at, node(up), node(id), before) { return false; }
        if ask(&mut p, at, |d| d.get_node(node(id)).is_some_and(|n| n.parent.is_some())) { p.lift(at, node(id)); }
        p.change_at(at, node(id), Some(node(up)), |d| {
            let mut change = d.mutate();
            if before < 0.0 { change.append_children(node(up), &[node(id)]) } else { change.insert_nodes_before(node(before), &[node(id)]) }
        });
        true
    });
    give!("remove", |p, at: At, id: Id| if { p.unfold(at); p.may_remove(at, node(id)) } { p.lift(at, node(id)); });
    give!("setMarkup", |p, at: At, id: Id, html: Said| {
        p.unfold(at);
        if !p.may_write(at, node(id), false) || !p.may_make(at, html.matches('<').count() * 2) { return; }
        p.change_in(at, node(id), |d| d.mutate().set_inner_html(node(id), &html));
        p.check_deep(at, node(id));
    });
    give!("markup", |p, at: At, id: Id| p.markup(at, node(id)));
    give!("attribute", |p, at: At, id: Id, name: Said| p.attribute(at, node(id), &name));
    give!("attributes", |p, at: At, id: Id| p.attribute_names(at, node(id)));
    give!("setAttribute", |p, at: At, id: Id, name: Said, value: Option<Said>| {
        if !p.may_write(at, node(id), false) { return; }
        // A mark for script to find again changes nothing that is drawn, unless a style sheet asks for it: that is worked out by the engine.
        p.change_in(at, node(id), |d| dom::set_attribute(d, node(id), &name, value.as_deref()));
    });
    give!("query", |p, at: At, id: Id, selector: Said, all: bool| asked(&mut p, at, |d, f|
        dom::find_in(d, Some(f), Some(node(id)), &selector, if all { usize::MAX } else { 1 }).into_iter().map(number).collect::<Vec<f64>>()));
    give!("matches", |p, at: At, id: Id, selector: Said| ask(&mut p, at, |d| d.get_node(node(id)).is_some_and(|n| n.is_element()) && dom::matches(d, node(id), &selector)));
    give!("closest", |p, at: At, id: Id, selector: Said| asked(&mut p, at, |d, f| {
        let mut own = Some(node(id)).filter(|id| d.get_node(*id).is_some_and(|n| n.is_element()));
        while let Some(from) = own {
            let found = dom::closest(d, from, &selector);
            if !found.is_some_and(|id| f.hides(id)) { return Found(some(found)); }
            // It came to a part of a shadow root on its way up, so it goes on above that.
            own = found;
            while let Some(up) = own.filter(|id| f.hides(*id)) { own = d.get_node(up).and_then(|n| n.parent); }
        }
        Found(some(None))
    }));
    give!("boxes", |p, at: At, id: Id| p.boxes(at, node(id)));
    give!("textBoxes", |p, at: At, id: Id, from: usize, to: usize| p.text_boxes(at, node(id), from, to));
    give!("reads", |p, at: At, id: Id| p.reads(at, node(id)));
    give!("metrics", |p, at: At, id: Id| p.metrics(at, node(id)));
    give!("size", |p, at: At| p.size(at));
    give!("style", |p, at: At, id: Id, name: Said, pseudo: Said| p.style(at, node(id), &name, &pseudo));
    give!("frame", |p, at: At, id: Id| p.frame(at, node(id)));
    give!("picture", |p, at: At, id: Id| if !p.may_write(at, node(id), false) { vec![] } else { ask(&mut p, at, |d| opened(d, node(id), picture::size).unwrap_or_else(|| vec![0.0, 0.0])) });
    give!("words", |p, at: At, id: Id| p.words.get(&(at, node(id))).cloned());
    give!("canvas", |p, at: At, id: Id| p.canvas(at, node(id)));
    give!("media", |p, at: At, media: Said| { let _ = at; p.width > 0 && !media.contains("dark") && !media.contains("reduce") && !media.contains("print") });
    give!("declarations", |p, own: Said| ask(&mut p, 0, |d| d.style_attr_serialize(&own)));
    give!("declared", |p, own: Said, name: Said| ask(&mut p, 0, |d| d.style_attr_get_property(&own, &name)));
    give!("declare", |p, own: Said, name: Said, value: Said| {
        let (value, important) = match value.strip_suffix(" !important") { Some(v) => (v.to_string(), true), None => (value, false) };
        ask(&mut p, 0, |d| {
            if value.is_empty() { d.style_attr_remove_property(&own, &name).map(|r| r.0).unwrap_or(own) } else { d.style_attr_set_property(&own, &name, &value, important).unwrap_or(own) }
        })
    });
    give!("supports", |p, name: Said, value: Said| ask(&mut p, 0, |d| d.css_declaration_is_valid(&name, &value)));
    give!("hasSheet", |p, at: At, id: Id| ask(&mut p, at, |d| d.node_has_stylesheet(node(id))));
    give!("rule", |p, at: At, id: Id, path: Vec<usize>| ask(&mut p, at, |d| d.stylesheet_rule_info(node(id), &path)).map(|r| {
        // name, text, has rules, has style ("" or "1"), then pairs.
        let mut out = vec![r.interface.to_string(), r.css_text, if r.has_child_rules { "1".into() } else { String::new() }, if r.has_style { "1".into() } else { String::new() }];
        for (name, value) in r.attributes { out.push(name.into()); out.push(value); }
        out
    }));
    give!("ruleText", |p, at: At, id: Id, path: Vec<usize>| ask(&mut p, at, |d| d.stylesheet_rule_style_css_text(node(id), &path).unwrap_or_default()));
    give!("ruleValue", |p, at: At, id: Id, path: Vec<usize>, name: Said| ask(&mut p, at, |d| d.stylesheet_rule_style_get_property(node(id), &path, &name).map(|v| v.0).unwrap_or_default()));
    give!("colour", |p, value: Said| ask(&mut p, 0, |d| colour(d, &value)));
    give!("join", |p, base: Said, link: Said| { let _ = &p; blitz_traits::net::Url::parse(&base).and_then(|b| b.join(&link)).or_else(|_| blitz_traits::net::Url::parse(&link)).map(|u| u.to_string()).unwrap_or(link) });
    // Not for a compared page's own script, which is asked of too, by the page around it.
    if pages.borrow().held.is_none() { out.set("marks", pages.borrow().marks.shared(c)?)?; }
    let laid = pages.clone();
    out.set("settle", Function::new(c.clone(), move |page: usize, id: f64, whole: bool| laid.borrow_mut().settle_for(page, node(id), whole))?)?;
    let shared = pages.clone();
    // Every dot of a picture on a ground of one colour: red, green, blue and alpha, row by row.
    out.set("dots", Function::new(c.clone(), move |c: Ctx<'js>, at: usize, id: f64, ground: Vec<f64>| -> rquickjs::Result<TypedArray<'js, u8>> {
        let ground = [0, 1, 2, 3].map(|n| *ground.get(n).unwrap_or(&0.0) as u8);
        let dots = shared.borrow_mut().with(at, |d| opened(d, node(id), |image| picture::dots(image, ground))).flatten().unwrap_or_default();
        TypedArray::<u8>::new(c, dots)
    })?)?;
    give!("selector", |p, selector: Said| p.with(0, |d| d.matches_selector(d.root_node().id, &selector).is_ok()).unwrap_or(false));
    // How long a line is, and the point that is so far along it.
    out.set("along", Function::new(c.clone(), |line: String, far: f64| guest::along(&line, far))?)?;
    out.set("say", Function::new(c.clone(), |words: String| if std::env::var_os("DIFF_ANYTHING_DEBUG").is_some() { eprintln!("{words}") })?)?;
    Ok(out)
}

/// What a picture on the page holds. One that is not on the page has not been opened: it is put there for as long as that takes.
pub fn opened<R>(d: &mut BaseDocument, id: NodeId, look: impl FnOnce(&ImageData) -> Option<R>) -> Option<R> {
    let loose = d.get_node(id)?.parent.is_none();
    if loose && let Some(root) = d.try_root_element().map(|r| r.id) { d.mutate().append_children(root, &[id]); }
    d.handle_messages();
    let found = d.get_node(id).and_then(|n| n.element_data()?.image_data()).and_then(look);
    if loose { d.mutate().remove_node(id); }
    found
}

/// Words from a script. One that cut them in the middle of an emoji has half a letter in them, which no text in Rust can
/// hold: it is replaced as a browser does when it shows it.
pub struct Said(pub String);
impl<'js> rquickjs::FromJs<'js> for Said {
    fn from_js(c: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> {
        if let Some(own) = value.as_string() {
            if let Ok(own) = own.to_string() { return Ok(Said(own)); }
            let whole: Function = c.eval("(words) => words.toWellFormed()")?;
            return Ok(Said(whole.call((value,))?));
        }
        String::from_js(c, value).map(Said)
    }
}

/// Red, green, blue and alpha (0 to 255) of a colour written any way a style sheet can, or nothing.
pub fn colour(doc: &BaseDocument, value: &str) -> Vec<f64> {
    if !doc.css_declaration_is_valid("color", value) {
        return vec![];
    }
    usvg_colour(value).unwrap_or_default()
}
fn usvg_colour(value: &str) -> Option<Vec<f64>> {
    let c = value.trim().parse::<svgtypes::Color>().ok()?;
    Some(vec![c.red as f64, c.green as f64, c.blue as f64, c.alpha as f64])
}

pub struct Page {
    pub pages: Shared,
    guests: Rc<Guests>,
    context: Context,
    runtime: Runtime,
    /// What went wrong in the page's own scripts, the first of it. As in a browser, the rest goes on.
    pub fault: Rc<RefCell<Option<String>>>,
}

fn failed(c: &Ctx, what: &str, e: rquickjs::CaughtError) -> String {
    let _ = c;
    format!("{what}: {e}")
}

/// A script engine that has no page yet. It is made while the fonts are looked for.
pub struct Engine { context: Context, runtime: Runtime, read: crate::ready::Read }

impl Engine {
    pub fn new() -> Result<Self, String> {
        let _span = crate::times::span("script: engine");
        let runtime = Runtime::new().map_err(|e| e.to_string())?;
        runtime.set_max_stack_size(64 << 20);
        // A fresh heap is collected over and over while a page is read. There is room.
        runtime.set_gc_threshold(256 << 20);
        let context = Context::full(&runtime).map_err(|e| e.to_string())?;
        let read = context.with(|c| crate::ready::Read::ahead(&c)).map_err(|e| e.to_string())?;
        Ok(Self { context, runtime, read })
    }
}

impl Page {
    /// Opens a page and runs its scripts until nothing is left to do.
    pub fn open(pages: Pages, engine: Engine) -> Result<Self, String> {
        let pages = Rc::new(RefCell::new(pages));
        let Engine { context, runtime, mut read } = engine;
        let own = Self { pages, guests: Rc::default(), context, runtime, fault: Rc::default() };
        #[cfg(feature = "times")]
        crate::times::watch(&own.runtime, &own.context);
        let ready = crate::times::span("script: read");
        own.context.with(|c| -> Result<(), String> {
            let offered = offer(&c, &own.pages).map_err(|e| e.to_string())?;
            // What is written in the page in a frame runs in an engine of its own: see guest.rs.
            let (pages, guests) = (own.pages.clone(), own.guests.clone());
            let guest = Function::new(c.clone(), move |page: usize, name: String, now: f64, shown: String| guests.begin(&pages, page, &name, now, &crate::beside::of(&shown))).map_err(|e| e.to_string())?;
            offered.set("guest", guest).map_err(|e| e.to_string())?;
            offered.set("rank", Function::new(c.clone(), crate::rank::rank)).map_err(|e| e.to_string())?;
            offered.set("boxesNear", crate::rank::near(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            let fault = own.fault.clone();
            offered.set("fault", Function::new(c.clone(), move |words: String, at: String| {
                if std::env::var_os("DIFF_ANYTHING_DEBUG").is_some() { eprintln!("script: {words}\n{at}"); }
                fault.borrow_mut().get_or_insert(words);
            })).map_err(|e| e.to_string())?;
            c.globals().set("$", offered).map_err(|e| e.to_string())?;
            crate::reader::offer(&c).map_err(|e| e.to_string())?;
            read.run(&c, crate::ready::SORT).catch(&c).map_err(|e| failed(&c, "sort", e))?;
            read.run(&c, crate::ready::RANK).catch(&c).map_err(|e| failed(&c, "rank", e))?;
            read.run(&c, crate::ready::DOM).catch(&c).map_err(|e| failed(&c, "dom", e))?;
            let scripts: Vec<String> = c.eval("$scripts()").catch(&c).map_err(|e| failed(&c, "scripts", e))?;
            for script in scripts {
                let ran = match crate::ready::of(&script) { Some(code) => read.run(&c, code), None => c.globals().get::<_, Function>("$quick").and_then(|quick| quick.call::<_, String>((script,))).and_then(|quick| c.eval::<(), _>(quick)) };
                if let Err(e) = ran.catch(&c) { let e = failed(&c, "script", e); if std::env::var_os("DIFF_ANYTHING_DEBUG").is_some() { eprintln!("{e}"); } own.fault.borrow_mut().get_or_insert(e); }
            }
            read.clear(&c);
            c.eval::<(), _>("$loaded()").catch(&c).map_err(|e| failed(&c, "load", e))
        })?;
        drop(ready);
        let _span = crate::times::span("script: run");
        own.run()?;
        Ok(own)
    }

    fn run(&self) -> Result<(), String> {
        loop {
            self.context.with(|c| c.drain_jobs()).map_err(|e| format!("script: {e}"))?;
            // Whoever is due first goes first, on one clock. A page that is still at it when Chrome would take the picture is left there.
            if self.guests.any() {
                let own = self.context.with(|c| c.eval::<f64, _>("$next()").catch(&c).map_err(|e| failed(&c, "script", e)))?;
                let next = self.guests.next();
                if next <= own && next <= guest::END + 100.0 { self.guests.tick(&self.pages); continue; }
            }
            let more = self.context.with(|c| c.eval::<bool, _>("$tick()").catch(&c).map_err(|e| failed(&c, "script", e)))?;
            if !more && !self.runtime.is_job_pending() {
                if self.guests.any() || self.pages.borrow().moves { self.pages.borrow_mut().pass(std::time::Duration::from_millis(guest::END as u64)); }
                return Ok(());
            }
        }
    }

    /// Puts `Words` in the page, to ask things of.
    pub fn read_words(&self) -> Result<(), String> { self.context.with(|c| crate::ready::run::<()>(&c, crate::ready::WORDS).catch(&c).map_err(|e| failed(&c, "words", e))) }

    pub fn ask(&self, script: &str) -> Result<Option<String>, String> {
        self.context.with(|c| c.eval::<Option<String>, _>(script).catch(&c).map_err(|e| failed(&c, "script", e)))
    }
}
