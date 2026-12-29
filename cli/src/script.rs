//! Runs a page's own script against its layout, and hands back what it came to.
use std::cell::RefCell;
use std::rc::Rc;

use blitz_dom::{BaseDocument, NodeId};
use rquickjs::{CatchResultExt, Context, Ctx, Function, Object, Runtime, TypedArray};

use blitz_dom::node::ImageData;
use crate::dom::{self, Pages};
use crate::picture;

type Shared = Rc<RefCell<Pages>>;

fn node(id: f64) -> NodeId {
    NodeId::from_u64(id as u64)
}
fn number(id: NodeId) -> f64 {
    id.as_u64() as f64
}
fn some(id: Option<NodeId>) -> f64 {
    id.map_or(-1.0, number)
}

fn offer<'js>(c: &Ctx<'js>, pages: &Shared) -> rquickjs::Result<Object<'js>> {
    let out = Object::new(c.clone())?;
    macro_rules! give {
        ($name:literal, |$p:ident $(, $arg:ident : $kind:ty)*| $body:expr) => {{
            let shared = pages.clone();
            out.set($name, Function::new(c.clone(), move |$($arg: $kind),*| { #[allow(unused_mut)] let mut $p = shared.borrow_mut(); $body })?)?;
        }};
    }
    fn ask<R: Default>(p: &mut Pages, at: usize, act: impl FnOnce(&mut BaseDocument) -> R) -> R {
        p.with(at, act).unwrap_or_default()
    }
    give!("root", |p, at: usize| ask(&mut p, at, |d| number(d.root_node().id)));
    give!("kind", |p, at: usize, id: f64| ask(&mut p, at, |d| match d.get_node(node(id)) {
        Some(n) if n.is_text_node() => 3,
        Some(n) if n.is_element() => 1,
        Some(n) if n.id == d.root_node().id => 9,
        _ => 8,
    }));
    give!("tag", |p, at: usize, id: f64| ask(&mut p, at, |d| d.get_node(node(id)).and_then(|n| n.element_data()).map(|e| e.name.local.to_string()).unwrap_or_default()));
    give!("space", |p, at: usize, id: f64| ask(&mut p, at, |d| d.get_node(node(id)).and_then(|n| n.element_data()).map(|e| e.name.ns.to_string()).unwrap_or_default()));
    give!("parent", |p, at: usize, id: f64| ask(&mut p, at, |d| Some(some(d.get_node(node(id)).and_then(|n| n.parent)))).unwrap_or(-1.0));
    give!("children", |p, at: usize, id: f64, elements: bool| ask(&mut p, at, |d| {
        let Some(n) = d.get_node(node(id)) else { return vec![] };
        n.children.iter().filter(|c| d.get_node(**c).is_some_and(|c| c.is_element() || (!elements && !c.is_anonymous()))).map(|c| number(*c)).collect::<Vec<f64>>()
    }));
    give!("text", |p, at: usize, id: f64| ask(&mut p, at, |d| dom::text_of(d, node(id))));
    give!("setText", |p, at: usize, id: f64, value: String| {
        p.change_in(at, node(id), |d| {
            let id = node(id);
            if d.get_node(id).is_some_and(|n| n.is_text_node()) {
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
    give!("make", |p, at: usize, space: String, tag: String| {
        let made = p.with(at, |d| dom::make(d, &space, &tag));
        if let Some(id) = made { p.made(at, id); }
        made.map(number).unwrap_or_default()
    });
    give!("makeText", |p, at: usize, value: String| ask(&mut p, at, |d| number(d.create_text_node(&value))));
    give!("clone", |p, at: usize, id: f64| ask(&mut p, at, |d| number(d.deep_clone_node(node(id)))));
    give!("insert", |p, at: usize, up: f64, id: f64, before: f64| {
        if ask(&mut p, at, |d| d.get_node(node(id)).is_some_and(|n| n.parent.is_some())) { p.lift(at, node(id)); }
        p.change_in(at, node(id), |d| {
            let mut change = d.mutate();
            if before < 0.0 { change.append_children(node(up), &[node(id)]) } else { change.insert_nodes_before(node(before), &[node(id)]) }
        });
    });
    give!("remove", |p, at: usize, id: f64| { p.lift(at, node(id)); });
    give!("setMarkup", |p, at: usize, id: f64, html: String| { p.change_in(at, node(id), |d| d.mutate().set_inner_html(node(id), &html)); });
    give!("markup", |p, at: usize, id: f64| ask(&mut p, at, |d| d.get_node(node(id)).map(|n| dom::bare(n.outer_html())).unwrap_or_default()));
    give!("attribute", |p, at: usize, id: f64, name: String| p.attribute(at, node(id), &name));
    give!("attributes", |p, at: usize, id: f64| p.attribute_names(at, node(id)));
    give!("setAttribute", |p, at: usize, id: f64, name: String, value: Option<String>| {
        // A mark for script to find again changes nothing that is drawn, unless a style sheet asks for it: that is worked out by the engine.
        p.change_in(at, node(id), |d| dom::set_attribute(d, node(id), &name, value.as_deref()));
    });
    give!("query", |p, at: usize, id: f64, selector: String, all: bool| ask(&mut p, at, |d| {
        let root = node(id);
        let inside = |found: NodeId| { let mut up = d.get_node(found).and_then(|n| n.parent); while let Some(at) = up { if at == root { return true; } up = d.get_node(at).and_then(|n| n.parent); } false };
        let found = d.query_selector_all_in(root, &selector).map(|f| f.to_vec()).unwrap_or_default();
        let mut found: Vec<f64> = found.into_iter().filter(|f| *f != root && inside(*f)).map(number).collect();
        if !all { found.truncate(1); }
        found
    }));
    give!("matches", |p, at: usize, id: f64, selector: String| ask(&mut p, at, |d| d.matches_selector(node(id), &selector).unwrap_or(false)));
    give!("closest", |p, at: usize, id: f64, selector: String| ask(&mut p, at, |d| Some(some(d.closest(node(id), &selector).ok().flatten()))).unwrap_or(-1.0));
    give!("boxes", |p, at: usize, id: f64| p.boxes(at, node(id)));
    give!("textBoxes", |p, at: usize, id: f64, from: usize, to: usize| p.text_boxes(at, node(id), from, to));
    give!("metrics", |p, at: usize, id: f64| p.metrics(at, node(id)));
    give!("size", |p, at: usize| p.size(at));
    give!("style", |p, at: usize, id: f64, name: String, pseudo: String| p.style(at, node(id), &name, &pseudo));
    give!("frame", |p, at: usize, id: f64| p.frame(at, node(id)));
    give!("picture", |p, at: usize, id: f64| ask(&mut p, at, |d| opened(d, node(id), picture::size).unwrap_or_else(|| vec![0.0, 0.0])));
    give!("media", |p, at: usize, media: String| { let _ = at; p.width > 0 && !media.contains("dark") && !media.contains("reduce") && !media.contains("print") });
    give!("declarations", |p, own: String| ask(&mut p, 0, |d| d.style_attr_serialize(&own)));
    give!("declared", |p, own: String, name: String| ask(&mut p, 0, |d| d.style_attr_get_property(&own, &name)));
    give!("declare", |p, own: String, name: String, value: String| {
        let (value, important) = match value.strip_suffix(" !important") { Some(v) => (v.to_string(), true), None => (value, false) };
        ask(&mut p, 0, |d| {
            if value.is_empty() { d.style_attr_remove_property(&own, &name).map(|r| r.0).unwrap_or(own) } else { d.style_attr_set_property(&own, &name, &value, important).unwrap_or(own) }
        })
    });
    give!("supports", |p, name: String, value: String| ask(&mut p, 0, |d| d.css_declaration_is_valid(&name, &value)));
    give!("hasSheet", |p, at: usize, id: f64| ask(&mut p, at, |d| d.node_has_stylesheet(node(id))));
    give!("rule", |p, at: usize, id: f64, path: Vec<usize>| ask(&mut p, at, |d| d.stylesheet_rule_info(node(id), &path)).map(|r| {
        // name, text, has rules, has style ("" or "1"), then pairs.
        let mut out = vec![r.interface.to_string(), r.css_text, if r.has_child_rules { "1".into() } else { String::new() }, if r.has_style { "1".into() } else { String::new() }];
        for (name, value) in r.attributes { out.push(name.into()); out.push(value); }
        out
    }));
    give!("ruleText", |p, at: usize, id: f64, path: Vec<usize>| ask(&mut p, at, |d| d.stylesheet_rule_style_css_text(node(id), &path).unwrap_or_default()));
    give!("ruleValue", |p, at: usize, id: f64, path: Vec<usize>, name: String| ask(&mut p, at, |d| d.stylesheet_rule_style_get_property(node(id), &path, &name).map(|v| v.0).unwrap_or_default()));
    give!("colour", |p, value: String| ask(&mut p, 0, |d| colour(d, &value)));
    give!("join", |p, base: String, link: String| { let _ = &p; blitz_traits::net::Url::parse(&base).and_then(|b| b.join(&link)).or_else(|_| blitz_traits::net::Url::parse(&link)).map(|u| u.to_string()).unwrap_or(link) });
    let shared = pages.clone();
    // Every dot of a picture on a ground of one colour: red, green, blue and alpha, row by row.
    out.set("dots", Function::new(c.clone(), move |c: Ctx<'js>, at: usize, id: f64, ground: Vec<f64>| -> rquickjs::Result<TypedArray<'js, u8>> {
        let ground = [0, 1, 2, 3].map(|n| *ground.get(n).unwrap_or(&0.0) as u8);
        let dots = shared.borrow_mut().with(at, |d| opened(d, node(id), |image| picture::dots(image, ground))).flatten().unwrap_or_default();
        TypedArray::<u8>::new(c, dots)
    })?)?;
    out.set("say", Function::new(c.clone(), |words: String| if std::env::var_os("DIFF_ANYTHING_DEBUG").is_some() { eprintln!("{words}") })?)?;
    Ok(out)
}

/// What a picture on the page holds. One that is not on the page has not been opened: it is put there for as long as that takes.
fn opened<R>(d: &mut BaseDocument, id: NodeId, look: impl FnOnce(&ImageData) -> Option<R>) -> Option<R> {
    let loose = d.get_node(id)?.parent.is_none();
    if loose && let Some(root) = d.try_root_element().map(|r| r.id) { d.mutate().append_children(root, &[id]); }
    d.handle_messages();
    let found = d.get_node(id).and_then(|n| n.element_data()?.image_data()).and_then(look);
    if loose { d.mutate().remove_node(id); }
    found
}

/// Red, green, blue and alpha (0 to 255) of a colour written any way a style sheet can, or nothing.
fn colour(doc: &BaseDocument, value: &str) -> Vec<f64> {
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
    context: Context,
    runtime: Runtime,
}

fn failed(c: &Ctx, what: &str, e: rquickjs::CaughtError) -> String {
    let _ = c;
    format!("{what}: {e}")
}

impl Page {
    /// Opens a page and runs its scripts until nothing is left to do.
    pub fn open(pages: Pages) -> Result<Self, String> {
        let pages = Rc::new(RefCell::new(pages));
        let runtime = Runtime::new().map_err(|e| e.to_string())?;
        runtime.set_max_stack_size(64 << 20);
        // A fresh heap is collected over and over while a page is read. There is room.
        runtime.set_gc_threshold(256 << 20);
        let context = Context::full(&runtime).map_err(|e| e.to_string())?;
        let own = Self { pages, context, runtime };
        own.context.with(|c| -> Result<(), String> {
            let offered = offer(&c, &own.pages).map_err(|e| e.to_string())?;
            c.globals().set("$", offered).map_err(|e| e.to_string())?;
            crate::reader::offer(&c).map_err(|e| e.to_string())?;
            c.eval::<(), _>(include_str!("dom.js")).catch(&c).map_err(|e| failed(&c, "dom", e))?;
            let scripts: Vec<String> = c.eval("$scripts()").catch(&c).map_err(|e| failed(&c, "scripts", e))?;
            for script in scripts {
                c.eval::<(), _>(script).catch(&c).map_err(|e| failed(&c, "script", e))?;
            }
            c.eval::<(), _>("$loaded()").catch(&c).map_err(|e| failed(&c, "load", e))
        })?;
        own.run()?;
        Ok(own)
    }

    fn run(&self) -> Result<(), String> {
        loop {
            self.context.with(|c| c.drain_jobs()).map_err(|e| format!("script: {e}"))?;
            let more = self.context.with(|c| c.eval::<bool, _>("$tick()").catch(&c).map_err(|e| failed(&c, "script", e)))?;
            if !more && !self.runtime.is_job_pending() {
                return Ok(());
            }
        }
    }

    pub fn ask(&self, script: &str) -> Result<Option<String>, String> {
        self.context.with(|c| c.eval::<Option<String>, _>(script).catch(&c).map_err(|e| failed(&c, "script", e)))
    }
}
