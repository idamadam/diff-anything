//! The documents a page is made of (the page, and one in each of its iframes), and what script can ask of them.
//! Every function here is one the page's DOM in `dom.js` calls.
use std::collections::HashMap;
use std::sync::Arc;

use blitz_dom::node::{ImageData, NodeData, SpecialElementData};
use blitz_dom::{
    Attribute, BaseDocument, DocumentConfig, LocalName, Namespace, Node, NodeId, QualName, ns,
};
use blitz_html::HtmlDocument;
use blitz_traits::net::NetProvider;
use blitz_traits::shell::{ColorScheme, Viewport};
use crate::fit::{self, FIT, Fits, Fix};
use kurbo::{Affine, Point, Rect};

pub const DENSITY: f32 = 2.0;
/// Put on the parts of a drawing that have no id, so that a drawn shape can be traced to its element. Script never sees it.
const MARK: &str = "da--";
/// What a style sheet can say about a part of a drawing. The drawing is handed to its renderer without the page's
/// style sheets, so these are written on each part first.
const PAINT: &[&str] = &[
    "fill", "fill-opacity", "fill-rule", "stroke", "stroke-width", "stroke-opacity", "stroke-dasharray",
    "stroke-dashoffset", "stroke-linecap", "stroke-linejoin", "opacity", "display", "visibility", "font-family", "font-size",
    "font-weight", "font-style", "letter-spacing", "text-anchor", "dominant-baseline", "clip-path", "mix-blend-mode",
    "clip-rule", "mask-type", "stop-color", "stop-opacity", "flood-color", "flood-opacity", "stroke-miterlimit", "paint-order",
    "word-spacing", "font-variant-caps", "font-stretch", "text-decoration-line", "filter",
];

/// Those of them that a part takes from what it is in.
const INHERITED: &[&str] = &[
    "fill", "fill-opacity", "fill-rule", "stroke", "stroke-width", "stroke-opacity", "stroke-dasharray", "stroke-dashoffset", "stroke-linecap",
    "stroke-linejoin", "visibility", "font-family", "font-size", "font-weight", "font-style", "letter-spacing", "text-anchor", "clip-rule",
    "stroke-miterlimit", "paint-order", "word-spacing", "font-variant-caps", "font-stretch",
];

/// What an iframe held, as a drawing.
struct Drawn(anyrender::Scene);
impl blitz_dom::Widget for Drawn {
    fn paint(&mut self, _: &mut dyn anyrender::RenderContext, _: &blitz_dom::node::ComputedStyles, _: u32, _: u32, _: f64) -> anyrender::Scene {
        self.0.clone()
    }
}

/// What script drew on a canvas, as big as the canvas is shown.
struct Inked(Arc<usvg::Tree>);
impl blitz_dom::Widget for Inked {
    fn paint(&mut self, _: &mut dyn anyrender::RenderContext, _: &blitz_dom::node::ComputedStyles, width: u32, height: u32, _: f64) -> anyrender::Scene {
        let (mut scene, size) = (anyrender::Scene::new(), self.0.size());
        anyrender::PaintScene::push_clip_layer(&mut scene, peniko::Fill::NonZero, Affine::IDENTITY, &Rect::new(0.0, 0.0, width as f64, height as f64));
        anyrender_svg::render_svg_tree(&mut scene, &self.0, Affine::scale_non_uniform((width as f32 / size.width()) as f64, (height as f32 / size.height()) as f64));
        anyrender::PaintScene::pop_layer(&mut scene);
        scene
    }
}

#[derive(Clone, Copy)]
struct Place {
    parent: usize,
    node: NodeId,
}

#[path = "effects.rs"]
pub mod effects;

pub struct Pages {
    fonts: blitz_dom::FontContext,
    main: HtmlDocument,
    frames: Vec<Place>,
    dirty: bool,
    dressed: bool,
    /// Where only something that script laid over a page has changed since the last layout: those, by page. Nothing else is moved by it.
    over: Option<Vec<(usize, NodeId)>>,
    /// What was written on a drawing and its parts had there before.
    undressed: HashMap<(usize, NodeId), Vec<(&'static str, Option<String>)>>,
    /// What stands in for the parts of CSS that the engine leaves out, for each page.
    fits: HashMap<usize, Fits>,
    /// What of each page is somewhere else for as long as it is laid out.
    pub folds: HashMap<usize, crate::shadow::Folds>,
    /// Set while a compared page's own script runs: the one page it may name. And the page it named last.
    pub held: Option<crate::guest::Hold>,
    pub looking: usize,
    canvases: HashMap<(usize, NodeId), String>,
    /// What script wrote in a field of more than one line, which leaves what is in the page as it was.
    pub words: HashMap<(usize, NodeId), String>,
    /// The checkboxes that are neither on nor off.
    pub some: std::collections::HashSet<(usize, NodeId)>,
    /// What is drawn over the controls, for the picture.
    pub laid: Vec<(usize, NodeId, Box<dyn blitz_dom::Widget>)>,
    pub width: u32,
    pub height: u32,
    /// Whether anything on the page may move by itself.
    pub moves: bool,
    /// Tells script what it may still go by.
    pub marks: crate::marks::Marks,
    /// Which document each frame held when it was last laid out, and how big it was.
    shown: Vec<(usize, (f32, f32))>,
    /// How each element's words are shown, for as long as the page is as it is.
    pub read: crate::reads::Known,
}

pub fn html_name(name: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(name))
}

impl Pages {
    /// `meanwhile`: what else there is to do while others look for the fonts and what is on the web.
    pub fn new<R>(html: &str, net: Arc<dyn NetProvider>, width: u32, height: u32, meanwhile: impl FnOnce() -> R) -> (Self, R) {
        fit::allow();
        let look = crate::times::span("fonts, and what is on the web");
        let (fonts, done) = std::thread::scope(|s| {
            s.spawn(|| crate::web::prepare(html));
            let fonts = s.spawn(|| crate::fonts::context(html));
            let done = meanwhile();
            (fonts.join().expect("the fonts"), done)
        });
        drop(look);
        let _span = crate::times::span("read the html");
        let mut main = HtmlDocument::from_html(
            html,
            DocumentConfig {
                viewport: Some(viewport(width, height)),
                base_url: Some("file:///".into()),
                net_provider: Some(net),
                html_parser_provider: Some(Arc::new(crate::fonts::Provider(fonts.clone()))),
                font_ctx: Some(fonts.clone()),
                ua_stylesheets: crate::fonts::sheets(),
                ..Default::default()
            },
        );
        crate::controls::group(&mut main);
        (Self { fonts, main, frames: vec![], dirty: true, over: None, dressed: false, fits: HashMap::new(), folds: HashMap::new(), undressed: HashMap::new(), held: None, looking: 0, canvases: HashMap::new(), words: HashMap::new(), some: Default::default(), laid: vec![], width, height, moves: html.contains("@keyframes"), marks: Default::default(), shown: vec![], read: Default::default() }, done)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.main.set_viewport(viewport(width, height));
        self.touched(0);
    }

    /// The handle for the document inside an iframe.
    pub fn frame(&mut self, parent: usize, node: NodeId) -> usize {
        if let Some(at) = self.frames.iter().position(|f| f.parent == parent && f.node == node) {
            return at + 1;
        }
        self.frames.push(Place { parent, node });
        self.frames.len()
    }

    fn chain(&self, mut page: usize) -> Vec<NodeId> {
        let mut out = vec![];
        while page > 0 {
            let place = &self.frames[page - 1];
            out.push(place.node);
            page = place.parent;
        }
        out.reverse();
        out
    }

    pub fn with<R>(&mut self, page: usize, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        fn down<R>(doc: &mut BaseDocument, chain: &[NodeId], act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
            let Some((first, rest)) = chain.split_first() else { return Some(act(doc)) };
            let inner = doc.subdoc_mut(*first)?;
            down(&mut inner.inner_mut(), rest, act)
        }
        let chain = self.chain(page);
        down(&mut self.main, &chain, act)
    }

    /// The layout is worked out again when next asked for.
    fn redo(&mut self) { self.dirty = true; self.over = None; self.marks.due(true); }
    /// The same, for something on this page that script can see.
    fn touched(&mut self, page: usize) { self.redo(); self.moved(page); }
    pub fn moved(&mut self, page: usize) { self.marks.moved(page); self.read.forget(page); }

    /// A frame's page is another one where it was given other words or another size.
    fn compare(&mut self) {
        for page in 1..=self.frames.len() {
            let now = self.with(page, |doc| (doc.id(), doc.viewport().logical_size())).unwrap_or_default();
            if self.shown.get(page - 1) == Some(&now) { continue; }
            if self.shown.len() < page { self.shown.resize(page, Default::default()); }
            self.shown[page - 1] = now;
            self.moved(page);
        }
    }

    /// Something was changed: the layout is worked out again when next asked for.
    pub fn change<R>(&mut self, page: usize, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        self.undress();
        self.unfold(page);
        self.touched(page);
        if let Some(own) = self.fits.get_mut(&page) {
            own.stale = true;
        }
        self.with(page, act)
    }

    /// The same, where all that changes is one node and what is in it.
    pub fn change_in<R>(&mut self, page: usize, id: NodeId, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        self.change_at(page, id, None, act)
    }

    /// The same, for a node that is put into another.
    pub fn change_at<R>(&mut self, page: usize, id: NodeId, up: Option<NodeId>, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        self.undress();
        self.unfold(page);
        let over = if self.dirty && self.over.is_none() { None } else { self.laid_over(page, id, up) };
        match over {
            Some(over) => {
                self.dirty = true;
                self.marks.due(true);
                self.over.get_or_insert_default().extend(over.map(|own| (page, own)));
                self.moved(page);
            }
            None => self.touched(page),
        }
        self.fits.entry(page).or_default().touched.push(id);
        self.with(page, act)
    }

    /// The thing laid over the page that a change to this node stays in. None inside for a node that is not on the page at all
    /// yet, and none at all where the change may move anything else.
    fn laid_over(&mut self, page: usize, id: NodeId, up: Option<NodeId>) -> Option<Option<NodeId>> {
        let fits = self.fits.remove(&page).unwrap_or_default();
        // A style sheet may go by what is inside a thing.
        let minds = fits.minds();
        let found = self.with(page, |doc| {
            if minds { return None; }
            let loose = |id: NodeId| doc.get_node(id).is_some_and(|n| !n.flags.is_in_document());
            if up.is_none_or(loose) && loose(id) { return Some(None); }
            let from = match up { Some(up) => if loose(id) { up } else { return None }, None => doc.get_node(id)?.parent? };
            // A style sheet in it is one for the whole page.
            let mut stack = vec![id];
            while let Some(at) = stack.pop() {
                let node = doc.get_node(at)?;
                if node.element_data().is_some_and(|e| matches!(&*e.name.local, "style" | "link" | "iframe")) { return None; }
                stack.extend(node.children.iter().copied());
            }
            fits.over(doc, from).map(Some)
        }).flatten();
        self.fits.insert(page, fits);
        found
    }

    /// Lays out what this node goes by, if anything of that has changed. `whole`: also how far what is in it reaches.
    pub fn settle_for(&mut self, page: usize, id: NodeId, whole: bool) {
        if !self.dirty { return; }
        let Some(over) = self.over.clone() else { return self.settle() };
        let made = self.fits.remove(&page).unwrap_or_default();
        let apart = self.with(page, |doc| {
            let up = |from: NodeId| std::iter::successors(Some(from), |id| doc.get_node(*id).and_then(|n| n.parent));
            doc.get_node(id).is_some_and(|n| n.flags.is_in_document()) && !up(id).any(|id| made.made.contains(&id))
                && !(whole && over.iter().any(|(at, own)| *at == page && up(*own).any(|own| own == id)))
        }).unwrap_or(false);
        self.fits.insert(page, made);
        if !apart { self.settle(); }
    }

    /// Takes a node out of its place. If script had laid it over the page, nothing else is any different.
    pub fn lift(&mut self, page: usize, id: NodeId) {
        let fits = self.fits.remove(&page).unwrap_or_default();
        let over = !self.dirty && self.with(page, |doc| fits.over(doc, id).is_some()).unwrap_or(false);
        self.fits.insert(page, fits);
        if over { self.change_in(page, id, |doc| doc.mutate().remove_node(id)) } else { self.change(page, |doc| doc.mutate().remove_node(id)) };
    }

    /// Takes what was moved for the layout back to where the page has it.
    pub fn unfold(&mut self, page: usize) {
        if !self.folds.get(&page).is_some_and(|own| own.any()) { return }
        let mut own = self.folds.remove(&page).unwrap_or_default();
        self.with(page, |doc| own.unfold(doc));
        self.fits.entry(page).or_default().stale = true;
        self.redo();
    }

    /// Puts what is in shadow roots on the page.
    fn fold(&mut self, page: usize) {
        if self.folds.get(&page).is_some_and(|own| own.any()) { return }
        let mut own = crate::shadow::Folds::default();
        let mut first = true;
        while self.with(page, |doc| own.fold(doc, first)) == Some(true) { self.lay(); first = false; }
        if own.any() { self.fits.entry(page).or_default().stale = true; self.folds.insert(page, own); }
    }

    /// What stands for a node in the layout.
    fn stand(&self, page: usize, id: NodeId) -> NodeId { self.folds.get(&page).map_or(id, |own| own.stand(id)) }

    /// Script made this node.
    pub fn made(&mut self, page: usize, id: NodeId) {
        self.fits.entry(page).or_default().made.insert(id);
    }

    /// Whether everything a node was last placed in is still there. One that a script took off the page before that went
    /// for good has no place any more, and the engine would look for one.
    pub fn placed(&mut self, page: usize, id: NodeId) -> bool {
        self.with(page, |doc| placed(doc, id)).unwrap_or(false)
    }

    fn lay(&mut self) { let _span = crate::times::span("layout: engine"); self.main.resolve_at_frame_time() }

    pub fn settle(&mut self) {
        if self.dirty {
            let _span = crate::times::span("layout: ours");
            crate::times::laid();
            for page in 0..=self.frames.len() { self.with(page, crate::shadow::quiet); }
            self.lay();
            // A frame takes its size from its element, and what it holds can only be laid out after that.
            for page in 0..=self.frames.len() {
                self.fold(page);
                self.fit(page);
            }
            for page in 0..=self.frames.len() { self.with(page, fit::even); }
            (self.dirty, self.over) = (false, None);
            self.marks.due(false);
            self.compare();
        }
    }

    /// Moves the clock of what moves by itself on to when Chrome takes the picture.
    pub fn pass(&mut self, time: std::time::Duration) {
        let from = self.main.time_origin().since_origin();
        self.main.set_frame_time(blitz_traits::time::Timestamp::from_duration(from + time));
        self.marks.all_moved();
        self.read.clear();
        self.redo();
        for own in self.fits.values_mut() { own.stale = true; }
    }

    fn fit(&mut self, page: usize) {
        let mut own = self.fits.remove(&page).unwrap_or_default();
        let (moved, fresh) = self.with(page, |doc| own.moved(doc)).unwrap_or_default();
        if moved {
            if self.with(page, |doc| own.clear(doc)) == Some(true) || fresh {
                self.lay();
            }
            const LAST: usize = 10;
            // A container may be in another, and what is asked of it may make it bigger or smaller.
            for _ in 0..if own.containers.asked() && own.work.within.is_none() { 8 } else { 0 } {
                let more = self.with(page, |doc| { let all = own.containers.answer(doc, &own.fixes); let any = !all.is_empty(); own.put(doc, all); any });
                if more != Some(true) { break }
                self.lay();
            }
            let all = own.work.within.is_none();
            if all && self.with(page, |doc| { let all = crate::letters::take(doc, &own.work.names); let any = !all.is_empty(); own.put(doc, all); any }) == Some(true) { self.lay(); }
            if all { self.strip(page, &mut own, crate::strips::lay); }
            if self.with(page, |doc| crate::missing::any(doc, &own)) == Some(true) { crate::missing::lay(&mut own, &mut |act| { self.with(page, |doc| act(doc)); self.lay(); }); }
            if self.with(page, |doc| { let all = fit::tables(doc, &own.work); let any = !all.is_empty(); own.put(doc, all); any }) == Some(true) { self.lay(); }
            type Find = fn(&BaseDocument, &mut fit::Work, &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix>;
            for (step, find) in [crate::boxes::shape as Find, crate::controls::fill, crate::controls::settle, crate::ruby::shape, crate::ruby::space, fit::from_style, fit::columns, fit::snug, fit::level, fit::from_lines, crate::boxes::seat].into_iter().enumerate() {
                loop {
                    let changed = self.with(page, |doc| {
                        let all = find(doc, &mut own.work, &own.fixes);
                        let any = !all.is_empty();
                        own.put(doc, all);
                        any
                    });
                    if changed == Some(true) {
                        self.lay();
                    }
                    // A table in a table is as wide as the room it gets there.
                    if if step == LAST { own.work.boxes.done() } else { own.work.shared() } { break }
                }
                if step == 6 {
                    let subs = self.with(page, |doc| crate::grids::subs(doc)).unwrap_or_default();
                    if !subs.is_empty() { crate::grids::line_up(subs, &mut own, &mut |act| { self.with(page, |doc| act(doc)); self.lay(); }); }
                }
                if step == 9 { self.with(page, fit::even); }
                if step == 5 {
                    self.with(page, |doc| fit::widest(doc, &mut own.work, &own.fixes));
                }
            }
            // The engine takes it that lines beside a float stay as they are where only what is above them grew.
            if all && self.with(page, |doc| { let any = crate::letters::any(doc); if any { doc.set_incremental_layout(false); } any }) == Some(true) {
                self.lay();
                self.with(page, |doc| doc.set_incremental_layout(true));
            }
            if all && !own.folds.is_empty() { self.strip(page, &mut own, crate::strips::cut); }
        }
        self.fits.insert(page, own);
    }

    fn strip(&mut self, page: usize, own: &mut Fits, act: fn(&BaseDocument, &mut crate::strips::Folds) -> HashMap<NodeId, Fix>) {
        if self.with(page, |doc| { let all = act(doc, &mut own.folds); let any = !all.is_empty(); own.put(doc, all); any }) == Some(true) { self.lay(); }
    }

    /// What is drawn for the pictures on a page that could not be loaded.
    pub fn missing(&self, page: usize) -> HashMap<NodeId, crate::missing::Shown> { self.fits.get(&page).map(|own| own.missing.clone()).unwrap_or_default() }

    /// The columns on a page that words are split between.
    fn folds(&self, page: usize) -> crate::strips::Folds { self.fits.get(&page).map(|own| own.folds.clone()).unwrap_or_default() }

    pub fn named(&self, page: usize) -> Vec<String> { self.fits.get(&page).map(|own| own.work.names.clone()).unwrap_or_default() }

    fn fix(&self, page: usize, id: NodeId) -> Option<&Fix> {
        self.fits.get(&page).and_then(|own| own.fixes.get(&id))
    }

    fn undress(&mut self) {
        if !self.dressed {
            return;
        }
        self.dressed = false;
        for ((page, node), all) in std::mem::take(&mut self.undressed) {
            self.with(page, |doc| {
                if doc.get_node(node).is_some() {
                    let mut change = doc.mutate();
                    for (name, own) in all {
                        match own {
                            Some(own) => change.set_attribute(node, html_name(name), &own),
                            None => change.clear_attribute(node, html_name(name)),
                        }
                    }
                }
            });
        }
    }

    /// Writes the page's styles on every part of every drawing, and lays out once more.
    pub fn dress(&mut self) {
        self.settle();
        if self.dressed {
            return;
        }
        self.dressed = true;
        let mut wrote = false;
        for page in 0..=self.frames.len() {
            let kept = self.with(page, |doc| {
                let mut todo = vec![];
                let roots: Vec<NodeId> = find(doc, None, "svg", usize::MAX);
                for root in roots {
                    if doc.get_node(root).and_then(|n| n.parent).and_then(|p| doc.get_node(p)).is_some_and(is_svg) {
                        continue;
                    }
                    // A drawing is laid out in the box the page gave it, whatever size it asks for itself.
                    if let Some(node) = doc.get_node(root).filter(|n| n.has_boxes()) {
                        let layout = node.unrounded_layout();
                        let whole = value_of(doc, root, "box-sizing") == "border-box";
                        let edge = |a: f32, b: f32, c: f32, d: f32| if whole { 0.0 } else { a + b + c + d };
                        let wide = layout.size.width - edge(layout.border.left, layout.border.right, layout.padding.left, layout.padding.right);
                        let tall = layout.size.height - edge(layout.border.top, layout.border.bottom, layout.padding.top, layout.padding.bottom);
                        if wide > 0.0 && tall > 0.0 {
                            let own = |name: &str| node.attr(LocalName::from(name)).map(str::to_string);
                            todo.push((root, vec![("width", own("width"), wide.to_string()), ("height", own("height"), tall.to_string())], None));
                        }
                    }
                    let mut stack = doc.get_node(root).map(|n| n.children.to_vec()).unwrap_or_default();
                    while let Some(id) = stack.pop() {
                        let Some(node) = doc.get_node(id) else { continue };
                        stack.extend(node.children.iter().copied());
                        if !node.is_element() {
                            continue;
                        }
                        let own = node.attr(LocalName::from("style")).map(str::to_string);
                        let mut style = own.clone().unwrap_or_default();
                        if !style.is_empty() && !style.trim_end().ends_with(';') {
                            style.push(';');
                        }
                        // What is drawn where it is used takes what it does not say itself from there.
                        let up = node.parent.filter(|_| node.is_shared());
                        if node.element_data().is_some_and(|e| &*e.name.local == "use") { style.push_str(&format!("color:{};", web_colour(&value_of(doc, id, "color")))); }
                        for name in PAINT {
                            let value = value_of(doc, id, name);
                            if INHERITED.contains(name) && up.is_some_and(|up| value_of(doc, up, name) == value) { continue }
                            if up.is_some() && node.attr(LocalName::from(*name)).is_some_and(|v| v.trim().eq_ignore_ascii_case("currentcolor")) { continue }
                            // `auto`, or no filter, may only mean that the engine does not read this from an attribute.
                            if !value.is_empty() && value != "auto" && !(*name == "filter" && value == "none") {
                                style.push_str(&format!("{name}:{};", if *name == "filter" { hexed(&nearby(&value)) } else { web_colour(&nearby(&value)) }));
                            }
                        }
                        let mark = node.attr(LocalName::from("id")).is_none().then(|| format!("{MARK}{}", id.as_u64()));
todo.push((id, vec![("style", own, style)], mark));
                    }
                }
                let mut change = doc.mutate();
                let mut kept = vec![];
                for (id, all, mark) in todo {
                    for (name, _, value) in &all {
                        change.set_attribute(id, html_name(name), value);
                    }
                    if let Some(mark) = mark {
                        change.set_attribute(id, html_name("id"), &mark);
                    }
                    kept.push((id, all.into_iter().map(|(name, own, _)| (name, own)).collect::<Vec<_>>()));
                }
                kept
            });
            for (id, own) in kept.unwrap_or_default() {
                self.undressed.insert((page, id), own);
                wrote = true;
            }
        }
        if wrote {
            self.redo();
            self.settle();
            self.turn();
        }
    }

    /// Writes what the page's styles turn, scale or move in a drawing. This may go by the size of the part, so it comes last.
    fn turn(&mut self) {
        let mut parts: Vec<(usize, NodeId)> = self.undressed.keys().copied().collect();
        parts.sort_by_key(|(page, id)| (*page, id.as_u64()));
        let mut all = vec![];
        for (page, id) in parts {
            if let Some(turn) = self.with(page, |doc| crate::drawing::turn_of(doc, id)).flatten() {
                all.push((page, id, turn));
            }
        }
        for (page, id, turn) in &all {
            let own = self.with(*page, |doc| {
                let own = doc.get_node(*id).and_then(|n| n.attr(LocalName::from("transform"))).map(str::to_string);
                doc.mutate().set_attribute(*id, html_name("transform"), turn);
                own
            });
            self.undressed.entry((*page, *id)).or_default().push(("transform", own.flatten()));
        }
        if !all.is_empty() {
            self.redo();
            self.settle();
        }
    }

    pub fn attribute(&mut self, page: usize, id: NodeId, name: &str) -> Option<String> {
        if let Some((_, own)) = self.undressed.get(&(page, id)).and_then(|all| all.iter().find(|(known, _)| *known == name)) {
            return own.clone();
        }
        self.with(page, |doc| {
            let found = doc.get_node(id)?.attrs()?.iter().find(|a| qualified(&a.name) == name).map(|a| a.value.to_string())?;
            ((name != "id" || !found.starts_with(MARK)) && name != FIT && !crate::shadow::ours(name)).then_some(found)
        })?
    }

    pub fn attribute_names(&mut self, page: usize, id: NodeId) -> Vec<String> {
        let ours: Vec<&str> = self.undressed.get(&(page, id)).into_iter().flatten().filter(|(_, own)| own.is_none()).map(|(name, _)| *name).collect();
        self.with(page, |doc| {
            let attrs = doc.get_node(id).and_then(|n| n.attrs()).unwrap_or(&[]);
            attrs.iter().filter(|a| &*a.name.local != FIT && !crate::shadow::ours(&a.name.local) && !(&*a.name.local == "id" && a.value.starts_with(MARK)) && !ours.contains(&&*a.name.local)).map(|a| qualified(&a.name)).collect()
        })
        .unwrap_or_default()
    }

    /// An element as a browser writes it, without what was put on it here.
    pub fn markup(&mut self, page: usize, id: NodeId) -> String {
        self.unfold(page);
        const EMPTY: [&str; 18] = ["area", "base", "basefont", "bgsound", "br", "col", "embed", "frame", "hr", "img", "input", "keygen", "link", "meta", "param", "source", "track", "wbr"];
        const RAW: [&str; 7] = ["style", "script", "xmp", "iframe", "noembed", "noframes", "plaintext"];
        fn write(doc: &BaseDocument, node: &Node, raw: bool, own: &dyn Fn(NodeId, &str) -> Option<Option<String>>, out: &mut String) {
            match &node.data {
                NodeData::Text(text) if raw => out.push_str(&crate::letters::said(doc, node.id, &text.content)),
                NodeData::Text(text) => out.push_str(&escaped(&crate::letters::said(doc, node.id, &text.content), false)),
                NodeData::Comment { contents } => { out.push_str("<!--"); out.push_str(contents); out.push_str("-->"); }
                _ => {
                    let Some(element) = node.element_data() else { return };
                    let (tag, html) = (&*element.name.local, element.name.ns == ns!(html));
                    out.push('<'); out.push_str(tag);
                    for one in node.attrs().unwrap_or(&[]) {
                        let name = qualified(&one.name);
                        if name == FIT || (name == "id" && one.value.starts_with(MARK)) { continue; }
                        let value = match own(node.id, &name) { Some(None) => continue, Some(Some(own)) => own, None => one.value.to_string() };
                        out.push_str(&format!(" {name}=\"{}\"", escaped(&value, true)));
                    }
                    out.push('>');
                    if html && EMPTY.contains(&tag) { return; }
                    for child in &node.children { if let Some(child) = doc.get_node(*child) { write(doc, child, html && RAW.contains(&tag), own, out); } }
                    out.push_str(&format!("</{tag}>"));
                }
            }
        }
        let undressed = std::mem::take(&mut self.undressed);
        let own = |id: NodeId, name: &str| undressed.get(&(page, id)).and_then(|all| all.iter().find(|(known, _)| *known == name)).map(|(_, own)| own.clone());
        let out = self.with(page, |doc| { let mut out = String::new(); if let Some(node) = doc.get_node(id) { write(doc, node, false, &own, &mut out); } out }).unwrap_or_default();
        self.undressed = undressed;
        out
    }

    /// Where everything on the page is, in eighths, to tell whether a window of another size moves anything. The body itself
    /// is always as wide as the window. So is the line of words under the picture, and that is seen in nothing but where
    /// its words are: they start at the left, and one that breaks elsewhere is taller.
    pub fn places(&mut self) -> Vec<[i64; 4]> {
        self.settle();
        let all = self.with(0, |doc| find(doc, None, "body *", usize::MAX).into_iter().map(|id| {
            let line = doc.get_node(id).is_some_and(|n| n.element_data().is_some_and(|e| &*e.name.local == "p") && !n.children.iter().any(|c| doc.get_node(*c).is_some_and(|c| c.is_element())));
            (id, line)
        }).collect::<Vec<_>>()).unwrap_or_default();
        all.into_iter().map(|(id, line)| {
            let boxes = self.boxes(0, id);
            let seen: Vec<_> = boxes.chunks_exact(4).filter(|b| b[2] != 0.0 || b[3] != 0.0).collect();
            let all = if seen.is_empty() { boxes.chunks_exact(4).take(1).collect() } else { seen };
            let side = |at: usize, wide: bool, most: bool| all.iter().map(|b| b[at] + if wide { b[at + 2] } else { 0.0 }).reduce(if most { f64::max } else { f64::min }).unwrap_or(0.0);
            let (left, top, right, bottom) = (side(0, false, false), side(1, false, false), side(0, true, true), side(1, true, true));
            [left, top, if line { 0.0 } else { right - left }, bottom - top].map(|n| (n * 8.0).round() as i64)
        }).collect()
    }

    pub fn style(&mut self, page: usize, id: NodeId, name: &str, pseudo: &str) -> String {
        self.settle_for(page, id, false);
        let id = self.stand(page, id);
        if !self.placed(page, id) { return String::new(); }
        if let Some(fix) = self.fix(page, id) {
            // What a counter came to is not what the page says.
            let counts = fix.said.get(&format!("::{pseudo}"));
            if name == "content" && let Some(said) = counts { return said.clone(); }
            let ours = counts.is_none() && match pseudo { "before" => !fix.before.is_empty(), "after" => !fix.after.is_empty(), _ => false };
            if ours {
                return if name == "content" { "none".into() } else { String::new() };
            }
            if pseudo.is_empty() && let Some(said) = fix.said.get(name) {
                return said.clone();
            }
        }
        if pseudo.is_empty() && matches!(name, "width" | "height") {
            let part = self.part(page, id);
            if let Some(part) = part {
                return format!("{}px", if name == "width" { part.width() } else { part.height() } as f32);
            }
        }
        let nudge = self.nudge(page, id);
        // What was written on a drawing's parts is what they came to, so it reads the same either way.
        self.with(page, |doc| {
            let id = match pseudo {
                "before" | "after" => {
                    let node = doc.get_node(id)?;
                    let made = if pseudo == "before" { node.before() } else { node.after() };
                    match made {
                        Some(made) => made,
                        None => return Some(if name == "content" { "none".into() } else { String::new() }),
                    }
                }
                _ => id,
            };
            let value = value_of(doc, id, name);
            Some(match name {
                "width" | "height" if nudge != [0.0; 4] && value_of(doc, id, "box-sizing") == "border-box" && let Some(own) = value.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()) =>
                    format!("{}px", (own + if name == "width" { nudge[2] - nudge[0] } else { nudge[3] - nudge[1] }) as f32),
                "font-family" => quoted(&value),
                // The engine doesn't put it together where there are more pictures than sizes for them.
                "background" if value.is_empty() => ["color", "image", "repeat", "attachment", "position", "size", "origin", "clip"].map(|part| value_of(doc, id, &format!("background-{part}"))).join(" "),
                "text-align" => value.replace("-moz-", "-webkit-"),
                "margin" | "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => value.split(' ').map(in_parts).collect::<Vec<_>>().join(" "),
                "transform" if value.contains('e') => without_dust(&value),
                "display" if value == "inline" && doc.get_node(id).is_some_and(|n| is_svg(n) && n.element_data().is_some_and(|e| &*e.name.local == "text")) => "block".into(),
                _ => value,
            })
        })
        .flatten()
        .unwrap_or_default()
    }

    /// x, y, width, height for each box of an element, in its own window's pixels.
    pub fn boxes(&mut self, page: usize, id: NodeId) -> Vec<f64> {
        self.settle_for(page, id, false);
        let id = self.stand(page, id);
        if !self.placed(page, id) { return vec![]; }
        let drawn = self.with(page, |doc| doc.get_node(id).is_some_and(|n| is_svg(n) && drawing_of(doc, id) != Some(id))).unwrap_or(false);
        if drawn {
            self.dress();
            return self.with(page, |doc| crate::drawing::shape_box(doc, id).map(flat).unwrap_or_default()).unwrap_or_default();
        }
        let nudge = self.nudge(page, id);
        let round = self.fix(page, id).filter(|f| f.spaced()).is_some();
        let (part, folds) = (self.part(page, id), self.folds(page));
        if let Some(part) = part {
            return self.with(page, |doc| flat(turned(doc, id, part))).unwrap_or_default();
        }
        self.with(page, |doc| {
            let Some(node) = doc.get_node(id) else { return vec![] };
            if !node.is_element() || !node.has_boxes() {
                return vec![];
            }
            let inline = round_blocks(doc, id).or_else(|| inline_boxes(doc, id));
            let words = inline.is_some();
            let mut rects = inline.unwrap_or_else(|| {
                (if doc.get_node(id).and_then(|n| n.parent).is_none_or(|up| placed(doc, up)) { doc.node_client_rects(id) } else { Default::default() }).iter().map(|r| Rect::new(r.x, r.y, r.x + r.width, r.y + r.height)).collect()
            });
            for r in &mut rects {
                *r = Rect::new(r.x0 + nudge[0], r.y0 + nudge[1], r.x1 + nudge[2], r.y1 + nudge[3]);
            }
            if round && let Some(last) = rects.len().checked_sub(1) {
                let px = |name: &str| value_of(doc, id, name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
                rects[0].x0 += px("margin-left");
                rects[last].x1 -= px("margin-right");
            }
            let rects = rects.into_iter().map(|r| turned(doc, id, r)).collect();
            crate::strips::folded(doc, &folds, id, rects, words).into_iter().flat_map(flat).collect()
        })
        .unwrap_or_default()
    }

    /// The box of a part of a table.
    fn part(&mut self, page: usize, id: NodeId) -> Option<Rect> {
        let fits = self.fits.remove(&page).unwrap_or_default();
        let found = self.with(page, |doc| table_part(doc, &fits, id)).flatten();
        self.fits.insert(page, fits);
        found
    }

    fn nudge(&self, page: usize, id: NodeId) -> [f64; 4] {
        self.fix(page, id).map(|f| f.nudge).unwrap_or_default()
    }

    /// The boxes of part of a text node: one a line.
    pub fn text_boxes(&mut self, page: usize, id: NodeId, from: usize, to: usize) -> Vec<f64> {
        self.settle_for(page, id, false);
        let id = self.stand(page, id);
        if !self.placed(page, id) { return vec![]; }
        let inside = self.with(page, |doc| doc.get_node(id).and_then(|n| n.parent).and_then(|p| doc.get_node(p)).is_some_and(is_svg)).unwrap_or(false);
        if inside {
            self.dress();
            return self.with(page, |doc| crate::drawing::text_boxes(doc, id, from, to).into_iter().flat_map(flat).collect()).unwrap_or_default();
        }
        let folds = self.folds(page);
        self.with(page, |doc| {
            let rects = match crate::letters::of(doc, id) {
                Some((of, first, last, more)) => {
                    let there = |at: usize| if at >= last { at.saturating_add_signed(more) } else { at.min(first) };
                    let mut out = if to > last { text_boxes(doc, id, there(from.max(last)), there(to)) } else { text_boxes(doc, id, there(from), there(to.min(first))) };
                    let own = doc.get_node(of).and_then(|n| n.before()).and_then(|b| doc.get_node(b)?.children.first().copied());
                    if let Some(own) = own.filter(|_| from < last && to > first) { out.splice(0..0, text_boxes(doc, own, from.saturating_sub(first), to.min(last) - first)); }
                    out
                }
                None => text_boxes(doc, id, from, to),
            };
            let rects = rects.into_iter().map(|r| turned(doc, id, r)).collect();
            crate::strips::folded(doc, &folds, id, rects, true).into_iter().flat_map(flat).collect()
        }).unwrap_or_default()
    }

    /// offset left, top, width, height; client left, top, width, height; scroll width, height.
    pub fn metrics(&mut self, page: usize, id: NodeId) -> Vec<f64> {
        self.settle_for(page, id, true);
        let id = self.stand(page, id);
        if !self.placed(page, id) { return vec![]; }
        let part = self.part(page, id);
        let (nudge, spaced) = (self.nudge(page, id), self.fix(page, id).is_some_and(|f| f.spaced()));
        let folds = self.folds(page);
        self.with(page, |doc| {
            let root = doc.try_root_element().map(|n| n.id);
            let body = doc.find_body_node().map(|n| n.id);
            let node = doc.get_node(id)?;
            if let Some(part) = part {
                let (wide, tall) = (part.width().round(), part.height().round());
                return Some(vec![part.x0.round(), part.y0.round(), wide, tall, 0.0, 0.0, wide, tall, wide, tall]);
            }
            if !node.is_element() || !node.has_boxes() {
                return None;
            }
            let at = doc.offset_rect(id)?;
            let whole = |v: f64| (v + 0.001).round();
            let inline = inline_boxes(doc, id);
            let at = if let Some(all) = &inline && let Some(own) = all.iter().copied().reduce(|a, b| a.union(b)) {
                let (left, right) = if spaced { (side(doc, id, "margin-left"), side(doc, id, "margin-right")) } else { (0.0, 0.0) };
                blitz_dom::BoundingRect { x: at.x + left, y: at.y, width: own.width() - left - right, height: own.height() }
            } else {
                blitz_dom::BoundingRect { x: at.x, y: at.y, width: at.width + nudge[2] - nudge[0], height: at.height + nudge[3] - nudge[1] }
            };
            let mut at = at;
            if !folds.is_empty() { let far = crate::strips::moved(doc, &folds, id); (at.x, at.y) = (at.x + far.0, at.y + far.1); }
            let border = node.unrounded_layout().border;
            let inside = |all: f64, a: f32, b: f32, own: f64| if own == 0.0 { 0.0 } else { whole(all - a as f64 - b as f64) };
            let (wide, tall) = (inside(at.width, border.left, border.right, node.client_width() as f64), inside(at.height, border.top, border.bottom, node.client_height() as f64));
            // What spills out: the engine counts boxes, and a browser the letters as well.
            let (over_x, over_y) = (node.scroll_width() as f64 - node.client_width() as f64, node.scroll_height() as f64 - node.client_height() as f64);
            // Added up in full and rounded once, except where the engine starts from another side.
            let full = node.unrounded_layout();
            let once = |own: f64, over: f64, exact: f64, seen: f64, a: f32, b: f32| if over < 1.0 { seen } else if (over - exact).abs() < 1.1 { whole(own - a as f64 - b as f64 + exact) } else { seen + over.round() };
            let mut spill = [once(at.width, over_x, full.scroll_width() as f64, wide, border.left, border.right), once(at.height, over_y, full.scroll_height() as f64, tall, border.top, border.bottom)];
            if inline.is_none() && let Some(own) = rect_of(doc, id) {
                let low = lowest(doc, id, true) - own.y - border.top as f64;
                spill[1] = spill[1].max(whole(low));
            }
            // The words in a field are not the page's to scroll.
            if node.element_data().is_some_and(|e| matches!(&*e.name.local, "input" | "select")) || crate::boxes::shut(doc, node) { spill = [wide, tall]; }
            let mut out = vec![whole(at.x), whole(at.y), whole(at.width), whole(at.height), border.left as f64, border.top as f64, wide, tall, spill[0], spill[1]];
            if Some(id) == root {
                let (width, height) = doc.viewport().logical_size();
                // How far the page goes is cut to whole dots, where everything else is rounded.
                let low = body.and_then(|b| doc.get_node(b)).map(|b| { let l = b.unrounded_layout(); (l.location.y + l.size.height) as f64 }).unwrap_or(0.0).max(node.unrounded_layout().size.height as f64).max(node.scroll_height() as f64)
                    // The layer that the page's script lays over it takes the padding that a page gives to every `div`.
                    .max(node.layout_children.borrow().iter().flatten().filter_map(|id| doc.get_node(*id)).filter(|n| n.is_element()).map(|n| { let l = n.unrounded_layout(); (l.location.y + l.size.height) as f64 }).fold(0.0, f64::max));
                let far = (node.unrounded_layout().size.width as f64).max(node.scroll_width() as f64);
                out[6] = width as f64;
                out[7] = height as f64;
                // To the nearest of the screen's dots first. A line of boxes can come out a trace narrower than in Chrome.
                let dots = |v: f64| ((v * DENSITY as f64 + 0.05).round() / DENSITY as f64 + 0.01).floor();
                out[8] = dots(far).max(width as f64);
                out[9] = dots(low).max(height as f64);
            }
            Some(out)
        })
        .flatten()
        .unwrap_or_else(|| vec![0.0; 10])
    }

    pub fn size(&mut self, page: usize) -> Vec<f64> {
        self.settle();
        self.with(page, |doc| { let (w, h) = doc.viewport().logical_size(); vec![w as f64, h as f64] }).unwrap_or_else(|| vec![0.0, 0.0])
    }

    /// The engine draws what an iframe holds where the frame is, but not at the size a `transform` gives it. So each is
    /// drawn on its own first, innermost first, and its drawing put in its place. The page cannot be read after this.
    /// What is shown inside something hidden. The engine leaves out everything in it, so what is hidden is made clear
    /// instead, where it holds something that is not.
    fn reveal(&mut self) {
        const CLEAR: &str = ";visibility:visible!important;color:transparent!important;background:none!important;border-color:transparent!important;box-shadow:none!important;outline:none!important;text-decoration-color:transparent!important;";
        let mut wrote = false;
        for page in 0..=self.frames.len() {
            wrote |= self.with(page, |doc| {
                let hidden = |doc: &BaseDocument, id: NodeId| doc.get_node(id).and_then(|n| n.primary_styles().map(|s| s.get_inherited_box().visibility != style::computed_values::visibility::T::Visible)).unwrap_or(false);
                let shown: Vec<NodeId> = doc.tree().iter().filter(|(_, n)| n.is_element() && n.has_boxes()).map(|(id, _)| id)
                    .filter(|id| !hidden(doc, *id) && doc.get_node(*id).and_then(|n| n.parent).is_some_and(|up| hidden(doc, up))).collect();
                let mut write: HashMap<NodeId, String> = HashMap::new();
                for id in &shown {
                    write.insert(*id, format!(";color:{};", value_of(doc, *id, "color")));
                    let mut at = doc.get_node(*id).and_then(|n| n.parent);
                    while let Some(up) = at.filter(|up| hidden(doc, *up)) { write.insert(up, CLEAR.into()); at = doc.get_node(up).and_then(|n| n.parent); }
                }
                let cleared: Vec<NodeId> = write.iter().filter(|(_, s)| *s == CLEAR).map(|(id, _)| *id).collect();
                for up in cleared {
                    for child in doc.get_node(up).map(|n| n.children.to_vec()).unwrap_or_default() {
                        if hidden(doc, child) { write.entry(child).or_insert(";visibility:hidden!important;".into()); }
                    }
                }
                for (id, more) in &write {
                    let own = doc.get_node(*id).and_then(|n| n.attr(LocalName::from("style"))).unwrap_or_default().to_string();
                    doc.mutate().set_attribute(*id, html_name("style"), &(own + more));
                }
                !write.is_empty()
            }).unwrap_or(false);
        }
        if wrote { self.redo(); self.settle(); }
    }

    fn flatten(&mut self) {
        let mut order: Vec<usize> = (1..=self.frames.len()).collect();
        order.sort_by_key(|page| std::cmp::Reverse(self.chain(*page).len()));
        for page in order {
            let folds = self.folds(page);
            let drawn = self.with(page, |doc| {
                let (w, h) = doc.viewport().logical_size();
                let (w, h) = ((w * DENSITY).round() as u32, (h * DENSITY).round() as u32);
                let mut scene = anyrender::Scene::new();
                anyrender::PaintScene::push_clip_layer(&mut scene, peniko::Fill::NonZero, Affine::IDENTITY, &Rect::new(0.0, 0.0, w as f64, h as f64));
                crate::strips::paint(&mut scene, doc, &folds, (w, h));
                anyrender::PaintScene::pop_layer(&mut scene);
                scene
            });
            let Place { parent, node } = self.frames[page - 1];
            if let Some(scene) = drawn {
                self.with(parent, |doc| {
                    doc.set_custom_widget(node, Box::new(Drawn(scene)));
                });
            }
        }
    }

    /// What script drew on a canvas, handed over as a drawing in SVG.
    pub fn draw_canvas(&mut self, page: usize, id: NodeId, svg: String) {
        self.canvases.insert((page, id), svg);
    }

    /// Tells one drawing on a canvas from another.
    pub fn canvas(&self, page: usize, id: NodeId) -> String {
        self.canvases.get(&(page, id)).map(|svg| crate::guest::print(svg).to_string()).unwrap_or_default()
    }

    /// Puts what script drew in the canvases, for the picture.
    fn ink(&mut self) {
        for ((page, id), svg) in std::mem::take(&mut self.canvases) {
            let link = format!("data:image/svg+xml;base64,{}", crate::inline::base64(svg.as_bytes()));
            self.with(page, |doc| {
                if doc.get_node(id).is_none() { return; }
                let image = make(doc, "", "img");
                doc.mutate().set_attribute(image, html_name("src"), &link);
                let drawn = crate::script::opened(doc, image, |image| match image { ImageData::Svg(own) => Some(own.tree.clone()), _ => None });
                doc.mutate().remove_and_drop_node(image);
                if let Some(tree) = drawn { doc.set_custom_widget(id, Box::new(Inked(tree))); }
            });
        }
    }

    /// What a drawing's own style does to all of it would be done twice: by the drawing's renderer, and to its box. So it is
    /// taken out of the style, and handed back for the box.
    fn undouble(&mut self) -> Vec<(usize, NodeId, style::servo_arc::Arc<style::properties::ComputedValues>)> {
        let mut out = vec![];
        for page in 0..=self.frames.len() {
            self.with(page, |doc| for id in find(doc, None, "svg", usize::MAX) {
                let Some(node) = doc.get_node(id) else { continue };
                if node.parent.and_then(|p| doc.get_node(p)).is_some_and(is_svg) { continue }
                let (Some(own), Some(styles)) = (node.attr(LocalName::from("style")), node.primary_styles()) else { continue };
                let all = crate::controls::split(own, ';');
                let left: Vec<&str> = all.iter().copied().filter(|one| !matches!(one.split(':').next().unwrap_or("").trim(), "opacity" | "filter" | "clip-path" | "mix-blend-mode")).collect();
                if left.len() == all.len() { continue }
                out.push((page, id, (*styles).clone()));
                let left = left.join(";");
                drop(styles);
                doc.mutate().set_attribute(id, html_name("style"), &left);
            });
        }
        out
    }

    /// Draws the page as it stands. `width` and `height` are in the page's pixels.
    pub fn picture(&mut self, width: u32, height: u32) -> (u32, u32, Vec<u8>) {
        use anyrender::PaintScene;
        let _span = crate::times::span("picture: get ready");
        self.resize(width, height);
        self.ink();
        self.dress();
        let kept = self.undouble();
        self.reveal();
        crate::boxes::dress(self, self.frames.len());
        crate::tiles::dress(self, self.frames.len());
        crate::controls::dress(self, self.frames.len());
        crate::missing::dress(self, self.frames.len());
        let asked = || crate::shot::ASKED.load(std::sync::atomic::Ordering::Relaxed);
        let before = asked();
        self.redo();
        self.settle();
        // A picture that a style sheet asked for just now is there once it is looked for.
        if asked() != before {
            for page in 0..=self.frames.len() { self.with(page, |doc| doc.handle_messages()); }
            self.redo();
            self.settle();
        }
        for (page, id, own) in std::mem::take(&mut self.laid) { self.with(page, |doc| doc.set_custom_widget(id, own)); }
        for (page, id, own) in kept { self.with(page, |doc| effects::restyle(doc, id, |s| {
            let (from, to) = (own.get_effects(), s.mutate_effects());
            (to.opacity, to.mix_blend_mode, to.filter) = (from.opacity, from.mix_blend_mode, from.filter.clone());
            s.mutate_svg().clip_path = own.get_svg().clip_path.clone();
        })); }
        let mut changed = false;
        for page in 0..=self.frames.len() { changed |= self.with(page, effects::prepare) == Some(true); }
        let mut thin = Default::default();
        for page in 0..=self.frames.len() { let mut fonts = self.fonts.clone(); self.with(page, |doc| { effects::dots(doc); effects::underline(doc); effects::set_right(doc, &mut fonts, &mut thin); frame_words(doc) }); }
        self.flatten();
        let (w, h) = ((width as f32 * DENSITY) as u32, (height as f32 * DENSITY) as u32);
        // Asked for as zeros, so that the cores that draw also take the memory, and not one of them all of it first.
        let mut pixels = vec![0; w as usize * h as usize * 4];
        let folds = self.folds(0);
        let ground = Rect::new(0.0, 0.0, w as f64, h as f64);
        let mut all = anyrender::Scene::new();
        all.fill(peniko::Fill::NonZero, Affine::IDENTITY, blitz_dom::util::Color::WHITE, None, &ground, anyrender::AntiAliasing::default());
        let scene = crate::times::span("picture: scene");
        crate::strips::paint(&mut all, &mut self.main, &folds, (w, h));
        if !thin.is_empty() { effects::embolden(&mut all, &thin); }
        drop(scene);
        let letters = crate::times::span("picture: letters");
        crate::picture::like_chrome(&mut all);
        drop(letters);
        let _dots = crate::times::span("picture: dots");
        effects::thin_out(&mut all);
        effects::shine(&mut all, Rect::new(0.0, 0.0, w as f64, h as f64));
        crate::steps::smooth(&mut all);
        crate::steps::finish(&mut all, w, h);
        if changed { all = effects::finish(all, w, h); }
        crate::picture::draw(all, w, h, &mut pixels);
        (w, h, pixels)
    }
}

fn viewport(width: u32, height: u32) -> Viewport {
    Viewport::new((width as f32 * DENSITY) as u32, (height as f32 * DENSITY) as u32, DENSITY, ColorScheme::Light)
}

/// A mixed colour as one a drawing's renderer can read: `color(srgb 0.1 0.2 0.3 / 0.5)` is `rgba(26, 51, 77, 0.5)`.
fn web_colour(value: &str) -> String {
    let Some(inside) = value.strip_prefix("color(srgb ").and_then(|v| v.strip_suffix(')')) else { return value.into() };
    let part: Vec<f32> = inside.split([' ', '/']).filter(|p| !p.is_empty()).map(|p| p.parse().unwrap_or(0.0)).collect();
    let [r, g, b] = [0, 1, 2].map(|at| (part.get(at).unwrap_or(&0.0).clamp(0.0, 1.0) * 255.0).round());
    format!("rgba({r}, {g}, {b}, {})", part.get(3).unwrap_or(&1.0))
}

/// A drawing's renderer reads the colour of a shadow in a filter only as `#c000cc`.
fn hexed(value: &str) -> String {
    let Some(at) = value.find("rgb") else { return value.into() };
    let Some((inside, after)) = value[at..].split_once('(').and_then(|(_, rest)| rest.split_once(')')) else { return value.into() };
    let part: Vec<f32> = inside.split([',', ' ', '/']).filter(|p| !p.is_empty()).map(|p| p.parse().unwrap_or(0.0)).collect();
    let [r, g, b] = [0, 1, 2].map(|n| part.get(n).copied().unwrap_or(0.0).round() as u8);
    format!("{}#{r:02x}{g:02x}{b:02x}{:02x}{}", &value[..at], (part.get(3).unwrap_or(&1.0) * 255.0).round() as u8, hexed(after))
}

/// A style's `url("page#name")` as the `url(#name)` a drawing's renderer can follow.
fn nearby(value: &str) -> String {
    let Some((before, rest)) = value.split_once("url(") else { return value.into() };
    let Some((inside, after)) = rest.split_once(')') else { return value.into() };
    match inside.trim_matches(['"', '\'']).split_once('#') {
        Some((_, name)) => format!("{before}url(#{name}){}", nearby(after)),
        None => value.into(),
    }
}

/// A length that came out of the layout, in the 64ths of a dot that a browser counts in.
fn in_parts(length: &str) -> String {
    const PART: f64 = 64.0 * DENSITY as f64;
    let Some(own) = length.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()).filter(|v| v.fract() != 0.0) else { return length.into() };
    let near = (own * PART).round();
    // It has been cut to six figures on its way here.
    let places = 5usize.saturating_sub((own.abs().max(1.0)).log10() as usize);
    let own = if (own * PART - near).abs() < 0.01 + 0.5 * PART / 10f64.powi(places as i32) { near } else { (own * PART).floor() } / PART;
    let text = format!("{own:.places$}");
    format!("{}px", text.trim_end_matches('0').trim_end_matches('.'))
}

/// A quarter turn has a cosine of nought, and not of one part in a million million.
fn without_dust(turn: &str) -> String {
    let Some((name, rest)) = turn.split_once('(') else { return turn.into() };
    let parts: Vec<_> = rest.trim_end_matches(')').split(',').map(|p| p.trim()).map(|p| if p.parse::<f64>().is_ok_and(|v| v.abs() < 1e-9) { "0" } else { p }).collect();
    format!("{name}({})", parts.join(", "))
}

/// A list of fonts as browsers write it, with quotes round a name of more than one word.
fn quoted(list: &str) -> String {
    let plain = |name: &str| name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') && !name.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit());
    let one = |name: &str| if name.starts_with(['"', '\'']) || plain(name) { name.to_string() } else { format!("\"{name}\"") };
    list.split(',').map(|name| one(name.trim())).collect::<Vec<_>>().join(", ")
}

fn flat(r: Rect) -> Vec<f64> {
    vec![r.x0, r.y0, r.width(), r.height()]
}

pub fn qualified(name: &QualName) -> String {
    match &name.prefix {
        Some(prefix) if !prefix.is_empty() => format!("{}:{}", prefix, name.local),
        _ => name.local.to_string(),
    }
}

pub fn is_svg(node: &Node) -> bool {
    node.element_data().is_some_and(|e| e.name.ns == ns!(svg))
}

/// The outermost svg an element is in, itself if it is that.
pub fn drawing_of(doc: &BaseDocument, id: NodeId) -> Option<NodeId> {
    let (mut at, mut found) = (Some(id), None);
    while let Some(id) = at {
        let node = doc.get_node(id)?;
        if !is_svg(node) {
            break;
        }
        if node.element_data().is_some_and(|e| &*e.name.local == "svg") {
            found = Some(id);
        }
        at = node.parent;
    }
    found
}

/// A box as it comes out after everything around it has been turned, scaled or nudged with `transform`.
pub fn turned(doc: &BaseDocument, id: NodeId, rect: Rect) -> Rect {
    let mut corners = [(rect.x0, rect.y0), (rect.x1, rect.y0), (rect.x1, rect.y1), (rect.x0, rect.y1)].map(|(x, y)| euclid::default::Point3D::new(x, y, 0.0));
    let (mut at, mut any) = (Some(id), false);
    while let Some(id) = at {
        let Some(node) = doc.get_node(id) else { break };
        if node.is_element()
            && let Some(turn) = node.transform()
            && let Some(own) = rect_of(doc, id)
        {
            let c = turn.as_coeffs();
            let scale = DENSITY as f64;
            let turn = Affine::new([c[0], c[1], c[2], c[3], c[4] / scale, c[5] / scale]);
            for corner in &mut corners {
                let moved = turn * Point::new(corner.x - own.x, corner.y - own.y);
                (corner.x, corner.y) = (moved.x + own.x, moved.y + own.y);
            }
            any = true;
        } else if let Some(turn) = crate::turns::turn(doc, id) {
            crate::turns::move_points(doc, id, &turn, &mut corners);
            any = true;
        }
        at = node.parent;
    }
    if !any {
        return rect;
    }
    let (xs, ys) = (corners.map(|p| p.x), corners.map(|p| p.y));
    let low = |all: [f64; 4]| all.into_iter().fold(f64::INFINITY, f64::min);
    let high = |all: [f64; 4]| all.into_iter().fold(f64::NEG_INFINITY, f64::max);
    Rect::new(low(xs), low(ys), high(xs), high(ys))
}

/// The box of a row of a table or of a group of rows, which the engine has none for: round the cells in it, and as
/// wide as the table's.
fn table_part(doc: &BaseDocument, fits: &Fits, id: NodeId) -> Option<Rect> {
    let node = doc.get_node(id)?;
    if !node.element_data().is_some_and(|e| matches!(&*e.name.local, "tr" | "tbody" | "thead" | "tfoot" | "col" | "colgroup")) {
        return None;
    }
    // One that the page shows as something else has a box of its own.
    if !matches!(&*node.element_data()?.name.local, "col" | "colgroup") && !value_of(doc, id, "display").starts_with("table") { return None; }
    let mut table = node;
    while &*table.element_data()?.name.local != "table" {
        table = doc.get_node(table.parent?)?;
    }
    let cells = |from: &Node, single: bool| {
        let mut all: Option<Rect> = None;
        let mut stack = from.children.to_vec();
        while let Some(at) = stack.pop() {
            let Some(node) = doc.get_node(at) else { continue };
            let Some(e) = node.element_data() else { continue };
            match &*e.name.local {
                "td" | "th" if node.has_boxes() && !(single && e.attrs().iter().any(|a| &*a.name.local == "rowspan" && a.value != "1")) => {
                    let Some(r) = rect_of(doc, at) else { continue };
                    let nudge = fits.fixes.get(&at).map(|f| f.nudge).unwrap_or_default();
                    let own = Rect::new(r.x + nudge[0], r.y + nudge[1], r.x + r.width + nudge[2], r.y + r.height + nudge[3]);
                    all = Some(all.map_or(own, |all| all.union(own)));
                }
                "tr" | "tbody" | "thead" | "tfoot" => stack.extend(node.children.iter().copied()),
                _ => {}
            }
        }
        all
    };
    if matches!(&*node.element_data()?.name.local, "col" | "colgroup") {
        let (all, cols) = fit::cells_of(doc, table.id);
        let (first, last) = (cols.iter().position(|c| *c == id || node.children.contains(c))?, cols.iter().rposition(|c| *c == id || node.children.contains(c))?);
        let whole = cells(table, false)?;
        let edge = |at: usize, end: bool| all.iter().find(|(_, x, wide)| if end { x + wide == at + 1 } else { *x == at }).and_then(|(cell, ..)| {
            let (r, nudge) = (rect_of(doc, *cell)?, fits.fixes.get(cell).map(|f| f.nudge).unwrap_or_default());
            Some(if end { r.x + r.width + nudge[2] } else { r.x + nudge[0] })
        });
        return Some(Rect::new(edge(first, false)?, whole.y0, edge(last, true)?, whole.y1));
    }
    let (own, whole) = (cells(node, true).or_else(|| cells(node, false))?, cells(table, false)?);
    Some(Rect::new(whole.x0, own.y0, whole.x1, own.y1))
}

/// How far the typeface of an element's first words goes above and below the line they stand on, in dots.
pub fn typeface(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    let (root, wanted) = first_words(doc, id)?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let font = spans(text).find(|run| run.0.start < wanted.end && run.0.end > wanted.start)?.1;
    Some((font.ascent.round() as f64, font.descent.round() as f64))
}

/// How high a line of an element's first words is where the page does not say.
pub fn natural(doc: &BaseDocument, id: NodeId) -> Option<f64> {
    let (root, wanted) = first_words(doc, id)?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let font = text.layout.lines().flat_map(|line| line.runs()).find(|run| run.text_range().start < wanted.end && run.text_range().end > wanted.start).map(|run| *run.font_metrics())?;
    Some((font.ascent.round() + font.descent.round() + font.leading.round()) as f64 / DENSITY as f64)
}

/// The same for an element with no words in it, from the font it would use.
pub fn face(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    let field = doc.get_node(id)?.element_data()?.text_input_data()?;
    let layout = field.editor.try_layout().filter(|l| l.lines().next().is_some_and(|l| l.runs().next().is_some())).or(field.letter.as_ref())?;
    let line = layout.lines().next()?;
    if let Some(run) = line.runs().next() {
        return Some((run.font_metrics().ascent.round() as f64, run.font_metrics().descent.round() as f64));
    }
    let own = line.metrics();
    Some(((own.baseline - own.block_min_coord) as f64, (own.block_max_coord - own.baseline) as f64))
}

/// How wide the letters of a field's typeface are on average, and the widest there could be, in dots, as Chromium has them.
pub fn wide(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    use skrifa::{MetadataProvider, instance::{LocationRef, Size}};
    let field = doc.get_node(id)?.element_data()?.text_input_data()?;
    let run = field.letter.as_ref()?.lines().next()?.runs().next().map(|r| (r.font().clone(), r.font_size()))?;
    // The letters are set in whole 64ths of a dot, but these are worked out from the size that was asked for.
    let asked = doc.get_node(id)?.primary_styles().map(|s| s.clone_font().font_size.computed_size().px() * DENSITY as f32);
    let own = skrifa::FontRef::from_index(run.0.data.as_ref(), run.0.index).ok()?.metrics(Size::new(asked.unwrap_or(run.1)), LocationRef::default());
    let bounds = own.bounds?;
    let average = own.average_width? as f64;
    Some((average.max(average.round()), ((bounds.x_max - bounds.x_min) as f64).round()))
}

/// How far above its foot the words in a text field of one line stand.
pub fn field_line(doc: &BaseDocument, id: NodeId) -> Option<f64> {
    let field = doc.get_node(id)?;
    if field.element_data()?.text_input_data()?.is_multiline { return None }
    let (over, under) = face(doc, id)?;
    let px = |name: String| value_of(doc, id, &name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
    let edge = |which: &str| px(format!("padding-{which}")) + px(format!("border-{which}-width"));
    let (inside, scale) = (field.unrounded_layout().size.height as f64 - edge("top") - edge("bottom"), DENSITY as f64);
    // Set in the middle of the box, whether or not there is anything in it.
    Some(edge("bottom") + (((inside * scale - over - under) / 2.0).ceil() + under) / scale)
}

/// How far down the page the last line of words in an element stands, or the first.
pub fn stands_on(doc: &BaseDocument, id: NodeId, last: bool) -> Option<f64> {
    fn roots(doc: &BaseDocument, id: NodeId, out: &mut Vec<NodeId>) {
        let Some(node) = doc.get_node(id) else { return };
        if node.element_data().is_some_and(|e| e.text_input_data().is_some_and(|t| !t.is_multiline)) { out.push(id); return; }
        if node.element_data().and_then(|e| e.inline_layout_data.as_ref()).is_some_and(|t| !t.text.is_empty()) {
            out.push(id);
            return;
        }
        let made = node.layout_children.borrow();
        for child in made.as_ref().map(|all| all.to_vec()).unwrap_or_default() {
            if !matches!(value_of(doc, child, "position").as_str(), "absolute" | "fixed") && value_of(doc, child, "float") == "none" { roots(doc, child, out); }
        }
    }
    let mut all = vec![];
    roots(doc, id, &mut all);
    let root = doc.get_node(*if last { all.last() } else { all.first() }?)?;
    if root.element_data()?.text_input_data().is_some() { let at = rect_of(doc, root.id)?; return Some(at.y + at.height - field_line(doc, root.id)?); }
    let (_, top, scale) = text_origin(doc, root)?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let line = if last { text.layout.lines().last() } else { text.layout.lines().next() }?;
    Some(top + line.metrics().baseline as f64 / scale)
}

/// How far down in an element the last line of its own words stands.
pub fn baseline(doc: &BaseDocument, id: NodeId) -> Option<f64> {
    Some(doc.get_node(id)?.element_data()?.inline_layout_data.as_ref()?.layout.lines().last()?.metrics().baseline as f64 / DENSITY as f64)
}

/// Each stretch of words, with what its element's own typeface is like, whichever font its letters came from, and its size.
fn spans(text: &blitz_dom::node::TextLayout) -> impl Iterator<Item = (std::ops::Range<usize>, parley::SpanMetrics, f64)> + '_ {
    text.layout.lines().flat_map(|line| line.items()).filter_map(|item| match item { parley::PositionedLayoutItem::GlyphRun(run) => Some((run.run().text_range(), run.span_metrics(), run.run().font_size() as f64)), _ => None })
}

/// How far the typeface an element asks for goes below the line, and how high its small letters are, for each dot of its size.
pub fn primary(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    // One that flows with the words, such as a <code>, has none of its own.
    if doc.get_node(id)?.element_data()?.inline_layout_data.is_none() {
        let own = doc.get_node(id)?.children.iter().copied().find(|c| doc.get_node(*c).is_some_and(|n| n.is_text_node()) && first_words(doc, *c).is_some())?;
        let (root, wanted) = first_words(doc, own)?;
        let text = root.element_data()?.inline_layout_data.as_ref()?;
        let (own, size) = spans(text).find(|run| run.0.start < wanted.end && run.0.end > wanted.start).map(|run| (run.1, run.2))?;
        return Some((own.exact.0 as f64 / size, own.exact.1 as f64 / size));
    }
    let text = doc.get_node(id)?.element_data()?.inline_layout_data.as_ref()?;
    // Its own words, and not those of a <code> in it, if it has any.
    let own = doc.get_node(id)?.children.iter().filter_map(|c| text.offset_map.layout_range(c.as_u64())).find(|r| !r.is_empty());
    let (_, own, size) = own.and_then(|own| spans(text).find(|run| run.0.start < own.end && run.0.end > own.start)).or_else(|| spans(text).next())?;
    Some((own.exact.0 as f64 / size, own.exact.1 as f64 / size))
}

pub fn lines_of(doc: &BaseDocument, id: NodeId) -> usize {
    inline_boxes(doc, id).map_or(0, |all| all.len())
}

fn first_words(doc: &BaseDocument, id: NodeId) -> Option<(&Node, std::ops::Range<usize>)> {
    let node = doc.get_node(id)?;
    if node.is_text_node() {
        let root = text_root(doc, id)?;
        let range = root.element_data()?.inline_layout_data.as_ref()?.offset_map.layout_range(id.as_u64())?;
        return (!range.is_empty()).then_some((root, range.start..range.end));
    }
    node.children.iter().find_map(|child| first_words(doc, *child))
}

/// Where the text of an inline formatting context starts, and its scale.
fn text_origin(doc: &BaseDocument, root: &Node) -> Option<(f64, f64, f64)> {
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let at = rect_of(doc, root.id)?;
    let layout = root.unrounded_layout();
    Some((
        at.x + (layout.border.left + layout.padding.left) as f64,
        at.y + (layout.border.top + layout.padding.top + text.block_offset) as f64,
        text.layout.scale() as f64,
    ))
}

fn side(doc: &BaseDocument, id: NodeId, name: &str) -> f64 {
    value_of(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0)
}

/// Hands the engine the boxes of what flows with the words and has a ground, an edge or a shadow, as it draws none itself.
pub fn frame_words(doc: &mut BaseDocument) {
    use style::values::computed::{BorderStyle, OutlineStyle};
    let mut all: HashMap<NodeId, Vec<(NodeId, Vec<[f64; 4]>)>> = doc.tree().iter().filter(|(_, n)| n.element_data().is_some_and(|e| e.inline_layout_data.is_some())).map(|(id, _)| (id, vec![])).collect();
    let mut stack: Vec<NodeId> = doc.try_root_element().map(|n| n.id).into_iter().collect();
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id).filter(|n| n.is_element() && !is_svg(n)) else { continue };
        stack.extend(node.children.iter().rev().copied());
        if !node.is_non_atomic_inline() { continue }
        let Some(own) = node.primary_styles() else { continue };
        let (ground, edge, line) = (own.get_background(), own.get_border(), own.get_outline());
        let sides = [(edge.border_top_width.0, edge.border_top_style), (edge.border_right_width.0, edge.border_right_style), (edge.border_bottom_width.0, edge.border_bottom_style), (edge.border_left_width.0, edge.border_left_style)];
        let seen = own.get_inherited_box().visibility == style::computed_values::visibility::T::Visible
            && (ground.background_color.resolve_to_absolute(&own.get_inherited_text().color).alpha > 0.0
                || ground.background_image.0.iter().any(|i| !matches!(i, style::values::generics::image::GenericImage::None))
                || sides.iter().any(|(wide, style)| wide.to_f32_px() > 0.0 && !style.none_or_hidden())
                || !own.get_effects().box_shadow.0.is_empty()
                || !matches!(line.outline_style, OutlineStyle::BorderStyle(BorderStyle::None)));
        drop(own);
        if !seen { continue }
        let Some(root) = node.inline_root_ancestor().map(|n| (n.id, n.absolute_position(0.0, 0.0))) else { continue };
        let dots = DENSITY as f64;
        let place = |v: f64, from: f32| (v * dots).round() / dots - from as f64;
        // The room that stands in for its margins is no part of it.
        let (left, right) = if [node.before(), node.after()].into_iter().flatten().any(|made| is_room(doc, made)) { (side(doc, id, "margin-left"), side(doc, id, "margin-right")) } else { (0.0, 0.0) };
        let mut own = inline_boxes(doc, id).unwrap_or_default();
        if let Some(first) = own.first_mut() { first.x0 += left; }
        if let Some(last) = own.last_mut() { last.x1 -= right; }
        let boxes: Vec<_> = own.into_iter().filter(|r| r.width() > 0.0).map(|r| [place(r.x0, root.1.x), place(r.y0, root.1.y), place(r.x1, root.1.x), place(r.y1, root.1.y)]).collect();
        if !boxes.is_empty() { all.entry(root.0).or_default().push((id, boxes)); }
    }
    for (id, own) in all { if let Some(data) = doc.get_node_mut(id).and_then(|n| n.element_data_mut()) { data.inline_frames = Some(own); } }
}

/// How far down the letters in an element reach, on the page.
fn lowest(doc: &BaseDocument, id: NodeId, first: bool) -> f64 {
    let none = f64::NEG_INFINITY;
    let Some(node) = doc.get_node(id) else { return none };
    if !first && node.is_element() && (value_of(doc, id, "overflow-y") != "visible" || is_svg(node)) {
        return none;
    }
    let mut out = none;
    if node.element_data().is_some_and(|e| e.inline_layout_data.is_some()) {
        out = run_boxes(doc, node, |_| true).iter().fold(none, |low, r| low.max(r.y1));
    }
    let made = node.layout_children.borrow().as_ref().map(|all| all.to_vec()).unwrap_or_default();
    made.into_iter().fold(out, |low, child| low.max(lowest(doc, child, false)))
}

pub fn text_boxes(doc: &BaseDocument, id: NodeId, from: usize, to: usize) -> Vec<Rect> {
    let Some(root) = text_root(doc, id) else { return vec![] };
    let Some(text) = root.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { return vec![] };
    let map = &text.offset_map;
    let (Some(a), Some(b)) = (map.layout_offset(id.as_u64(), from), map.layout_offset(id.as_u64(), to)) else { return vec![] };
    run_boxes(doc, root, |range| range.start < b && range.end > a)
}

pub fn text_root(doc: &BaseDocument, id: NodeId) -> Option<&Node> {
    let has = |node: &Node| node.element_data().and_then(|e| e.inline_layout_data.as_ref()).is_some_and(|t| t.offset_map.layout_range(id.as_u64()).is_some());
    let mut at = doc.get_node(id)?.parent;
    while let Some(up) = at {
        let node = doc.get_node(up)?;
        if has(node) {
            return Some(node);
        }
        for made in node.layout_children.borrow().iter().flatten() {
            let made = doc.get_node(*made)?;
            if has(made) {
                return Some(made);
            }
        }
        at = node.parent;
    }
    None
}

/// Whether something stands for the padding of an element that flows. See `fit::pad`.
fn is_room(doc: &BaseDocument, made: NodeId) -> bool {
    doc.get_node(made).is_some_and(|n| n.parent.and_then(|up| doc.get_node(up)).is_some_and(|up| up.before() == Some(made) || up.after() == Some(made))) && value_of(doc, made, "font-size") == "0px"
}

/// One box a line round the words that are wanted: as wide as they are, as tall as their typeface.
fn run_boxes(doc: &BaseDocument, root: &Node, wanted: impl Fn(std::ops::Range<usize>) -> bool) -> Vec<Rect> {
    let Some((x, y, scale)) = text_origin(doc, root) else { return vec![] };
    let Some(text) = root.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { return vec![] };
    let mut out = vec![];
    for line in text.layout.lines() {
        let metrics = line.metrics();
        let mut found: Option<Rect> = None;
        let end = line.text_range().end;
        // The room at the end of an element that a space of its own comes after.
        let mut room = 0.0;
        // Where each part of the line stands, as some are raised or lowered, and how tall its typeface is. That is the one
        // it asks for first, also where a sign comes from another.
        let stands: HashMap<u16, (f32, f32, f32)> = line.items().filter_map(|item| match item {
            parley::PositionedLayoutItem::GlyphRun(run) => Some((run.style_index(), (run.baseline(), run.span_metrics().ascent.round(), run.span_metrics().descent.round()))),
            _ => None,
        }).collect();
        for run in line.runs() {
            let font = run.font_metrics();
            for cluster in run.visual_clusters() {
                let (stand, over, under) = stands.get(&cluster.style_index()).copied().unwrap_or((metrics.baseline, font.ascent.round(), font.descent.round()));
                let range = cluster.text_range();
                if !wanted(range.start..range.end) || cluster.is_hard_line_break() {
                    continue;
                }
                if text.text.get(range.start..range.end) == Some("\u{a0}") && is_room(doc, cluster.style().brush.id) {
                    room += cluster.advance();
                    continue;
                }
                // A space at the end of a line that wrapped takes no room.
                if text.text.get(range.start..end).is_some_and(|rest| rest.chars().all(|c| c == ' ')) && text.offset_map.is_collapsible_space(range.start, ' ') {
                    continue;
                }
                let Some(left) = cluster.visual_offset() else { continue };
                let (left, wide) = ((left - room + line.slide(cluster.style_index()).0) as f64, cluster.advance() as f64);
                let own = Rect::new(left, (stand - over) as f64, left + wide, (stand + under) as f64);
                found = Some(found.map_or(own, |all| all.union(own)));
            }
        }
        if let Some(r) = found {
            let mut own = Rect::new(x + r.x0 / scale, y + r.y0 / scale, x + r.x1 / scale, y + r.y1 / scale);
            // A line that does not start at the edge is moved there by its width in whole 64ths of a dot, rounded up.
            if metrics.offset > 0.0 && (r.x0 - metrics.offset as f64).abs() < 0.01 && text.text.get(line.text_range()).is_some_and(|own| { let from = line.text_range().start; own.trim_end().char_indices().all(|(at, _)| wanted(from + at..from + at + 1)) }) {
                let wide = (own.width() * 64.0 - 0.01).ceil() / 64.0;
                own.x0 = (own.x0 * 64.0 + 0.01).floor() / 64.0;
                own.x1 = own.x0 + wide;
            }
            out.push(own);
        }
    }
    out
}

/// Whether there is nothing in an element that flows but white space and others like it.
pub fn empty(doc: &BaseDocument, id: NodeId) -> bool {
    doc.get_node(id).is_some_and(|n| if n.is_element() { n.is_non_atomic_inline() && n.before().is_none() && n.after().is_none() && &*n.element_data().map_or("", |e| &e.name.local) != "br" && n.children.iter().all(|c| empty(doc, *c)) } else { !n.is_text_node() || text_of(doc, id).chars().all(|c| c.is_ascii_whitespace()) })
}

/// Where an element with nothing in it stands among the words, or the end of a line: a box as tall as its typeface.
fn speck(doc: &BaseDocument, id: NodeId) -> Option<Rect> {
    let node = doc.get_node(id)?;
    if node.before().is_some() || node.after().is_some() || !node.is_non_atomic_inline() { return None }
    // With nothing in it but others like it, it stands where the first of them does.
    let mut hold = id;
    while let Some(next) = doc.get_node(hold)?.children.iter().copied().find(|c| doc.get_node(*c).is_some_and(|n| n.is_element())) { hold = next; }
    if hold != id && !empty(doc, id) { return None }
    if hold == id && !node.children.is_empty() { return None }
    let root = node.inline_root_ancestor()?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let at = text.offset_map.layout_range(hold.as_u64())?.start;
    let (x, y, scale) = text_origin(doc, root)?;
    let bare = Rect::new(x, y, x, y);
    if text.text.is_empty() { return Some(bare) }
    let style = text.layout.styles().iter().position(|s| s.brush.id == id)? as u16;
    let line = text.layout.lines().find(|l| l.text_range().contains(&at)).or_else(|| text.layout.lines().last())?;
    let (stand, over, under) = line.span_box(style)?;
    let words: Vec<_> = line.runs().flat_map(|r| r.visual_clusters().collect::<Vec<_>>()).filter(|c| !c.is_hard_line_break()).collect();
    let end = || words.iter().rfind(|c| text.text.get(c.text_range()) != Some(" ")).and_then(|c| Some((c.visual_offset()? + c.advance()) as f64)).unwrap_or(line.metrics().offset as f64);
    let left = words.iter().find(|c| c.text_range().start >= at).and_then(|c| c.visual_offset()).map_or_else(end, |v| v as f64);
    Some(Rect::new(x + left / scale, y + (stand - over.round()) as f64 / scale, x + left / scale, y + (stand + under.round()) as f64 / scale))
}

/// The boxes of an element that flows with the words, such as a <span> or an <a>: one a line, with its padding and border.
fn inline_boxes(doc: &BaseDocument, id: NodeId) -> Option<Vec<Rect>> {
    if let Some(own) = speck(doc, id) { return Some(vec![own]) }
    let whole: Vec<_> = doc.inline_fragment_rects(id)?.collect();
    let mut texts = vec![];
    let mut stack = vec![id];
    while let Some(at) = stack.pop() {
        let node = doc.get_node(at)?;
        // What is lifted out of the line, such as the small words of a <ruby>, is no part of it.
        if at != id && node.is_element() && (!node.is_non_atomic_inline() || matches!(value_of(doc, at, "position").as_str(), "absolute" | "fixed") || value_of(doc, at, "float") != "none") { continue; }
        if node.is_text_node() {
            texts.push(at.as_u64());
        }
        stack.extend(node.children.iter().copied());
    }
    let first = texts.iter().find_map(|t| text_root(doc, NodeId::from_u64(*t))).or_else(|| doc.get_node(id)?.inline_root_ancestor())?;
    let text = first.element_data()?.inline_layout_data.as_ref()?;
    let ranges: Vec<_> = texts.iter().filter_map(|t| text.offset_map.layout_range(*t)).collect();
    let words = run_boxes(doc, first, |r| ranges.iter().any(|own| r.start < own.end && r.end > own.start));
    let style = text.layout.styles().iter().position(|s| s.brush.id == id).map(|at| at as u16);
    if words.is_empty() && style.is_none() {
        return Some(whole.iter().map(|r| Rect::new(r.x, r.y, r.x + r.width, r.y + r.height)).collect());
    }
    let px = |name: &str| value_of(doc, id, name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
    let (up, down) = (px("padding-top") + px("border-top-width"), px("padding-bottom") + px("border-bottom-width"));
    // A line of it that has no words, but a field or a picture, is as tall as its typeface all the same.
    let origin = text_origin(doc, first).zip(style);
    let bare = whole.iter().filter(|r| (r.width > 0.0 || whole.len() == 1) && !words.iter().any(|w| w.y0 < r.y + r.height && w.y1 > r.y)).filter_map(|r| {
        let ((side, top, scale), style) = origin?;
        let line = text.layout.lines().find(|l| { let (m, mid) = (l.metrics(), r.y + r.height / 2.0); top + m.block_min_coord as f64 / scale <= mid && top + m.block_max_coord as f64 / scale > mid })?;
        let (at, over, under) = line.span_box(style).map(|(at, over, under)| (top + at as f64 / scale, over.round() as f64, under.round() as f64))?;
        // Nothing of it is on a line that ends with its first space.
        let m = line.metrics();
        if whole.len() > 1 && r.x + 0.01 >= side + (m.offset + m.advance - m.hanging_advance) as f64 / scale { return None }
        Some(Rect::new(r.x, at - over / scale - up, r.x + r.width, at + under / scale + down))
    }).collect::<Vec<_>>();
    // Across, the engine's own fragment has the padding and any picture in it; up and down it has the whole line.
    Some(words.iter().map(|w| {
        // Lines that are closer than their letters are tall overlap, so the nearest of them.
        let line = whole.iter().filter(|r| w.y0 < r.y + r.height && w.y1 > r.y).min_by(|a, b| { let off = |r: &blitz_dom::BoundingRect| (r.y * 2.0 + r.height - w.y0 - w.y1).abs(); off(a).total_cmp(&off(b)) });
        // But for the space at its end where it wrapped, which takes no room.
        let spare = text_origin(doc, first).and_then(|(_, top, scale)| {
            let mid = (w.y0 + w.y1) / 2.0;
            let line = text.layout.lines().find(|l| top + l.metrics().block_min_coord as f64 / scale <= mid && top + l.metrics().block_max_coord as f64 / scale > mid)?;
            let last = line.runs().last()?.visual_clusters().last()?;
            let range = last.text_range();
            let mine = ranges.iter().any(|own| range.start < own.end && range.end > own.start);
            (mine && text.text.get(range.start..range.end) == Some(" ") && text.offset_map.is_collapsible_space(range.start, ' ')).then_some(last.advance() as f64 / scale)
        }).unwrap_or(0.0);
        let (x0, x1) = line.map_or((w.x0, w.x1), |r| (w.x0.min(r.x), w.x1.max(r.x + r.width - spare)));
        let own = origin.and_then(|((_, top, scale), style)| {
            let mid = (w.y0 + w.y1) / 2.0;
            let line = text.layout.lines().find(|l| top + l.metrics().block_min_coord as f64 / scale <= mid && top + l.metrics().block_max_coord as f64 / scale > mid)?;
            let (at, over, under) = line.span_box(style)?;
            Some((top + (at - over.round()) as f64 / scale, top + (at + under.round()) as f64 / scale))
        });
        // It is as tall as its own typeface, whatever is in it, and takes whole 64ths of a dot across.
        let (y0, y1) = own.unwrap_or((w.y0, w.y1));
        let x1 = x0 + (((x1 - x0) * 64.0 * DENSITY as f64) - 0.01).ceil() / (64.0 * DENSITY as f64);
        Rect::new(x0, y0 - up, x1, y1 + down)
    }).chain(bare).collect())
}

/// The boxes of an element that flows but has a block in it: a line of it is as tall as its typeface, whatever stands on it,
/// and the block is whole.
fn round_blocks(doc: &BaseDocument, id: NodeId) -> Option<Vec<Rect>> {
    let node = doc.get_node(id)?;
    let bare = |name: &str| value_of(doc, id, name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0) == 0.0;
    if value_of(doc, id, "display") != "inline" || is_svg(node) || doc.inline_fragment_rects(id).is_some() || !["padding-top", "padding-bottom", "padding-left", "padding-right", "border-top-width", "border-bottom-width", "border-left-width", "border-right-width"].iter().all(|n| bare(n)) { return None }
    let mut out = vec![];
    for child in node.layout_children.borrow().iter().flatten() {
        let made = doc.get_node(*child)?;
        let own = made.element_data().and_then(|e| e.inline_layout_data.as_ref()).filter(|_| !made.is_element() || made.is_anonymous());
        match own.zip(text_origin(doc, made)).and_then(|(text, at)| Some((text, at, text.layout.root_span_metrics()?))) {
            Some((text, (x, y, scale), face)) => for line in text.layout.lines() {
                let m = line.metrics();
                if m.advance <= 0.0 { continue }
                let (left, over, under) = (m.offset as f64, face.ascent.round() as f64, face.descent.round() as f64);
                out.push(Rect::new(x + left / scale, y + (m.baseline as f64 - over) / scale, x + (left + (m.advance - m.hanging_advance) as f64) / scale, y + (m.baseline as f64 + under) / scale));
            },
            None if value_of(doc, *child, "float") == "none" && !matches!(value_of(doc, *child, "position").as_str(), "absolute" | "fixed") => {
                // It takes the whole width there is, also where the block in it does not.
                let own = rect_of(doc, id)?;
                out.extend(doc.node_client_rects(*child).iter().map(|r| Rect::new(own.x.min(r.x), r.y, (own.x + own.width).max(r.x + r.width), r.y + r.height)));
            }
            None => {}
        }
    }
    (!out.is_empty()).then_some(out)
}

pub fn placed(doc: &BaseDocument, id: NodeId) -> bool {
    if !crate::guest::any() { return true; }
    let mut at = Some(id);
    for _ in 0..10_000 {
        let Some(one) = at else { return true };
        let Some(node) = doc.get_node(one) else { return false };
        at = node.containing_block();
    }
    false
}
/// No length is longer than this in a browser, such as the corners of what is as round as can be: `calc(infinity * 1px)`.
fn bounded(value: String) -> String {
    if !value.contains("e38px") { return value }
    value.split(' ').map(|one| if one.trim_end_matches(',').ends_with("e38px") { one.replace(one.trim_end_matches(',').trim_start_matches('-'), "1.67772e+07px") } else { one.into() }).collect::<Vec<_>>().join(" ")
}
pub fn value_of(doc: &BaseDocument, id: NodeId, name: &str) -> String { if placed(doc, id) { bounded(doc.resolved_style_value(id, name)) } else { String::new() } }
pub fn rect_of(doc: &BaseDocument, id: NodeId) -> Option<blitz_dom::BoundingRect> { if placed(doc, id) { doc.get_client_bounding_rect(id) } else { None } }

/// The page's style sheets as text: those in it, and those it links to on the web.
pub fn sheets(doc: &BaseDocument) -> Vec<(NodeId, String)> {
    find(doc, None, "style, link[rel~=stylesheet]", usize::MAX).into_iter().filter_map(|id| {
        let node = doc.get_node(id)?;
        if &*node.element_data()?.name.local == "style" { return Some((id, text_of(doc, id))) }
        let href = node.attr(LocalName::from("href"))?;
        Some((id, crate::web::sheet(url::Url::parse(href.trim()).ok()?.as_str())?.0))
    }).collect()
}

/// A copy of a node. One of a style sheet has no rules until it is on the page: the engine takes it that it does.
pub fn copy(doc: &mut BaseDocument, id: NodeId) -> NodeId {
    let new = doc.deep_clone_node(id);
    let mut all = vec![new];
    while let Some(id) = all.pop() {
        let Some(node) = doc.get_node_mut(id) else { continue };
        all.extend(node.children.iter());
        if let Some(own) = node.element_data_mut() && matches!(own.special_data, SpecialElementData::Stylesheet(_)) { own.special_data = SpecialElementData::None; }
    }
    new
}
pub fn make(doc: &mut BaseDocument, space: &str, tag: &str) -> NodeId {
    let space = if space.is_empty() { ns!(html) } else { Namespace::from(space) };
    doc.mutate().create_element(QualName::new(None, space, LocalName::from(tag)), Vec::<Attribute>::new())
}

pub fn text_of(doc: &BaseDocument, id: NodeId) -> String {
    match doc.get_node(id) {
        Some(node) => match &node.data {
            NodeData::Text(text) => crate::letters::said(doc, id, &text.content),
            NodeData::Comment { contents } => contents.to_string(),
            _ => { let mut out = String::new(); gather(doc, node, &mut out); out }
        },
        None => String::new(),
    }
}

fn gather(doc: &BaseDocument, node: &Node, out: &mut String) {
    for child in &node.children {
        if let Some(child) = doc.get_node(*child) {
            if let NodeData::Text(text) = &child.data { out.push_str(&crate::letters::said(doc, child.id, &text.content)) } else { gather(doc, child, out) }
        }
    }
}

pub fn set_attribute(doc: &mut BaseDocument, id: NodeId, name: &str, value: Option<&str>) {
    let known = doc.get_node(id).and_then(|n| n.attrs()).and_then(|all| all.iter().find(|a| qualified(&a.name) == name)).map(|a| a.name.clone());
    let name = known.unwrap_or_else(|| html_name(name));
    let mut change = doc.mutate();
    match value {
        Some(value) => change.set_attribute(id, name, value),
        None => change.clear_attribute(id, name),
    }
}

/// Words as a browser writes them in markup.
pub fn escaped(words: &str, quoted: bool) -> String {
    let out = words.replace('&', "&amp;").replace('\u{a0}', "&nbsp;").replace('<', "&lt;").replace('>', "&gt;");
    if quoted { out.replace('"', "&quot;") } else { out }
}

/// A selector for one node, by its place among its neighbours all the way up.
fn way_to(doc: &BaseDocument, id: NodeId) -> String {
    let mut out = String::new();
    let mut at = doc.get_node(id);
    while let Some(node) = at.filter(|n| n.is_element()) {
        let up = node.parent.and_then(|up| doc.get_node(up));
        let place = up.filter(|up| up.is_element()).map(|up| 1 + up.children.iter().take_while(|c| **c != node.id).filter(|c| doc.get_node(**c).is_some_and(|n| n.is_element())).count());
        out = match place { Some(place) => format!(">:nth-child({place}){out}"), None => format!(":root{out}") };
        at = up;
    }
    if out.is_empty() { ":root".into() } else { out }
}

type Selectors = std::rc::Rc<selectors::SelectorList<style::selector_parser::SelectorImpl>>;

/// A selector as the engine reads it, or nothing for one that it can't. The same few are asked about again and again.
fn selector_of(doc: &BaseDocument, selector: &str) -> Option<Selectors> {
    thread_local! { static KNOWN: std::cell::RefCell<HashMap<String, Option<Selectors>>> = Default::default(); }
    KNOWN.with_borrow_mut(|known| {
        if let Some(own) = known.get(selector) { return own.clone(); }
        if known.len() > 4000 { known.clear(); }
        let own = doc.try_parse_selector_list(selector).ok().map(std::rc::Rc::new);
        known.insert(selector.into(), own.clone());
        own
    })
}
pub fn matches(doc: &BaseDocument, id: NodeId, selector: &str) -> bool { selector_of(doc, selector).is_some_and(|own| doc.get_node(id).is_some_and(|n| n.matches_selector_raw(&own))) }
pub fn closest(doc: &BaseDocument, id: NodeId, selector: &str) -> Option<NodeId> { selector_of(doc, selector).and_then(|own| doc.get_node(id)?.closest_raw(&own)) }

/// What a selector is about inside a node, or on the page, in order: the first so many. The engine's own way there counts through
/// a node's neighbours at every step.
pub fn find(doc: &BaseDocument, inside: Option<NodeId>, selector: &str, most: usize) -> Vec<NodeId> { find_in(doc, None, inside, selector, most) }
pub fn find_in(doc: &BaseDocument, folds: Option<&crate::shadow::Folds>, inside: Option<NodeId>, selector: &str, most: usize) -> Vec<NodeId> {
    let root = inside.unwrap_or(doc.root_node().id);
    // The engine takes `:scope` for the top of the page, so where the node is gets written out.
    let own = selector.contains(":scope").then(|| selector.replace(":scope", &way_to(doc, root)));
    let Some(list) = selector_of(doc, own.as_deref().unwrap_or(selector)) else { return vec![] };
    let mut stack = vec![root];
    let mut out = vec![];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else { continue };
        if id != root && node.matches_selector_raw(&list) { out.push(id); if out.len() == most { break } }
        match folds { Some(own) => stack.extend(own.children(doc, id).into_iter().rev()), None => stack.extend(node.children.iter().rev().copied()) }
    }
    out
}
