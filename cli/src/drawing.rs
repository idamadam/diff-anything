//! Where the parts of an inline `<svg>` are, by the rules a browser has for them: a shape's box leaves out its line,
//! and text is measured in the font's own line height rather than its ink.
use blitz_dom::{BaseDocument, LocalName, Node, NodeId};
use blitz_dom::node::{ImageData, NodeData, SvgImageData};
use kurbo::{Affine, Point, Rect};
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};

use crate::dom::{drawing_of, is_svg, turned};

/// The inside of a drawing on the page: what it holds, and what puts that on the page.
struct Sheet<'a> {
    doc: &'a BaseDocument,
    root: NodeId,
    svg: &'a SvgImageData,
    fit: Affine,
}

fn affine(t: usvg::Transform) -> Affine {
    Affine::new([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty].map(f64::from))
}
fn rect(r: usvg::Rect) -> Rect {
    Rect::new(r.left() as f64, r.top() as f64, r.right() as f64, r.bottom() as f64)
}
/// Unlike `Rect::union`, counts a box with no width or no height.
fn join(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Rect::new(a.x0.min(b.x0), a.y0.min(b.y0), a.x1.max(b.x1), a.y1.max(b.y1))),
        (a, b) => a.or(b),
    }
}
/// How much bigger text comes out than it was asked for, as Chrome reckons it.
fn growth(t: Affine) -> f64 {
    let c = t.as_coeffs();
    ((c[0] * c[0] + c[1] * c[1] + c[2] * c[2] + c[3] * c[3]) / 2.0).sqrt()
}
fn name_of(doc: &BaseDocument, id: NodeId) -> Option<&str> {
    doc.get_node(id)?.attr(LocalName::from("id"))
}
fn tag(node: &Node) -> &str {
    node.element_data().map_or("", |e| &*e.name.local)
}

fn find<'a>(group: &'a usvg::Group, name: &str) -> Option<&'a usvg::Node> {
    group.children().iter().find_map(|node| match node {
        node if node.id() == name => Some(node),
        usvg::Node::Group(inner) => find(inner, name),
        _ => None,
    })
}

/// A stretch of words on one line, from one text node.
struct Words {
    node: NodeId,
    /// Bytes of the text node, and where each is along the line.
    letters: Vec<(std::ops::Range<usize>, f64, f64)>,
    line: Affine,
    up: f64,
    down: f64,
}
impl Words {
    fn between(&self, from: usize, to: usize) -> Option<Rect> {
        let inside = self.letters.iter().filter(|(range, ..)| range.start < to && range.end > from);
        let (x0, x1) = inside.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (_, x0, x1)| (a.min(*x0), b.max(*x1)));
        (x1 >= x0).then(|| self.line.transform_rect_bbox(Rect::new(x0, -self.up, x1, self.down)))
    }
}

impl<'a> Sheet<'a> {
    fn of(doc: &'a BaseDocument, id: NodeId) -> Option<Self> {
        let root = drawing_of(doc, id)?;
        let node = doc.get_node(root)?;
        let ImageData::Svg(svg) = node.element_data()?.image_data()? else { return None };
        let (at, layout) = (doc.get_client_bounding_rect(root)?, node.unrounded_layout());
        let (edge, pad) = (layout.border, layout.padding);
        let fit = svg.viewport_transform(at.width as f32 - edge.left - edge.right - pad.left - pad.right, at.height as f32 - edge.top - edge.bottom - pad.top - pad.bottom);
        let fit = Affine::translate((at.x + (edge.left + pad.left) as f64, at.y + (edge.top + pad.top) as f64)) * affine(fit);
        Some(Self { doc, root, svg, fit })
    }

    /// The box of what a node draws, in its own units.
    fn own(&self, node: &usvg::Node) -> Option<Rect> {
        match node {
            usvg::Node::Group(group) => group.children().iter().fold(None, |sum, child| {
                let turn = if let usvg::Node::Group(inner) = child { affine(inner.transform()) } else { Affine::IDENTITY };
                join(sum, self.own(child).map(|r| turn.transform_rect_bbox(r)))
            }),
            usvg::Node::Path(path) => path.bounding_box().map(rect),
            usvg::Node::Image(image) => Some(rect(image.bounding_box())),
            usvg::Node::Text(text) => {
                let all = self.words(text);
                all.iter().fold(None, |sum, w| join(sum, w.between(0, usize::MAX))).or(Some(rect(text.bounding_box())))
            }
        }
    }

    fn words(&self, text: &usvg::Text) -> Vec<Words> {
        // The letters as the page has them, to be matched with the ones that were drawn: runs of spaces were not.
        let mut page: Vec<(NodeId, std::ops::Range<usize>, char)> = vec![];
        let Some(id) = self.doc.get_element_by_id(text.id()).filter(|id| self.doc.get_node(*id).is_some_and(is_svg)) else { return vec![] };
        letters(self.doc, id, &mut page);
        let grown = growth(self.fit * affine(text.abs_transform()));
        let (mut out, mut at) = (Vec::<Words>::new(), 0);
        for span in text.layouted() {
            let Some((size, font)) = span.positioned_glyphs.first().and_then(|g| Some((g.font_size() as f64, self.svg.tree.font(g.font)?))) else { continue };
            let Ok(face) = skrifa::FontRef::from_index(font.as_bytes(), font.index) else { continue };
            let metrics = face.metrics(Size::new((size * grown) as f32), LocationRef::default());
            let (mut up, mut down) = ((metrics.ascent as f64).round(), (-metrics.descent as f64).round());
            // Chrome on Linux moves the line up a pixel rather than cut off a tail.
            if cfg!(target_os = "linux") && down < -metrics.descent as f64 && up >= 1.0 {
                (up, down) = (up - 1.0, down + 1.0);
            }
            let (up, down) = (up / grown, down / grown);
            for glyph in &span.positioned_glyphs {
                let Some(font) = self.svg.tree.font(glyph.font) else { continue };
                let Ok(face) = skrifa::FontRef::from_index(font.as_bytes(), font.index) else { continue };
                let axes = face.axes().location(span.variations.iter().map(|v| (skrifa::Tag::new(&v.tag), v.value)));
                let id = skrifa::GlyphId::new(glyph.id.0 as u32);
                let wide = face.glyph_metrics(Size::new(size as f32), &axes).advance_width(id).unwrap_or(0.0) as f64;
                let c = affine(glyph.transform()).as_coeffs();
                let unit = (c[0] * c[0] + c[1] * c[1]).sqrt().max(1e-9);
                let place = Affine::new([c[0] / unit, c[1] / unit, c[2] / unit, c[3] / unit, c[4], c[5]]);
                // Which letters it draws.
                let mut drawn = vec![];
                for letter in glyph.text.chars() {
                    let same = |c: char| c == letter || (letter == ' ' && c.is_whitespace());
                    if let Some(step) = page[at..].iter().position(|(_, _, c)| same(*c)).filter(|step| page[at..at + step].iter().all(|(_, _, c)| c.is_whitespace())) {
                        drawn.push(page[at + step].clone());
                        at += step + 1;
                    }
                }
                let Some((node, ..)) = drawn.first().cloned() else { continue };
                let spaced = self.doc.get_node(node).and_then(|n| n.parent).map(|p| self.doc.resolved_style_value(p, "letter-spacing"));
                let wide = wide + spaced.and_then(|s| s.strip_suffix("px")?.parse::<f64>().ok()).unwrap_or(0.0);
                let near = out.last().filter(|w| w.node == node).map(|w| w.line.inverse() * Point::new(c[4], c[5])).filter(|p| p.y.abs() < 0.01 && p.x > -size && c[1].abs() < 1e-6);
                if near.is_none() {
                    out.push(Words { node, letters: vec![], line: place, up, down });
                }
                let words = out.last_mut().unwrap();
                let start = near.map_or(0.0, |p| p.x);
                // The letter before ends where this one starts, which has their kerning in it.
                if let Some((_, _, end)) = words.letters.last_mut().filter(|(_, _, end)| (*end - start).abs() < size / 2.0) {
                    *end = start;
                }
                let each = wide / drawn.len() as f64;
                for (n, (_, range, _)) in drawn.into_iter().enumerate() {
                    words.letters.push((range, start + each * n as f64, start + each * (n + 1) as f64));
                }
            }
        }
        out
    }

    /// The text around a node, if any, and what puts it on the page.
    fn text_with(&self, id: NodeId) -> Option<(&'a usvg::Text, Affine)> {
        let mut at = Some(id);
        while let Some(id) = at {
            let node = self.doc.get_node(id)?;
            if tag(node) == "text" && is_svg(node) {
                fn first(node: &usvg::Node) -> Option<&usvg::Text> {
                    match node {
                        usvg::Node::Text(text) => Some(text),
                        usvg::Node::Group(group) => group.children().iter().find_map(first),
                        _ => None,
                    }
                }
                let text = first(find(self.svg.tree.root(), name_of(self.doc, id)?)?)?;
                return Some((text, self.fit * affine(text.abs_transform())));
            }
            at = node.parent;
        }
        None
    }

    /// Where a part's own units come out on the page, from the page's own words for it.
    fn placed(&self, id: NodeId) -> Affine {
        let mut out = Affine::IDENTITY;
        let mut at = Some(id);
        while let Some(id) = at.filter(|id| *id != self.root) {
            let Some(node) = self.doc.get_node(id) else { break };
            if let Some(turn) = node.attr(LocalName::from("transform")).and_then(|t| t.parse::<svgtypes::Transform>().ok()) {
                out = Affine::new([turn.a, turn.b, turn.c, turn.d, turn.e, turn.f]) * out;
            }
            at = node.parent;
        }
        // The `viewBox` is a group of the renderer's own around everything.
        let view = match self.svg.tree.root().children() {
            [usvg::Node::Group(group)] if group.id().is_empty() => group.abs_transform(),
            _ => usvg::Transform::identity(),
        };
        self.fit * affine(view) * out
    }
}

fn letters(doc: &BaseDocument, id: NodeId, out: &mut Vec<(NodeId, std::ops::Range<usize>, char)>) {
    let Some(node) = doc.get_node(id) else { return };
    if let NodeData::Text(text) = &node.data {
        out.extend(text.content.char_indices().map(|(at, c)| (id, at..at + c.len_utf8(), c)));
    }
    for child in &node.children {
        letters(doc, *child, out);
    }
}

/// The box of one part of a drawing, where it is on the page.
pub fn shape_box(doc: &BaseDocument, id: NodeId) -> Option<Rect> {
    let sheet = Sheet::of(doc, id)?;
    let node = doc.get_node(id)?;
    let mut hidden = Some(id);
    while let Some(at) = hidden.filter(|at| *at != sheet.root) {
        let node = doc.get_node(at)?;
        if doc.resolved_style_value(at, "display") == "none" || matches!(tag(node), "defs" | "symbol" | "clipPath" | "mask" | "pattern" | "marker" | "linearGradient" | "radialGradient" | "filter") {
            return None;
        }
        hidden = node.parent;
    }
    let found = if matches!(tag(node), "tspan" | "textPath" | "a") && sheet.text_with(id).is_some() {
        let (text, place) = sheet.text_with(id)?;
        let mut own = vec![];
        letters(doc, id, &mut own);
        sheet.words(text).iter().filter(|w| own.iter().any(|(node, ..)| *node == w.node)).fold(None, |sum, w| join(sum, w.between(0, usize::MAX))).map(|r| place.transform_rect_bbox(r))
    } else {
        find(sheet.svg.tree.root(), name_of(doc, id)?).and_then(|node| {
            let place = match node {
                usvg::Node::Group(group) => group.abs_transform(),
                node => node.abs_transform(),
            };
            Some((sheet.fit * affine(place)).transform_rect_bbox(sheet.own(node)?))
        })
    };
    // What draws nothing is left out of the drawing, but still has a place: a bar of no height is where the bar would be.
    let found = found.unwrap_or_else(|| {
        let number = |name: &str| node.attr(LocalName::from(name)).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok()).unwrap_or(0.0);
        let own = match tag(node) {
            "rect" | "image" | "foreignObject" => Rect::new(number("x"), number("y"), number("x") + number("width").max(0.0), number("y") + number("height").max(0.0)),
            "circle" => Rect::new(number("cx"), number("cy"), number("cx"), number("cy")).inflate(number("r"), number("r")),
            "ellipse" => Rect::new(number("cx"), number("cy"), number("cx"), number("cy")).inflate(number("rx"), number("ry")),
            _ => Rect::ZERO,
        };
        sheet.placed(id).transform_rect_bbox(own)
    });
    Some(turned(doc, sheet.root, found))
}

/// The boxes of part of a text node in a drawing.
pub fn text_boxes(doc: &BaseDocument, id: NodeId, from: usize, to: usize) -> Vec<Rect> {
    let Some(sheet) = doc.get_node(id).and_then(|n| n.parent).and_then(|p| Sheet::of(doc, p)) else { return vec![] };
    let Some((text, place)) = sheet.text_with(id) else { return vec![] };
    let words = sheet.words(text);
    words.iter().filter(|w| w.node == id).filter_map(|w| w.between(from, to)).map(|r| turned(doc, sheet.root, place.transform_rect_bbox(r))).collect()
}

/// What `transform` in a style sheet comes to for a part of a drawing, as an attribute, which is all its renderer reads.
/// `None` where the style sheet says nothing.
pub fn turn_of(doc: &BaseDocument, id: NodeId) -> Option<String> {
    use style::values::computed::{CSSPixelLength as Px, TransformBox};
    let node = doc.get_node(id)?;
    let styles = node.primary_styles()?;
    let own = styles.get_box();
    let from = (doc.resolved_style_value(id, "transform-origin"), node.attr(LocalName::from("transform")).is_some());
    if from.1 && matches!(from.0.as_str(), "" | "0px 0px" | "0px 0px 0px") {
        return None;
    }
    let around = match own.transform_box {
        TransformBox::ViewBox => None,
        _ => Sheet::of(doc, id).and_then(|sheet| sheet.own(find(sheet.svg.tree.root(), name_of(doc, id)?)?)),
    };
    let around = around.or_else(|| {
        let view = doc.get_node(drawing_of(doc, id)?)?.attr(LocalName::from("viewBox"))?;
        let n: Vec<f64> = view.split([' ', ',']).filter_map(|n| n.parse().ok()).collect();
        (n.len() == 4).then(|| Rect::new(0.0, 0.0, n[2], n[3]))
    });
    let r = around.unwrap_or(Rect::ZERO);
    let px = |v: f64| Px::new(v as f32);
    let turn = blitz_dom::resolve_2d_transform(own, euclid::default::Rect::new(euclid::default::Point2D::new(px(r.x0), px(r.y0)), euclid::default::Size2D::new(px(r.width()), px(r.height()))))?;
    let c = turn.as_coeffs();
    Some(format!("matrix({} {} {} {} {} {})", c[0], c[1], c[2], c[3], c[4], c[5]))
}
