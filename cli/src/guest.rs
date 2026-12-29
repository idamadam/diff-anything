//! Runs the scripts written in a page that is compared, as a browser would by the time the page is read.
//!
//! Such a page can be anybody's, so nothing in it is trusted. Each has a JavaScript engine of its own, which knows that
//! one page and nothing else: not the page around it, not the other side, no file, no program and no web. The functions
//! it is given (`offer` in script.rs) look nodes up in its own page only, and refuse what is not in it. It has a limit
//! on memory, on how deep it goes, on how much it puts on the page and on time. What goes over one is stopped, that is
//! said once, and the comparison goes on.
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use blitz_dom::{BaseDocument, NodeId};
use rquickjs::context::EvalOptions;
use rquickjs::{CatchResultExt, Context, Ctx, FromJs, Function, IntoJs, Module, Object, Persistent, Runtime, Value};

use crate::dom::Pages;
use crate::script::{self, Shared};

/// How long one script or one event may take, and all of a page's together.
const ONCE: Duration = Duration::from_secs(5);
const ALL: Duration = Duration::from_secs(15);
/// The same for a script that was stopped before and turns up again, in a close-up.
const AGAIN: Duration = Duration::from_millis(300);
/// Past this a script is somewhere it cannot be stopped from outside.
const STUCK: Duration = Duration::from_secs(8);
const MEMORY: usize = 256 << 20;
/// For all pages together: a page gets less when others hold a lot.
const MEMORY_ALL: usize = 768 << 20;
const STACK: usize = 2 << 20;
/// What a page can hold, how deep, and how many letters may be put on it in all.
const NODES: usize = 200_000;
const DEEP: usize = 400;
const LETTERS: usize = 256 << 20;
/// When Chrome takes the picture, on the clock of the page.
pub const END: f64 = 8000.0;

// ---- what a script names ----

/// A page, as script names it.
pub struct At(usize);
/// A node.
pub struct Id(f64);
/// A node, or -1 for none.
pub struct Spot(f64);
/// A node that goes back to script: none unless said otherwise.
pub struct Found(pub f64);
impl Default for Found {
    fn default() -> Self { Found(-1.0) }
}
impl<'js> IntoJs<'js> for Found {
    fn into_js(self, c: &Ctx<'js>) -> rquickjs::Result<Value<'js>> { self.0.into_js(c) }
}
fn whole<'js>(value: Value<'js>) -> rquickjs::Result<f64> {
    let kind = value.type_name();
    value.as_number().filter(|n| n.fract() == 0.0 && n.abs() < 9e15).ok_or(rquickjs::Error::new_from_js(kind, "whole number"))
}
impl<'js> FromJs<'js> for At {
    fn from_js(_: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> { whole(value).map(|n| At(if n < 0.0 { usize::MAX } else { n as usize })) }
}
impl<'js> FromJs<'js> for Id {
    fn from_js(_: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> { whole(value).map(Id) }
}
impl<'js> FromJs<'js> for Spot {
    fn from_js(_: &Ctx<'js>, value: Value<'js>) -> rquickjs::Result<Self> { whole(value).map(Spot) }
}

/// Whether script may name this, asked of everything it hands over before anything is done with it.
pub trait Own: Sized {
    type Plain;
    fn own(&self, _: &mut Pages) -> bool { true }
    fn plain(self) -> Self::Plain;
}
macro_rules! anyone { ($($kind:ty),*) => { $(impl Own for $kind { type Plain = $kind; fn plain(self) -> $kind { self } })* } }
anyone!(bool, usize, f64, Vec<usize>);
fn letters(pages: &Pages, more: usize) -> bool {
    let Some(hold) = &pages.held else { return true };
    hold.letters.set(hold.letters.get().saturating_add(more));
    if hold.letters.get() > LETTERS { hold.stop("put too much on the page"); }
    hold.letters.get() <= LETTERS
}
impl Own for String {
    type Plain = String;
    fn own(&self, pages: &mut Pages) -> bool { letters(pages, self.len()) }
    fn plain(self) -> String { self }
}
impl Own for Option<String> {
    type Plain = Option<String>;
    fn own(&self, pages: &mut Pages) -> bool { letters(pages, self.as_ref().map_or(0, String::len)) }
    fn plain(self) -> Option<String> { self }
}
impl Own for At {
    type Plain = usize;
    fn own(&self, pages: &mut Pages) -> bool {
        pages.looking = self.0;
        let Some(hold) = &pages.held else { return true };
        // What script asks of the layout can be slow, and the engine looks at the clock only now and then.
        if Instant::now() > hold.until.get() { hold.stop("ran too long"); }
        hold.page == self.0 && hold.why.get().is_none()
    }
    fn plain(self) -> usize { self.0 }
}
impl Own for Id {
    type Plain = f64;
    fn own(&self, pages: &mut Pages) -> bool {
        let (page, id) = (pages.looking, NodeId::from_u64(self.0.max(0.0) as u64));
        pages.held.is_none() || (self.0 >= 0.0 && pages.with(page, |doc| known(doc, id)).unwrap_or(false))
    }
    fn plain(self) -> f64 { self.0 }
}
impl Own for Spot {
    type Plain = f64;
    fn own(&self, pages: &mut Pages) -> bool { self.0 < 0.0 || Id(self.0).own(pages) }
    fn plain(self) -> f64 { self.0 }
}

/// Whether a node is one that the page itself has, and not one the layout made up for its own use.
fn known(doc: &BaseDocument, id: NodeId) -> bool {
    let Some(node) = doc.get_node(id) else { return false };
    let made_up = node.parent.and_then(|up| doc.get_node(up)).is_some_and(|up| up.before() == Some(id) || up.after() == Some(id));
    !node.is_anonymous() && !made_up
}

/// The page a script is held to while it runs.
#[derive(Clone)]
pub struct Hold {
    page: usize,
    until: Rc<Cell<Instant>>,
    why: Rc<Cell<Option<&'static str>>>,
    letters: Rc<Cell<usize>>,
}
impl Hold {
    fn stop(&self, why: &'static str) {
        if self.why.get().is_none() { self.why.set(Some(why)); }
    }
}

/// What script does to the page is looked at first, as the engine takes for granted that it makes sense.
impl Pages {
    fn may(&mut self, page: usize, ask: impl FnOnce(&BaseDocument) -> Result<(), &'static str>) -> bool {
        let Some(hold) = self.held.clone() else { return true };
        match self.with(page, |doc| ask(doc)) {
            Some(Ok(())) => true,
            Some(Err("")) | None => false,
            Some(Err(why)) => { hold.stop(why); false }
        }
    }
    /// An element, or with `words` a text or a comment.
    pub fn may_write(&mut self, page: usize, id: NodeId, words: bool) -> bool {
        self.may(page, |doc| match doc.get_node(id) {
            Some(node) if node.is_element() || (words && id != doc.root_node().id) => Ok(()),
            _ => Err(""),
        })
    }
    /// Room for this many more nodes.
    pub fn may_make(&mut self, page: usize, more: usize) -> bool {
        self.may(page, |doc| if doc.tree().len() + more > NODES { Err("put too much on the page") } else { Ok(()) })
    }
    pub fn may_copy(&mut self, page: usize, id: NodeId) -> bool {
        self.may(page, |doc| {
            if id == doc.root_node().id || within(doc, id).any(|(id, _)| doc.get_node(id).is_some_and(|n| n.element_data().is_some_and(|e| &*e.name.local == "iframe"))) { return Err(""); }
            if doc.tree().len() + within(doc, id).count() > NODES { Err("put too much on the page") } else { Ok(()) }
        })
    }
    pub fn may_insert(&mut self, page: usize, up: NodeId, id: NodeId, before: f64) -> bool {
        self.may(page, |doc| {
            let root = doc.root_node().id;
            let first = doc.try_root_element().map(|n| n.id);
            if id == root || up == root || Some(id) == first || !doc.get_node(up).is_some_and(|n| n.is_element()) { return Err(""); }
            if before >= 0.0 && (before as u64 == id.as_u64() || doc.get_node(NodeId::from_u64(before as u64)).and_then(|n| n.parent) != Some(up)) { return Err(""); }
            let (mut deep, mut at) = (0, Some(up));
            while let Some(id_up) = at {
                if id_up == id { return Err(""); }
                deep += 1;
                at = doc.get_node(id_up).and_then(|n| n.parent);
            }
            if deep + within(doc, id).map(|(_, deep)| deep).max().unwrap_or(0) > DEEP { Err("put things too deep inside each other") } else { Ok(()) }
        })
    }
    pub fn may_remove(&mut self, page: usize, id: NodeId) -> bool {
        self.may(page, |doc| if id == doc.root_node().id || doc.try_root_element().is_some_and(|n| n.id == id) { Err("") } else { Ok(()) })
    }
    /// After markup was read into an element: what is too deep for the layout goes again.
    pub fn check_deep(&mut self, page: usize, id: NodeId) {
        let above = |doc: &BaseDocument| { let (mut n, mut at) = (0, Some(id)); while let Some(up) = at { n += 1; at = doc.get_node(up).and_then(|n| n.parent); } n };
        if self.may(page, |doc| if above(doc) + within(doc, id).map(|(_, deep)| deep).max().unwrap_or(0) > DEEP { Err("put things too deep inside each other") } else { Ok(()) }) { return; }
        self.with(page, |doc| for child in doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default() { doc.mutate().remove_node(child); });
    }
}

/// A node and everything in it, with how deep each is.
fn within(doc: &BaseDocument, id: NodeId) -> impl Iterator<Item = (NodeId, usize)> {
    let mut stack = vec![(id, 0)];
    std::iter::from_fn(move || {
        let (id, deep) = stack.pop()?;
        stack.extend(doc.get_node(id).into_iter().flat_map(|n| n.children.iter().map(move |child| (*child, deep + 1))));
        Some((id, deep))
    })
}

// ---- running ----

/// What is running now, for whoever watches it from outside, and what is not to be run again.
#[derive(Default)]
struct Watch {
    running: Option<(u64, Instant)>,
    /// Stopped once already: gets less time.
    slow: HashSet<u64>,
    /// Could not be stopped: is left out.
    never: HashSet<u64>,
    said: HashSet<String>,
}
thread_local!(static WATCH: RefCell<Arc<Mutex<Watch>>> = RefCell::default());
fn watch<R>(act: impl FnOnce(&mut Watch) -> R) -> R {
    WATCH.with(|own| act(&mut own.borrow().lock().unwrap_or_else(|broken| broken.into_inner())))
}
/// Says something on stderr, once however many pages it is true of.
pub fn say(words: String) {
    if watch(|w| w.said.insert(words.clone())) { eprintln!("{words}"); }
}
pub fn print(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x100000001b3))
}

/// Does the work on a thread of its own, with a stack that a deep page fits on. If a script gets stuck where nothing
/// stops it, the work is started again without that script.
pub fn watched<R: Send + 'static>(act: impl Fn() -> R + Send + Sync + 'static) -> Result<R, String> {
    let (act, state) = (Arc::new(act), Arc::new(Mutex::new(Watch::default())));
    for _ in 0..8 {
        let ((tell, told), (own, theirs)) = (mpsc::channel(), (act.clone(), state.clone()));
        std::thread::Builder::new().stack_size(256 << 20).spawn(move || {
            WATCH.with(|watch| *watch.borrow_mut() = theirs);
            let _ = tell.send(own());
        }).map_err(|e| e.to_string())?;
        loop {
            match told.recv_timeout(Duration::from_millis(500)) {
                Ok(done) => return Ok(done),
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err("The page could not be drawn.".into()),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
            let mut w = state.lock().unwrap_or_else(|broken| broken.into_inner());
            if let Some((which, since)) = w.running && since.elapsed() > STUCK {
                w.running = None;
                w.never.insert(which);
                if w.said.insert("stuck".into()) { eprintln!("A script in a page ran too long and could not be stopped, so the page is shown without it."); }
                break;
            }
        }
    }
    Err("The scripts in the page could not be stopped.".into())
}

struct Guest {
    page: usize,
    /// Who it is in what is said about it: "Before".
    name: String,
    /// The clock of the page around it when this one began.
    began: f64,
    next: Cell<f64>,
    done: Cell<bool>,
    spent: Cell<Duration>,
    print: Cell<u64>,
    hold: Hold,
    step: Option<Persistent<Function<'static>>>,
    context: Context,
    runtime: Runtime,
}
impl Drop for Guest {
    // What is held for script has to go before the engine it is in.
    fn drop(&mut self) { self.step = None; }
}

#[derive(Default)]
pub struct Guests(RefCell<Vec<Rc<Guest>>>);

impl Guests {
    /// Runs what is written in the page inside a frame, up to its load event. Says whether there was anything.
    pub fn begin(&self, pages: &Shared, page: usize, name: &str, now: f64) -> bool {
        let Some((scripts, frames)) = pages.borrow_mut().with(page, |doc| { quiet(doc); (has_scripts(doc), frames(doc)) }) else { return false };
        // The page in it is another one now.
        self.0.borrow_mut().retain(|own| own.page != page);
        let mut any = scripts;
        if scripts {
            match self.open(pages, page, name, now) {
                Ok(guest) => { let guest = Rc::new(guest); self.0.borrow_mut().push(guest.clone()); guest.go(pages, "begin", 0.0); }
                Err(why) => say(format!("The scripts in {name} could not be run: {why}")),
            }
        }
        for id in if scripts { pages.borrow_mut().with(page, |doc| self::frames(doc)).unwrap_or_default() } else { frames } {
            let inner = pages.borrow_mut().frame(page, id);
            any |= self.begin(pages, inner, name, now);
        }
        any
    }

    fn open(&self, pages: &Shared, page: usize, name: &str, now: f64) -> Result<Guest, String> {
        let held: usize = self.0.borrow().iter().map(|own| own.runtime.memory_usage().malloc_size.max(0) as usize).sum();
        let runtime = Runtime::new().map_err(|e| e.to_string())?;
        runtime.set_max_stack_size(STACK);
        runtime.set_memory_limit(MEMORY.min(MEMORY_ALL.saturating_sub(held)).max(8 << 20));
        let hold = Hold { page, until: Rc::new(Cell::new(Instant::now() + ONCE)), why: Rc::default(), letters: Rc::default() };
        runtime.set_interrupt_handler(Some(Box::new({ let hold = hold.clone(); move || { if Instant::now() > hold.until.get() { hold.stop("ran too long"); } hold.why.get().is_some() } })));
        let context = Context::full(&runtime).map_err(|e| e.to_string())?;
        let print = pages.borrow_mut().with(page, |doc| self::print(&scripts_of(doc))).unwrap_or(0);
        let mut own = Guest { page, name: name.into(), began: now, next: Cell::new(f64::INFINITY), done: Cell::new(false), spent: Cell::default(), print: Cell::new(print), hold, step: None, context, runtime };
        if watch(|w| w.never.contains(&print)) { return Err("they cannot be stopped".into()); }
        let step = own.held(pages, || own.context.with(|c| -> Result<_, String> {
            let failed = |e: rquickjs::CaughtError| e.to_string();
            let offered = script::offer(&c, pages).map_err(|e| e.to_string())?;
            more(&c, &offered, pages).map_err(|e| e.to_string())?;
            // Neither is a name that script can reach: they are only handed to each other.
            c.globals().set("$", offered.clone()).map_err(|e| e.to_string())?;
            let inside: Object = c.eval(include_str!("dom.js")).catch(&c).map_err(failed)?;
            c.globals().remove("$").map_err(|e| e.to_string())?;
            let ours: Function = c.eval(include_str!("guest.js")).catch(&c).map_err(failed)?;
            let step: Function = ours.call((offered, inside, page as f64)).catch(&c).map_err(failed)?;
            Ok(Persistent::save(&c, step))
        }))?;
        own.step = Some(step);
        Ok(own)
    }

    /// When the first of them wants to go on, on the clock of the page around them.
    pub fn next(&self) -> f64 {
        self.0.borrow().iter().filter(|own| !own.done.get()).map(|own| own.began + own.next.get()).fold(f64::INFINITY, f64::min)
    }
    pub fn any(&self) -> bool { !self.0.borrow().is_empty() }

    /// Lets the one that is next go on.
    pub fn tick(&self, pages: &Shared) {
        let at = self.next();
        let own = self.0.borrow().iter().find(|own| !own.done.get() && own.began + own.next.get() <= at).cloned();
        if let Some(own) = own { own.go(pages, "tick", at - own.began); }
    }
}

impl Guest {
    /// Runs something with the page held to its own document, and against the clock.
    fn held<R>(&self, pages: &Shared, act: impl FnOnce() -> R) -> R {
        let (from, print) = (Instant::now(), self.print.get());
        let time = if watch(|w| w.slow.contains(&print)) { AGAIN } else { ONCE };
        self.hold.until.set(from + time);
        self.hold.why.set(None);
        watch(|w| w.running = Some((print, from)));
        let before = pages.borrow_mut().held.replace(self.hold.clone());
        let out = act();
        pages.borrow_mut().held = before;
        watch(|w| w.running = None);
        self.spent.set(self.spent.get() + from.elapsed());
        out
    }

    /// Goes on until there is nothing more to do at this time.
    fn go(&self, pages: &Shared, what: &str, now: f64) {
        let mut what = what;
        while !self.done.get() {
            // Each step is one script or one event, so that what goes wrong in one ends there.
            let more = self.held(pages, || {
                let next = self.context.with(|c| -> Result<f64, String> {
                    let Some(step) = self.step.clone() else { return Ok(-1.0) };
                    let next = step.restore(&c).and_then(|step| step.call::<_, f64>((what, now)));
                    next.catch(&c).map_err(|e| e.to_string())
                });
                // Promises. What goes wrong in one leaves the others. After a stop each is stopped as it starts, and one
                // that goes on by itself for all that is left where it is.
                let mut stopped = 0;
                while self.runtime.is_job_pending() && stopped < 20 {
                    let _ = self.context.with(|c| c.drain_jobs().map_err(drop));
                    if self.hold.why.get().is_some() { stopped += 1; }
                }
                next
            });
            what = "go on";
            if let Some(why) = self.hold.why.take() {
                watch(|w| w.slow.insert(self.print.get()));
                say(format!("A script in {} {why}, so it was stopped there.", self.name));
                if self.runtime.is_job_pending() || self.hold.letters.get() > LETTERS { self.done.set(true); }
            }
            if self.spent.get() > if watch(|w| w.slow.contains(&self.print.get())) { ALL / 3 } else { ALL } {
                say(format!("The scripts in {} ran too long in all, so they were stopped.", self.name));
                self.done.set(true);
            }
            match more {
                // -1: there is more to do now.
                Ok(next) if next >= 0.0 => { self.next.set(next); return; }
                Ok(_) => {}
                Err(why) => if std::env::var_os("DIFF_ANYTHING_DEBUG").is_some() { eprintln!("step: {why}") },
            }
        }
    }
}

/// What only a compared page's script is given.
fn more<'js>(c: &Ctx<'js>, out: &Object<'js>, pages: &Shared) -> rquickjs::Result<()> {
    for name in ["frame", "dots", "guest"] { out.remove(name)?; }
    // A script is run as a page's own: what it declares is there for the next one.
    out.set("run", Function::new(c.clone(), |c: Ctx<'js>, code: String, name: String| -> rquickjs::Result<()> {
        let mut how = EvalOptions::default();
        how.strict = false;
        how.filename = Some(name.replace('\0', ""));
        c.eval_with_options::<Value, _>(code, how).map(|_| ())
    })?)?;
    out.set("module", Function::new(c.clone(), |c: Ctx<'js>, code: String, name: String| -> rquickjs::Result<Value<'js>> {
        Ok(Module::evaluate(c, name.replace('\0', ""), code)?.into_value())
    })?)?;
    macro_rules! give {
        ($name:literal, |$p:ident $(, $arg:ident : $kind:ty)*| $body:expr) => {{
            let shared = pages.clone();
            out.set($name, Function::new(c.clone(), move |$($arg: $kind),*| { let mut $p = shared.borrow_mut(); if false $(|| !$arg.own(&mut $p))* { return Default::default(); } $(let $arg = $arg.plain();)* $body })?)?;
        }};
    }
    fn node(id: f64) -> NodeId { NodeId::from_u64(id as u64) }
    let found = |id: Option<NodeId>| Found(id.map_or(-1.0, |id| id.as_u64() as f64));
    out.set("part", Function::new(c.clone(), |c: Ctx<'js>, name: String| -> rquickjs::Result<Value<'js>> {
        c.eval(if name == "canvas" { include_str!("canvas.js") } else { include_str!("intl.js") })
    })?)?;
    // How long a line is, and the point that is so far along it.
    out.set("along", Function::new(c.clone(), |line: String, far: f64| along(&line, far))?)?;
    give!("selector", |p, selector: String| { let at = p.looking; p.with(at, |d| d.matches_selector(d.root_node().id, &selector).is_ok()).unwrap_or(false) });
    give!("byId", |p, at: At, name: String| p.with(at, |d| found(d.get_element_by_id(&name))).unwrap_or_default());
    give!("comment", |p, at: At, words: String| if p.may_make(at, 1) { p.with(at, |d| found(Some(d.mutate().create_comment_node(&words)))).unwrap_or_default() } else { Found::default() });
    give!("content", |p, at: At, id: Id| if p.may_write(at, node(id), false) { p.with(at, |d| found(Some(d.mutate().template_contents(node(id))))).unwrap_or_default() } else { Found::default() });
    give!("scrolled", |p, at: At, id: Id| p.with(at, |d| d.get_node(node(id)).filter(|n| n.is_element()).map(|n| vec![n.scroll_offset().x, n.scroll_offset().y])).flatten().unwrap_or_else(|| vec![0.0, 0.0]));
    give!("scroll", |p, at: At, id: Id, x: f64, y: f64| {
        if x.is_finite() && y.is_finite() && p.may_write(at, node(id), false) {
            p.settle();
            p.with(at, |d| if d.get_node(node(id)).is_some_and(|n| n.has_boxes()) { d.scroll_to(node(id), x, y, blitz_dom::ScrollBehavior::Instant) });
        }
    });
    // A field holds what it shows apart from what is written in the page. The engine makes that when it is laid out.
    give!("setWords", |p, at: At, id: Id, value: String| if p.may_write(at, node(id), false) {
        p.settle();
        p.change_in(at, node(id), |d| d.mutate().set_attribute(node(id), crate::dom::html_name("value"), &value));
        p.words.insert((at, node(id)), value);
    });
    give!("check", |p, at: At, id: Id, on: bool| if p.may_write(at, node(id), false) {
        p.change_in(at, node(id), |d| {
            let mut change = d.mutate();
            change.set_attribute(node(id), crate::dom::html_name("checked"), if on { "true" } else { "false" });
            if !on { change.clear_attribute(node(id), crate::dom::html_name("checked")); }
        });
    });
    give!("draw", |p, at: At, id: Id, svg: String| if p.may_write(at, node(id), false) { p.draw_canvas(at, node(id), svg); });
    let name = RefCell::new(HashSet::new());
    // Says what this cannot do, or what went wrong, once.
    out.set("tell", Function::new(c.clone(), move |words: String| {
        let words: String = words.chars().map(|c| if c.is_control() { ' ' } else { c }).take(200).collect();
        if name.borrow().len() < 20 && name.borrow_mut().insert(words.clone()) { say(words); }
    })?)?;
    Ok(())
}

fn along(line: &str, far: f64) -> Vec<f64> {
    use kurbo::{ParamCurve, ParamCurveArclen};
    let Ok(line) = kurbo::BezPath::from_svg(line) else { return vec![] };
    let (mut whole, mut at) = (0.0, None);
    for part in line.segments().take(100_000) {
        let long = part.arclen(0.01);
        if at.is_none() && long > 0.0 && far <= whole + long { at = Some(part.eval(part.inv_arclen((far - whole).clamp(0.0, long), 0.01))); }
        whole += long;
    }
    let at = at.or_else(|| line.segments().last().map(|part| part.end())).unwrap_or_default();
    vec![whole, at.x, at.y]
}

// ---- what is in a page before anything runs ----

fn tag(doc: &BaseDocument, id: NodeId) -> Option<&str> { Some(&*doc.get_node(id)?.element_data()?.name.local) }
fn all<'a>(doc: &'a BaseDocument) -> impl Iterator<Item = (NodeId, &'a str)> { within(doc, doc.root_node().id).filter_map(|(id, _)| Some((id, tag(doc, id)?))) }

/// Whether a page has anything to run: a script, or an attribute such as `onload`.
fn has_scripts(doc: &BaseDocument) -> bool {
    all(doc).any(|(id, name)| {
        let attrs = doc.get_node(id).and_then(|n| n.attrs()).unwrap_or(&[]);
        if name == "script" { return attrs.iter().find(|a| &*a.name.local == "type").is_none_or(|a| runs(&a.value)); }
        attrs.iter().any(|a| matches!(&*a.name.local, "onload" | "onerror" | "ontoggle" | "onresize" | "onfocus" | "onpageshow" | "onanimationend" | "onanimationstart" | "ontransitionend"))
    })
}
fn runs(kind: &str) -> bool {
    let kind = kind.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    kind.is_empty() || kind == "module" || kind.strip_prefix("text/").or(kind.strip_prefix("application/")).is_some_and(|k| matches!(k, "javascript" | "ecmascript" | "x-javascript" | "x-ecmascript" | "jscript"))
}
fn scripts_of(doc: &BaseDocument) -> String {
    all(doc).filter(|(_, name)| *name == "script").map(|(id, _)| crate::dom::text_of(doc, id)).collect()
}
fn frames(doc: &BaseDocument) -> Vec<NodeId> {
    let mut out: Vec<_> = all(doc).filter(|(id, name)| *name == "iframe" && doc.get_node(*id).and_then(|n| n.attrs()).is_some_and(|all| all.iter().any(|a| &*a.name.local == "srcdoc"))).map(|(id, _)| id).collect();
    out.sort_by_key(|id| id.as_u64());
    out
}
/// A browser that runs scripts does not show what a page holds for one that does not.
fn quiet(doc: &mut BaseDocument) {
    let found: Vec<NodeId> = all(doc).filter(|(_, name)| *name == "noscript").map(|(id, _)| id).collect();
    for id in found {
        let Some(html) = doc.get_node(id).map(|n| n.outer_html()) else { continue };
        let inside = html.split_once('>').and_then(|(_, rest)| rest.rsplit_once("</")).map(|(inside, _)| inside.to_string()).unwrap_or_default();
        let old = doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default();
        let words = doc.create_text_node(&inside);
        let mut change = doc.mutate();
        for child in old { change.remove_node(child); }
        change.append_children(id, &[words]);
        change.set_attribute(id, crate::dom::html_name("style"), "display:none!important");
    }
}
