//! The documents a page is made of (the page, and one in each of its iframes), and what script can ask of them.
//! Every function here is one the page's DOM in `dom.js` calls.
use std::collections::HashMap;
use std::sync::Arc;

use blitz_dom::node::NodeData;
use blitz_dom::{
    Attribute, BaseDocument, DocumentConfig, LocalName, Namespace, Node, NodeId, QualName, ns,
};
use blitz_html::{HtmlDocument, HtmlProvider};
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
];

/// What an iframe held, as a drawing.
struct Drawn(anyrender::Scene);
impl blitz_dom::Widget for Drawn {
    fn paint(&mut self, _: &mut dyn anyrender::RenderContext, _: &blitz_dom::node::ComputedStyles, _: u32, _: u32, _: f64) -> anyrender::Scene {
        self.0.clone()
    }
}

#[derive(Clone, Copy)]
struct Place {
    parent: usize,
    node: NodeId,
}

pub struct Pages {
    main: HtmlDocument,
    frames: Vec<Place>,
    dirty: bool,
    dressed: bool,
    /// What stands in for the parts of CSS that the engine leaves out, for each page.
    fits: HashMap<usize, Fits>,
    /// The style a part of a drawing had before the page's own was written on it.
    undressed: HashMap<(usize, NodeId), Option<String>>,
    pub width: u32,
    pub height: u32,
}

pub fn html_name(name: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(name))
}

impl Pages {
    pub fn new(html: &str, net: Arc<dyn NetProvider>, width: u32, height: u32) -> Self {
        fit::allow();
        let main = HtmlDocument::from_html(
            html,
            DocumentConfig {
                viewport: Some(viewport(width, height)),
                base_url: Some("file:///".into()),
                net_provider: Some(net),
                html_parser_provider: Some(Arc::new(HtmlProvider)),
                font_ctx: Some(crate::fonts::installed()),
                ..Default::default()
            },
        );
        Self { main, frames: vec![], dirty: true, dressed: false, fits: HashMap::new(), undressed: HashMap::new(), width, height }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.main.set_viewport(viewport(width, height));
        self.dirty = true;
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

    /// Something was changed: the layout is worked out again when next asked for.
    pub fn change<R>(&mut self, page: usize, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        self.undress();
        self.dirty = true;
        if let Some(own) = self.fits.get_mut(&page) {
            own.stale = true;
        }
        self.with(page, act)
    }

    /// The same, where all that changes is one node and what is in it.
    pub fn change_in<R>(&mut self, page: usize, id: NodeId, act: impl FnOnce(&mut BaseDocument) -> R) -> Option<R> {
        self.undress();
        self.dirty = true;
        self.fits.entry(page).or_default().touched.push(id);
        self.with(page, act)
    }

    /// Takes a node out of its place. If script had laid it over the page, nothing else is any different.
    pub fn lift(&mut self, page: usize, id: NodeId) {
        let fits = self.fits.remove(&page).unwrap_or_default();
        let over = !self.dirty && self.with(page, |doc| fits.over(doc, id).is_some()).unwrap_or(false);
        self.fits.insert(page, fits);
        if over { self.change_in(page, id, |doc| doc.mutate().remove_node(id)) } else { self.change(page, |doc| doc.mutate().remove_node(id)) };
    }

    /// Script made this node.
    pub fn made(&mut self, page: usize, id: NodeId) {
        self.fits.entry(page).or_default().made.insert(id);
    }

    pub fn settle(&mut self) {
        if self.dirty {
            self.main.resolve_at_frame_time();
            // A frame takes its size from its element, and what it holds can only be laid out after that.
            for page in 0..=self.frames.len() {
                self.fit(page);
            }
            self.dirty = false;
        }
    }

    fn fit(&mut self, page: usize) {
        let mut own = self.fits.remove(&page).unwrap_or_default();
        let (moved, fresh) = self.with(page, |doc| own.moved(doc)).unwrap_or_default();
        if moved {
            if self.with(page, |doc| own.clear(doc)) == Some(true) || fresh {
                self.main.resolve_at_frame_time();
            }
            for find in [fit::from_style, fit::widest, fit::columns, fit::snug, fit::from_lines] {
                let changed = self.with(page, |doc| {
                    let all = find(doc, &mut own.work);
                    let any = !all.is_empty();
                    own.put(doc, all);
                    any
                });
                if changed == Some(true) {
                    self.main.resolve_at_frame_time();
                }
            }
        }
        self.fits.insert(page, own);
    }

    fn fix(&self, page: usize, id: NodeId) -> Option<&Fix> {
        self.fits.get(&page).and_then(|own| own.fixes.get(&id))
    }

    fn undress(&mut self) {
        if !self.dressed {
            return;
        }
        self.dressed = false;
        for ((page, node), style) in std::mem::take(&mut self.undressed) {
            self.with(page, |doc| {
                if doc.get_node(node).is_some() {
                    let mut change = doc.mutate();
                    match style {
                        Some(style) => change.set_attribute(node, html_name("style"), &style),
                        None => change.clear_attribute(node, html_name("style")),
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
                let roots: Vec<NodeId> = doc.query_selector_all("svg").map(|all| all.to_vec()).unwrap_or_default();
                for root in roots {
                    if doc.get_node(root).and_then(|n| n.parent).and_then(|p| doc.get_node(p)).is_some_and(is_svg) {
                        continue;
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
                        for name in PAINT {
                            let value = doc.resolved_style_value(id, name);
                            if !value.is_empty() {
                                style.push_str(&format!("{name}:{value};"));
                            }
                        }
                        let mark = node.attr(LocalName::from("id")).is_none().then(|| format!("{MARK}{}", id.as_u64()));
                        todo.push((id, own, style, mark));
                    }
                }
                let mut change = doc.mutate();
                let mut kept = vec![];
                for (id, own, style, mark) in todo {
                    change.set_attribute(id, html_name("style"), &style);
                    if let Some(mark) = mark {
                        change.set_attribute(id, html_name("id"), &mark);
                    }
                    kept.push((id, own));
                }
                kept
            });
            for (id, own) in kept.unwrap_or_default() {
                self.undressed.insert((page, id), own);
                wrote = true;
            }
        }
        if wrote {
            self.dirty = true;
            self.settle();
        }
    }

    pub fn attribute(&mut self, page: usize, id: NodeId, name: &str) -> Option<String> {
        if name == "style"
            && let Some(own) = self.undressed.get(&(page, id))
        {
            return own.clone();
        }
        self.with(page, |doc| {
            let found = doc.get_node(id)?.attrs()?.iter().find(|a| qualified(&a.name) == name).map(|a| a.value.to_string())?;
            ((name != "id" || !found.starts_with(MARK)) && name != FIT).then_some(found)
        })?
    }

    pub fn attribute_names(&mut self, page: usize, id: NodeId) -> Vec<String> {
        let bare = matches!(self.undressed.get(&(page, id)), Some(None));
        self.with(page, |doc| {
            let attrs = doc.get_node(id).and_then(|n| n.attrs()).unwrap_or(&[]);
            attrs.iter().filter(|a| &*a.name.local != FIT && !(&*a.name.local == "id" && a.value.starts_with(MARK)) && !(bare && &*a.name.local == "style")).map(|a| qualified(&a.name)).collect()
        })
        .unwrap_or_default()
    }

    pub fn style(&mut self, page: usize, id: NodeId, name: &str, pseudo: &str) -> String {
        self.settle();
        if let Some(fix) = self.fix(page, id) {
            let ours = match pseudo { "before" => !fix.before.is_empty(), "after" => !fix.after.is_empty(), _ => false };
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
            let value = doc.resolved_style_value(id, name);
            Some(match name {
                "font-family" => quoted(&value),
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
        self.settle();
        let drawn = self.with(page, |doc| doc.get_node(id).is_some_and(|n| is_svg(n) && drawing_of(doc, id) != Some(id))).unwrap_or(false);
        if drawn {
            self.dress();
            return self.with(page, |doc| shape_box(doc, id).map(flat).unwrap_or_default()).unwrap_or_default();
        }
        let nudge = self.nudge(page, id);
        let round = self.fix(page, id).filter(|f| f.spaced()).is_some();
        let part = self.part(page, id);
        if let Some(part) = part {
            return self.with(page, |doc| flat(turned(doc, id, part))).unwrap_or_default();
        }
        self.with(page, |doc| {
            let Some(node) = doc.get_node(id) else { return vec![] };
            if !node.is_element() || !node.has_boxes() {
                return vec![];
            }
            let mut rects = inline_boxes(doc, id).unwrap_or_else(|| {
                doc.node_client_rects(id).iter().map(|r| Rect::new(r.x, r.y, r.x + r.width, r.y + r.height)).collect()
            });
            for r in &mut rects {
                *r = Rect::new(r.x0 + nudge[0], r.y0 + nudge[1], r.x1 + nudge[2], r.y1 + nudge[3]);
            }
            if round && let Some(last) = rects.len().checked_sub(1) {
                let px = |name: &str| doc.resolved_style_value(id, name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
                rects[0].x0 += px("margin-left");
                rects[last].x1 -= px("margin-right");
            }
            rects.into_iter().flat_map(|r| flat(turned(doc, id, r))).collect()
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
        self.settle();
        let inside = self.with(page, |doc| doc.get_node(id).and_then(|n| n.parent).filter(|p| doc.get_node(*p).is_some_and(is_svg))).flatten();
        if let Some(parent) = inside {
            return self.boxes(page, parent);
        }
        self.with(page, |doc| text_boxes(doc, id, from, to).into_iter().flat_map(|r| flat(turned(doc, id, r))).collect()).unwrap_or_default()
    }

    /// offset left, top, width, height; client left, top, width, height; scroll width, height.
    pub fn metrics(&mut self, page: usize, id: NodeId) -> Vec<f64> {
        self.settle();
        let part = self.part(page, id);
        let (nudge, spaced) = (self.nudge(page, id), self.fix(page, id).is_some_and(|f| f.spaced()));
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
            let border = node.unrounded_layout().border;
            let inside = |all: f64, a: f32, b: f32, own: f64| if own == 0.0 { 0.0 } else { whole(all - a as f64 - b as f64) };
            let (wide, tall) = (inside(at.width, border.left, border.right, node.client_width() as f64), inside(at.height, border.top, border.bottom, node.client_height() as f64));
            // What spills out: the engine counts boxes, and a browser the letters as well.
            let (over_x, over_y) = (node.scroll_width() as f64 - node.client_width() as f64, node.scroll_height() as f64 - node.client_height() as f64);
            let mut spill = [if over_x >= 1.0 { wide + over_x.round() } else { wide }, if over_y >= 1.0 { tall + over_y.round() } else { tall }];
            if inline.is_none() && let Some(own) = doc.get_client_bounding_rect(id) {
                let low = lowest(doc, id, true) - own.y - border.top as f64;
                spill[1] = spill[1].max(whole(low));
            }
            let mut out = vec![whole(at.x), whole(at.y), whole(at.width), whole(at.height), border.left as f64, border.top as f64, wide, tall, spill[0], spill[1]];
            if Some(id) == root {
                let (width, height) = doc.viewport().logical_size();
                let low = body.and_then(|b| doc.get_node(b)).map(|b| b.scroll_height() as f64 + b.final_layout().location.y as f64 + b.final_layout().margin.bottom as f64).unwrap_or(0.0);
                out[6] = width as f64;
                out[7] = height as f64;
                out[8] = out[8].max(width as f64);
                out[9] = out[9].max(height as f64).max(low.round());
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
    fn flatten(&mut self) {
        let mut order: Vec<usize> = (1..=self.frames.len()).collect();
        order.sort_by_key(|page| std::cmp::Reverse(self.chain(*page).len()));
        for page in order {
            let drawn = self.with(page, |doc| {
                let (w, h) = doc.viewport().logical_size();
                let (w, h) = ((w * DENSITY).round() as u32, (h * DENSITY).round() as u32);
                let mut scene = anyrender::Scene::new();
                anyrender::PaintScene::push_clip_layer(&mut scene, peniko::Fill::NonZero, Affine::IDENTITY, &Rect::new(0.0, 0.0, w as f64, h as f64));
                blitz_paint::paint_scene(&mut scene, doc, 1.0, w, h, 0, 0);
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

    /// Draws the page as it stands. `width` and `height` are in the page's pixels.
    pub fn picture(&mut self, width: u32, height: u32) -> (u32, u32, Vec<u8>) {
        use anyrender::{ImageRenderer, PaintScene};
        self.resize(width, height);
        self.dress();
        self.flatten();
        let (w, h) = ((width as f32 * DENSITY) as u32, (height as f32 * DENSITY) as u32);
        let mut pixels = vec![];
        let mut renderer = anyrender_vello_cpu::VelloCpuImageRenderer::new(w, h);
        renderer.render_to_vec(
            |scene| {
                scene.fill(peniko::Fill::NonZero, Affine::IDENTITY, blitz_dom::util::Color::WHITE, None, &Rect::new(0.0, 0.0, w as f64, h as f64), anyrender::AntiAliasing::default());
                blitz_paint::paint_scene(scene, &mut self.main, 1.0, w, h, 0, 0);
            },
            &mut pixels,
        );
        (w, h, pixels)
    }
}

fn viewport(width: u32, height: u32) -> Viewport {
    Viewport::new((width as f32 * DENSITY) as u32, (height as f32 * DENSITY) as u32, DENSITY, ColorScheme::Light)
}

/// A length that came out of the layout, in the 64ths of a dot that a browser counts in.
fn in_parts(length: &str) -> String {
    const PART: f64 = 64.0 * DENSITY as f64;
    let Some(own) = length.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()).filter(|v| (v * PART).fract().abs() > 0.01) else { return length.into() };
    let own = (own * PART).floor() / PART;
    let places = 5usize.saturating_sub((own.abs().max(1.0)).log10() as usize);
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
fn drawing_of(doc: &BaseDocument, id: NodeId) -> Option<NodeId> {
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
fn turned(doc: &BaseDocument, id: NodeId, rect: Rect) -> Rect {
    let mut corners = [(rect.x0, rect.y0), (rect.x1, rect.y0), (rect.x1, rect.y1), (rect.x0, rect.y1)].map(|(x, y)| Point::new(x, y));
    let (mut at, mut any) = (Some(id), false);
    while let Some(id) = at {
        let Some(node) = doc.get_node(id) else { break };
        if node.is_element()
            && let Some(turn) = node.transform()
            && let Some(own) = doc.get_client_bounding_rect(id)
        {
            let c = turn.as_coeffs();
            let scale = DENSITY as f64;
            let turn = Affine::new([c[0], c[1], c[2], c[3], c[4] / scale, c[5] / scale]);
            for corner in &mut corners {
                let moved = turn * Point::new(corner.x - own.x, corner.y - own.y);
                *corner = Point::new(moved.x + own.x, moved.y + own.y);
            }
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
    if !node.element_data().is_some_and(|e| matches!(&*e.name.local, "tr" | "tbody" | "thead" | "tfoot")) {
        return None;
    }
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
                    let Some(r) = doc.get_client_bounding_rect(at) else { continue };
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
    let (own, whole) = (cells(node, true).or_else(|| cells(node, false))?, cells(table, false)?);
    Some(Rect::new(whole.x0, own.y0, whole.x1, own.y1))
}

/// How far the typeface of an element's first words goes above and below the line they stand on, in dots.
pub fn typeface(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    let (root, wanted) = first_words(doc, id)?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let font = text.layout.lines().flat_map(|line| line.runs()).find(|run| run.text_range().start < wanted.end && run.text_range().end > wanted.start).map(|run| *run.font_metrics())?;
    Some((font.ascent.round() as f64, font.descent.round() as f64))
}

/// The same for an element with no words in it, from the font it would use.
pub fn face(doc: &BaseDocument, id: NodeId) -> Option<(f64, f64)> {
    let layout = doc.get_node(id)?.element_data()?.text_input_data()?.editor.try_layout()?;
    let line = layout.lines().next()?;
    if let Some(run) = line.runs().next() {
        return Some((run.font_metrics().ascent.round() as f64, run.font_metrics().descent.round() as f64));
    }
    let own = line.metrics();
    Some(((own.baseline - own.block_min_coord) as f64, (own.block_max_coord - own.baseline) as f64))
}

/// How far down the page the last line of words in an element stands, or the first.
pub fn stands_on(doc: &BaseDocument, id: NodeId, last: bool) -> Option<f64> {
    fn roots(doc: &BaseDocument, id: NodeId, out: &mut Vec<NodeId>) {
        let Some(node) = doc.get_node(id) else { return };
        if node.element_data().and_then(|e| e.inline_layout_data.as_ref()).is_some_and(|t| !t.text.is_empty()) {
            out.push(id);
            return;
        }
        let made = node.layout_children.borrow();
        for child in made.as_ref().map(|all| all.to_vec()).unwrap_or_default() {
            roots(doc, child, out);
        }
    }
    let mut all = vec![];
    roots(doc, id, &mut all);
    let root = doc.get_node(*if last { all.last() } else { all.first() }?)?;
    let (_, top, scale) = text_origin(doc, root)?;
    let text = root.element_data()?.inline_layout_data.as_ref()?;
    let line = if last { text.layout.lines().last() } else { text.layout.lines().next() }?;
    Some(top + line.metrics().baseline as f64 / scale)
}

/// How far a font's letters go below the line, for each dot of its size.
#[cfg(target_os = "linux")]
pub fn below(doc: &BaseDocument, id: NodeId) -> Option<f64> {
    let text = doc.get_node(id)?.element_data()?.inline_layout_data.as_ref()?;
    text.layout.lines().next()?.runs().next().map(|run| run.font_metrics().descent as f64 / run.font_size() as f64)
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
    let at = doc.get_client_bounding_rect(root.id)?;
    let layout = root.unrounded_layout();
    Some((
        at.x + (layout.border.left + layout.padding.left) as f64,
        at.y + (layout.border.top + layout.padding.top + text.block_offset) as f64,
        text.layout.scale() as f64,
    ))
}

fn side(doc: &BaseDocument, id: NodeId, name: &str) -> f64 {
    doc.resolved_style_value(id, name).trim_end_matches("px").parse().unwrap_or(0.0)
}

/// How far down the letters in an element reach, on the page.
fn lowest(doc: &BaseDocument, id: NodeId, first: bool) -> f64 {
    let none = f64::NEG_INFINITY;
    let Some(node) = doc.get_node(id) else { return none };
    if !first && node.is_element() && (doc.resolved_style_value(id, "overflow-y") != "visible" || is_svg(node)) {
        return none;
    }
    let mut out = none;
    if node.element_data().is_some_and(|e| e.inline_layout_data.is_some()) {
        out = run_boxes(doc, node, |_| true).iter().fold(none, |low, r| low.max(r.y1));
    }
    let made = node.layout_children.borrow().as_ref().map(|all| all.to_vec()).unwrap_or_default();
    made.into_iter().fold(out, |low, child| low.max(lowest(doc, child, false)))
}

fn text_boxes(doc: &BaseDocument, id: NodeId, from: usize, to: usize) -> Vec<Rect> {
    let Some(root) = text_root(doc, id) else { return vec![] };
    let Some(text) = root.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { return vec![] };
    let map = &text.offset_map;
    let (Some(a), Some(b)) = (map.layout_offset(id.as_u64(), from), map.layout_offset(id.as_u64(), to)) else { return vec![] };
    run_boxes(doc, root, |range| range.start < b && range.end > a)
}

fn text_root(doc: &BaseDocument, id: NodeId) -> Option<&Node> {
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

/// One box a line round the words that are wanted: as wide as they are, as tall as their typeface.
fn run_boxes(doc: &BaseDocument, root: &Node, wanted: impl Fn(std::ops::Range<usize>) -> bool) -> Vec<Rect> {
    let Some((x, y, scale)) = text_origin(doc, root) else { return vec![] };
    let Some(text) = root.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { return vec![] };
    let mut out = vec![];
    for line in text.layout.lines() {
        let metrics = line.metrics();
        let mut found: Option<Rect> = None;
        let end = line.text_range().end;
        for run in line.runs() {
            let font = run.font_metrics();
            for cluster in run.visual_clusters() {
                let range = cluster.text_range();
                if !wanted(range.start..range.end) || cluster.is_hard_line_break() {
                    continue;
                }
                // A space at the end of a line that wrapped takes no room.
                if text.text.get(range.start..end).is_some_and(|rest| rest.chars().all(|c| c == ' ')) && text.offset_map.is_collapsible_space(range.start, ' ') {
                    continue;
                }
                let Some(left) = cluster.visual_offset() else { continue };
                let (left, wide) = (left as f64, cluster.advance() as f64);
                let own = Rect::new(left, (metrics.baseline - font.ascent.round()) as f64, left + wide, (metrics.baseline + font.descent.round()) as f64);
                found = Some(found.map_or(own, |all| all.union(own)));
            }
        }
        if let Some(r) = found {
            out.push(Rect::new(x + r.x0 / scale, y + r.y0 / scale, x + r.x1 / scale, y + r.y1 / scale));
        }
    }
    out
}

/// The boxes of an element that flows with the words, such as a <span> or an <a>: one a line, with its padding and border.
fn inline_boxes(doc: &BaseDocument, id: NodeId) -> Option<Vec<Rect>> {
    let whole: Vec<_> = doc.inline_fragment_rects(id)?.collect();
    let mut texts = vec![];
    let mut stack = vec![id];
    while let Some(at) = stack.pop() {
        let node = doc.get_node(at)?;
        if node.is_text_node() {
            texts.push(at.as_u64());
        }
        stack.extend(node.children.iter().copied());
    }
    let first = texts.iter().find_map(|t| text_root(doc, NodeId::from_u64(*t)))?;
    let text = first.element_data()?.inline_layout_data.as_ref()?;
    let ranges: Vec<_> = texts.iter().filter_map(|t| text.offset_map.layout_range(*t)).collect();
    let words = run_boxes(doc, first, |r| ranges.iter().any(|own| r.start < own.end && r.end > own.start));
    if words.is_empty() {
        return Some(whole.iter().map(|r| Rect::new(r.x, r.y, r.x + r.width, r.y + r.height)).collect());
    }
    let px = |name: &str| doc.resolved_style_value(id, name).trim_end_matches("px").parse::<f64>().unwrap_or(0.0);
    let (up, down) = (px("padding-top") + px("border-top-width"), px("padding-bottom") + px("border-bottom-width"));
    // Across, the engine's own fragment has the padding and any picture in it; up and down it has the whole line.
    Some(words.iter().map(|w| {
        let line = whole.iter().find(|r| w.y0 < r.y + r.height && w.y1 > r.y);
        let (x0, x1) = line.map_or((w.x0, w.x1), |r| (w.x0.min(r.x), w.x1.max(r.x + r.width)));
        Rect::new(x0, w.y0 - up, x1, w.y1 + down)
    }).collect())
}

/// The box of one part of a drawing, where it is on the page.
fn shape_box(doc: &BaseDocument, id: NodeId) -> Option<Rect> {
    let root = drawing_of(doc, id)?;
    let node = doc.get_node(root)?;
    let blitz_dom::node::ImageData::Svg(svg) = node.element_data()?.image_data()? else { return None };
    let name = doc.get_node(id)?.attr(LocalName::from("id"))?;
    fn find<'a>(group: &'a usvg::Group, name: &str) -> Option<&'a usvg::Node> {
        for node in group.children() {
            if node.id() == name {
                return Some(node);
            }
            if let usvg::Node::Group(inner) = node
                && let Some(found) = find(inner, name)
            {
                return Some(found);
            }
        }
        None
    }
    /// The box in the part's own directions, before it is turned: a browser turns the box, and not what is in it.
    fn own_box(node: &usvg::Node, scale: f32) -> Option<usvg::Rect> {
        match node {
            usvg::Node::Group(group) => group.children().iter().filter_map(|child| {
                let own = own_box(child, scale)?;
                match child { usvg::Node::Group(inner) => own.transform(inner.transform()), _ => Some(own) }
            }).reduce(|a, b| usvg::Rect::from_ltrb(a.left().min(b.left()), a.top().min(b.top()), a.right().max(b.right()), a.bottom().max(b.bottom())).unwrap_or(a)),
            usvg::Node::Text(text) => {
                let own = text.bounding_box();
                let Some(line) = text.chunks().first().and_then(|c| c.y()).filter(|y| *y > own.top() && *y < own.bottom()) else { return Some(own) };
                let turn = text.abs_transform();
                let dots = scale * DENSITY * (turn.sx * turn.sx + turn.ky * turn.ky).sqrt();
                let (above, below) = whole_dots((line - own.top()) * dots, (own.bottom() - line) * dots);
                usvg::Rect::from_ltrb(own.left(), line - above / dots, own.right(), line + below / dots)
            }
            other => other.bounding_box(),
        }
    }
    let part = find(svg.tree.root(), name)?;
    let (at, layout) = (doc.get_client_bounding_rect(root)?, node.unrounded_layout());
    let (left, top) = ((layout.border.left + layout.padding.left) as f64, (layout.border.top + layout.padding.top) as f64);
    let wide = at.width as f32 - layout.border.left - layout.border.right - layout.padding.left - layout.padding.right;
    let tall = at.height as f32 - layout.border.top - layout.border.bottom - layout.padding.top - layout.padding.bottom;
    let fit = svg.viewport_transform(wide, tall);
    let own = own_box(part, fit.sx.abs())?.transform(part.abs_transform())?.transform(fit)?;
    let rect = Rect::new(own.left() as f64 + at.x + left, own.top() as f64 + at.y + top, own.right() as f64 + at.x + left, own.bottom() as f64 + at.y + top);
    Some(turned(doc, root, rect))
}

/// A typeface's height above and below the line in whole dots. On Linux Chrome moves one from above to below where
/// rounding would have cut letters off.
fn whole_dots(above: f32, below: f32) -> (f32, f32) {
    let (up, down) = (above.round(), below.round());
    if cfg!(target_os = "linux") && down < below && up >= 1.0 { (up - 1.0, down + 1.0) } else { (up, down) }
}

pub fn make(doc: &mut BaseDocument, space: &str, tag: &str) -> NodeId {
    let space = if space.is_empty() { ns!(html) } else { Namespace::from(space) };
    doc.mutate().create_element(QualName::new(None, space, LocalName::from(tag)), Vec::<Attribute>::new())
}

pub fn text_of(doc: &BaseDocument, id: NodeId) -> String {
    match doc.get_node(id) {
        Some(node) => match &node.data {
            NodeData::Text(text) => text.content.to_string(),
            NodeData::Comment { .. } => String::new(),
            _ => { let mut out = String::new(); gather(doc, node, &mut out); out }
        },
        None => String::new(),
    }
}

fn gather(doc: &BaseDocument, node: &Node, out: &mut String) {
    for child in &node.children {
        if let Some(child) = doc.get_node(*child) {
            if let NodeData::Text(text) = &child.data { out.push_str(&text.content) } else { gather(doc, child, out) }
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

/// Markup without what was put on it here.
pub fn bare(mut html: String) -> String {
    let start = format!(" {FIT}=\"");
    while let Some(at) = html.find(&start) {
        let end = html[at + start.len()..].find('"').map_or(html.len(), |end| at + start.len() + end + 1);
        html.replace_range(at..end, "");
    }
    html
}
