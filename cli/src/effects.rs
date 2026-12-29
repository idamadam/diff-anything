//! What CSS does to an element once it is drawn: filter, backdrop-filter, and a shadow or an outline that is faded, cut or
//! masked along with it. The engine leaves room for all of it in its drawing, but its renderer knows only a blur, and
//! cuts even that off. So each such element is marked before the page is drawn, and what is inside its marks is drawn on
//! its own, changed dot by dot, and put in its place.
use anyrender::recording::{ClipCommand, FillCommand, LayerCommand, RenderCommand, Scene};
use anyrender::{Filter as Drawn, filters::FilterEffect};
use blitz_dom::{BaseDocument, NodeId};
use kurbo::{Affine, BezPath, Rect, Shape, Vec2};
use peniko::{BlendMode, Fill};
use style::properties::ComputedValues;
use style::values::computed::{CSSPixelLength, Color, LengthPercentage, NonNegativeLength, effects::Filter};
use style::values::generics::effects::SimpleShadow;

const SCALE: f64 = crate::dom::DENSITY as f64;
/// The marks: a shadow nobody sees for each corner of the box, how round it is, then one with its size, and one that says
/// whether it is cut and masked. The engine hands them on with what the page asked for itself.
const MARKS: usize = 6;

fn mark(x: f32, y: f32) -> Filter {
    let px = CSSPixelLength::new;
    Filter::DropShadow(SimpleShadow { color: Color::TRANSPARENT_BLACK, horizontal: px(x), vertical: px(y), blur: NonNegativeLength::new(0.0) })
}

pub fn restyle(doc: &mut BaseDocument, id: NodeId, act: impl FnOnce(&mut ComputedValues)) {
    let Some(mut data) = doc.get_node_mut(id).and_then(|n| n.try_stylo_element_data_mut()).and_then(|d| d.get_mut()) else { return };
    if let Some(own) = data.styles.primary.as_mut() { act(style::servo_arc::Arc::make_mut(own)); }
}

/// The runs of letters of a typeface that has no bold one and should be bold: its data, their size, the first of them and
/// how many there are. The engine draws them as thin as they are.
pub type Thin = std::collections::HashSet<(u64, u32, u32, u32, usize)>;

/// Sets every text where a browser does, and finds what has to be made bold. A browser on Linux rounds how far the letters
/// go up and down to whole dots, and takes one from above for below where what is below was rounded down. That is, with the machine's own typefaces.
pub fn set_right(doc: &mut BaseDocument, fonts: &mut blitz_dom::FontContext, thin: &mut Thin) {
    use skrifa::MetadataProvider;
    // Whether a typeface is a bold one, or can be made one by itself.
    let (mut theirs, mut bold) = (std::collections::HashMap::new(), std::collections::HashMap::new());
    let mut faces = None;
    let all: Vec<NodeId> = doc.tree().iter().filter(|(_, n)| n.element_data().is_some_and(|e| e.inline_layout_data.is_some())).map(|(id, _)| id).collect();
    for id in all {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { continue };
        let small = matches!(crate::controls::tag(node), "rt" | "rp");
        let mut highest: Option<(f32, f32, parley::FontData)> = None;
        for (nth, line) in text.layout.lines().enumerate() {
            for item in line.items() {
                let parley::PositionedLayoutItem::GlyphRun(run) = item else { continue };
                let own = run.run();
                if nth == 0 && highest.as_ref().is_none_or(|(up, ..)| own.font_metrics().ascent > *up) { highest = Some((own.font_metrics().ascent, own.font_metrics().descent, own.font().clone())); }
                let font = own.font();
                let heavy = doc.get_node(run.style().brush.id).and_then(|n| n.primary_styles().map(|s| s.get_font().font_weight.value() >= 600.0)).unwrap_or(false);
                if heavy && !*bold.entry((font.data.id(), font.index)).or_insert_with(|| skrifa::FontRef::from_index(font.data.as_ref(), font.index).is_ok_and(|f| f.attributes().weight.value() >= 600.0 || f.axes().iter().any(|a| a.tag() == skrifa::Tag::new(b"wght")))) && (*theirs.entry(font.data.id()).or_insert_with(|| crate::fonts::is_installed(fonts, font)) || !brings_bold(doc, run.style().brush.id, faces.get_or_insert_with(|| bold_faces(doc)))) && let Some(first) = run.positioned_glyphs().next() {
                    thin.insert((own.font().data.id(), own.font().index, own.font_size().to_bits(), first.id, run.positioned_glyphs().count()));
                }
            }
        }
        if cfg!(target_os = "linux") && let Some((_, down, font)) = highest && !small && down.round() < down
            && *theirs.entry(font.data.id()).or_insert_with(|| crate::fonts::is_installed(fonts, &font))
            && let Some(text) = doc.get_node_mut(id).and_then(|n| n.element_data_mut()).and_then(|e| e.inline_layout_data.as_mut()) { text.block_offset -= 1.0 / SCALE as f32; }
    }
}

/// Moves the dots of a list to where Chrome has them: it goes by how high the typeface is, the engine by the width of a sign.
pub fn dots(doc: &mut BaseDocument) {
    use blitz_dom::node::{ListItemLayoutPosition, Marker};
    let all: Vec<(NodeId, f32)> = doc.tree().iter().filter_map(|(id, n)| {
        let own = n.element_data()?.list_item_data.as_ref()?;
        let (Marker::Char('•' | '◦' | '▪'), ListItemLayoutPosition::Outside(sign)) = (&own.marker, &own.position) else { return None };
        let high = (crate::dom::typeface(doc, id)?.0.round() * 2.0 / 3.0).floor();
        let wide = ((high + 1.0) / 2.0).floor();
        let dx = 8.0 * SCALE + sign.full_width() as f64 / 2.0 - (high + 7.0 - wide / 2.0);
        let left = n.primary_styles()?.slow_clone_direction() == style::computed_values::direction::T::Ltr;
        Some((id, (if left { dx } else { -dx } / SCALE) as f32))
    }).collect();
    for (id, dx) in all {
        if let Some(own) = doc.get_node_mut(id).and_then(|n| n.element_data_mut()).and_then(|e| e.list_item_data.as_mut()) { own.content_box_subpixel_offset.x += dx; }
    }
}

/// A line under or through the words of an element goes through the blocks inside it as well, where the engine draws it only
/// for its own words. What floats, is taken out of the flow or stands in a line as one piece is left out.
pub fn underline(doc: &mut BaseDocument) {
    use style::values::computed::{Display, PositionProperty, TextDecorationLine as Line};
    let drawn = |n: &blitz_dom::Node| n.primary_styles().is_some_and(|s| s.get_text().text_decoration_line.intersects(Line::UNDERLINE | Line::OVERLINE | Line::LINE_THROUGH));
    if !doc.tree().iter().any(|(_, n)| drawn(n)) { return }
    let all: Vec<NodeId> = doc.tree().iter().filter(|(_, n)| n.element_data().is_some_and(|e| e.inline_layout_data.is_some()) && !drawn(n)).map(|(id, _)| id).collect();
    for id in all {
        let mut at = id;
        let from = loop {
            let Some(node) = doc.get_node(at) else { break None };
            if at != id && drawn(node) { break Some(at) }
            let apart = node.primary_styles().is_some_and(|s| {
                let own = s.get_box();
                own.float != style::computed_values::float::T::None || matches!(own.position, PositionProperty::Absolute | PositionProperty::Fixed) || own.display != Display::Inline && own.display.outside() == style::values::specified::box_::DisplayOutside::Inline
            });
            if apart { break None }
            let Some(up) = node.parent.or(node.layout_parent.get()) else { break None };
            at = up;
        };
        let Some(line) = from.and_then(|f| doc.get_node(f)).and_then(|n| n.primary_styles().map(|s| (*s).clone())) else { continue };
        let colour = Color::Absolute(line.get_text().text_decoration_color.resolve_to_absolute(&line.get_inherited_text().color));
        restyle(doc, id, |s| {
            let (own, line) = (s.mutate_text(), line.get_text());
            (own.text_decoration_line, own.text_decoration_style, own.text_decoration_thickness, own.text_decoration_color) = (line.text_decoration_line, line.text_decoration_style, line.text_decoration_thickness.clone(), colour);
        });
    }
}

/// The names of the fonts that a page brings along and calls bold. Chrome believes it, whatever the file says.
fn bold_faces(doc: &BaseDocument) -> Vec<String> {
    let mut out = vec![];
    for sheet in crate::dom::find(doc, None, "style", usize::MAX) {
        for rule in crate::dom::text_of(doc, sheet).split("@font-face").skip(1) {
            let rule = &rule[..rule.find('}').unwrap_or(rule.len())];
            let said = |name: &str| rule.split(name).nth(1).and_then(|r| r.trim_start().strip_prefix(':')).and_then(|r| r.split(';').next()).map(|v| v.trim().to_lowercase());
            let bold = said("font-weight").is_some_and(|w| w.split_whitespace().any(|w| w == "bold" || w.parse::<f64>().is_ok_and(|w| w >= 600.0)));
            if bold && let Some(name) = said("font-family") { out.push(name.trim_matches(['"', '\'']).to_string()); }
        }
    }
    out
}

fn brings_bold(doc: &BaseDocument, id: NodeId, faces: &[String]) -> bool {
    !faces.is_empty() && doc.get_node(id).and_then(|n| n.primary_styles().map(|s| s.get_font().font_family.families.iter().any(|f| matches!(f, style::values::computed::font::SingleFontFamily::FamilyName(f) if faces.contains(&f.name.to_lowercase()))))).unwrap_or(false)
}

/// Makes them bold as Chrome's renderer does: by a line round each letter, thinner for bigger letters.
pub fn embolden(scene: &mut Scene, thin: &Thin) {
    for c in &mut scene.commands {
        let RenderCommand::GlyphRun(run) = c else { continue };
        let Some(first) = run.glyphs.first() else { continue };
        if !thin.contains(&(run.font_data.data.id(), run.font_data.index, run.font_size.to_bits(), first.id, run.glyphs.len())) { continue }
        let share = 1.0 / 24.0 + (1.0 / 32.0 - 1.0 / 24.0) * ((run.font_size as f64 - 9.0) / 27.0).clamp(0.0, 1.0);
        run.embolden = Vec2::splat(run.font_size as f64 * share / 2.0);
    }
}

/// Leaves out the part of a shadow that is under its own box, where nobody sees it: every dot of it is worked out one by one.
pub fn thin_out(scene: &mut Scene) {
    let mut out = Vec::with_capacity(scene.commands.len() + 32);
    for c in std::mem::take(&mut scene.commands) {
        let RenderCommand::BoxShadow(own) = &c else { out.push(c); continue };
        let [a, b, x, d, ..] = own.transform.as_coeffs();
        let corners = &own.box_shape.radii;
        let round = [corners.top_left, corners.top_right, corners.bottom_right, corners.bottom_left].iter().fold(0.0, |most: f64, r| most.max(r.x).max(r.y));
        let hole = own.transform.transform_rect_bbox(own.box_shape.rect.inset(-round - 1.0));
        let hole = Rect::new(hole.x0.ceil(), hole.y0.ceil(), hole.x1.floor(), hole.y1.floor());
        if own.kind != anyrender::BoxShadowKind::OutsetUnclipped || own.std_dev <= 0.0 || a <= 0.0 || d <= 0.0 || b != 0.0 || x != 0.0 || hole.width() < 60.0 || hole.height() < 60.0 { out.push(c); continue }
        let far = own.std_dev * 3.0 + own.spread.abs() + own.offset.x.abs().max(own.offset.y.abs()) + 2.0;
        let all = own.transform.transform_rect_bbox(own.box_shape.rect.inflate(far, far)).expand();
        for part in [Rect::new(all.x0, all.y0, all.x1, hole.y0), Rect::new(all.x0, hole.y1, all.x1, all.y1), Rect::new(all.x0, hole.y0, hole.x0, hole.y1), Rect::new(hole.x1, hole.y0, all.x1, hole.y1)] {
            out.push(RenderCommand::PushClipLayer(ClipCommand { fill: Fill::NonZero, transform: Affine::IDENTITY, clip: part.to_path(0.1) }));
            out.push(RenderCommand::BoxShadow(own.clone()));
            out.push(RenderCommand::PopLayer);
        }
    }
    scene.commands = out;
}

/// Marks every element that something is done to. Says whether there is any.
pub fn prepare(doc: &mut BaseDocument) -> bool {
    use style::values::computed::basic_shape::ClipPath;
    use style::values::generics::image::GenericImage;
    let all: Vec<NodeId> = doc.tree().iter().map(|(id, _)| id).collect();
    let mut any = false;
    for id in all {
        let Some(node) = doc.get_node(id).filter(|n| !n.parent.and_then(|p| doc.get_node(p)).is_some_and(crate::dom::is_svg)) else { continue };
        // The renderer's shadows are too hard: it takes the spread of a blur for the root of twice its square.
        if node.primary_styles().is_some_and(|s| s.get_effects().box_shadow.0.iter().any(|s| s.base.blur.px() > 0.0)) {
            restyle(doc, id, |s| for shadow in s.mutate_effects().box_shadow.0.iter_mut() { shadow.base.blur = NonNegativeLength::new(shadow.base.blur.px() * std::f32::consts::SQRT_2); });
        }
        frame(doc, id);
        let Some(node) = doc.get_node(id) else { continue };
        let Some(own) = node.primary_styles() else { continue };
        let effects = own.get_effects();
        let (faded, filtered) = (effects.opacity < 1.0, !effects.filter.0.is_empty());
        if faded || filtered {
            // One that is only a part of a line has no box of its own to draw: its colours are changed instead.
            if own.get_box().display == style::values::computed::Display::Inline && !crate::dom::is_svg(node) && !matches!(crate::controls::tag(node), "img" | "canvas" | "iframe" | "video" | "input" | "textarea" | "select" | "button") {
                let (opacity, filters) = (effects.opacity, effects.filter.0.to_vec());
                drop(own);
                tint(doc, id, opacity, &filters);
                continue;
            }
        }
        if !node.has_boxes() || effects.opacity == 0.0 { continue }
        let cut = !matches!(own.get_svg().clip_path, ClipPath::None | ClipPath::Url(_));
        let masked = own.get_svg().mask_image.0.iter().any(|i| !matches!(i, GenericImage::None));
        // A picture that is a drawing: the engine leaves its corners as they are.
        let edge = own.get_border();
        let corners = [&edge.border_top_left_radius, &edge.border_top_right_radius, &edge.border_bottom_right_radius, &edge.border_bottom_left_radius];
        let size = node.final_layout().size;
        let of = |l: &LengthPercentage, whole: f32| l.resolve(CSSPixelLength::new(whole)).px();
        let round = corners.map(|r| (of(&r.0.width.0, size.width), of(&r.0.height.0, size.height)));
        let sharp = !cut && matches!(own.get_svg().clip_path, ClipPath::None) && round.iter().any(|r| r.0 > 0.0 && r.1 > 0.0) && node.element_data().and_then(|e| e.image_data()).is_some_and(|i| matches!(i, blitz_dom::node::ImageData::Svg(_)));
        if !faded && !filtered && !cut && !sharp && !masked && effects.backdrop_filter.0.is_empty() { continue }
        let ink = own.get_inherited_text().color;
        let shape = if cut { outline(&own.get_svg().clip_path, size.width as f64, size.height as f64) }
            else if sharp { Some(polygon(&rounded(Rect::new(0.0, 0.0, size.width as f64, size.height as f64), round.map(|(x, y)| (x as f64, y as f64))))) } else { None };
        drop(own);
        any = true;
        restyle(doc, id, |s| {
            let effects = s.mutate_effects();
            let solid = |list: &[Filter]| list.iter().map(|f| match f {
                Filter::DropShadow(s) => { let mut s = s.clone(); s.color = Color::Absolute(s.color.resolve_to_absolute(&ink)); Filter::DropShadow(s) }
                other => other.clone(),
            }).collect::<Vec<_>>();
            effects.filter.0 = solid(&effects.filter.0).into();
            let mut marks = solid(&effects.backdrop_filter.0);
            marks.extend(round.map(|(x, y)| mark(x, y)));
            marks.extend([mark(size.width, size.height), mark(if sharp { 2.0 } else { cut as u8 as f32 }, masked as u8 as f32)]);
            effects.backdrop_filter.0 = marks.into();
            s.mutate_box().isolation = style::computed_values::isolation::T::Isolate;
            if let Some(shape) = shape { s.mutate_svg().clip_path = shape; }
        });
    }
    any
}

/// A border made of a gradient, which the engine leaves out: a strip along each side, of the colours the gradient has there.
fn frame(doc: &mut BaseDocument, id: NodeId) {
    use style::color::{AbsoluteColor, ColorSpace};
    use style::values::computed::{Angle, Image, LineDirection, NonNegativeLengthPercentage, Percentage};
    use style::values::generics::{background::GenericBackgroundSize as Size, image::{GenericGradient as Gradient, GradientItem as Item}, length::GenericLengthPercentageOrAuto as OrAuto};
    use style::values::specified::{background::{BackgroundRepeat, BackgroundRepeatKeyword}, position::{HorizontalPositionKeyword as Across, VerticalPositionKeyword as Down}};
    let Some(node) = doc.get_node(id) else { return };
    let Some(own) = node.primary_styles() else { return };
    let Image::Gradient(gradient) = &own.get_border().border_image_source else { return };
    if !node.has_boxes() { return }
    let layout = node.final_layout();
    let (w, h, edge) = (layout.size.width as f64, layout.size.height as f64, layout.border);
    let Gradient::Linear { direction, items, .. } = &**gradient else { return };
    if w <= 0.0 || h <= 0.0 { return }
    let (x, y) = match direction {
        LineDirection::Angle(a) => (a.radians64().sin(), -a.radians64().cos()),
        LineDirection::Horizontal(a) => (if *a == Across::Right { 1.0 } else { -1.0 }, 0.0),
        LineDirection::Vertical(a) => (0.0, if *a == Down::Bottom { 1.0 } else { -1.0 }),
        LineDirection::Corner(a, b) => { let far = w.hypot(h); (if *a == Across::Right { h / far } else { -h / far }, if *b == Down::Bottom { w / far } else { -w / far }) }
    };
    let long = (w * x).abs() + (h * y).abs();
    let along = |px: f64, py: f64| 0.5 + ((px - w / 2.0) * x + (py - h / 2.0) * y) / long;
    // Where each colour is, with those that do not say spread out between those that do.
    let ink = own.get_inherited_text().color;
    let plain = |c: &Color| { let c = c.resolve_to_absolute(&ink).to_color_space(ColorSpace::Srgb); let [r, g, b] = [c.components.0, c.components.1, c.components.2]; [r * c.alpha, g * c.alpha, b * c.alpha, c.alpha] };
    let mut stops: Vec<([f32; 4], Option<f64>)> = vec![];
    for item in items.iter() {
        match item {
            Item::SimpleColorStop(c) => stops.push((plain(c), None)),
            Item::ComplexColorStop { color, position } => stops.push((plain(color), Some(position.resolve(CSSPixelLength::new(long as f32)).px() as f64 / long))),
            Item::InterpolationHint(_) => return,
        }
    }
    let Some(last) = stops.len().checked_sub(1) else { return };
    stops[0].1.get_or_insert(0.0);
    stops[last].1.get_or_insert(1.0);
    let mut from = 0;
    for at in 1..=last {
        let (Some(a), Some(b)) = (stops[from].1, stops[at].1) else { continue };
        for n in from + 1..at { stops[n].1 = Some(a + (b - a) * (n - from) as f64 / (at - from) as f64); }
        stops[at].1 = Some(b.max(a));
        from = at;
    }
    let share = |v: f64| LengthPercentage::new_percent(Percentage(v as f32));
    let by = |a: f64, b: f64| if (b - a).abs() < 1e-6 { 1e-6 } else { b - a };
    let strip = |a: f64, b: f64, turn: f32| {
        let mut all: Vec<(f64, [f32; 4])> = stops.iter().map(|(c, at)| (((at.unwrap_or(0.0) - a) / by(a, b)), *c)).collect();
        if b < a { all.reverse(); }
        // The engine wants no colour before the start or after the end, so the ones that are right there are worked out.
        let at = |v: f64| match all.iter().position(|s| s.0 > v) {
            Some(0) => all[0].1,
            None => all[last].1,
            Some(n) => { let (p, q) = (all[n - 1], all[n]); let far = ((v - p.0) / (q.0 - p.0)) as f32; std::array::from_fn(|c| p.1[c] + (q.1[c] - p.1[c]) * far) }
        };
        let within = all.iter().filter(|s| s.0 > 0.0 && s.0 < 1.0).copied();
        let all: Vec<_> = std::iter::once((0.0, at(0.0))).chain(within).chain([(1.0, at(1.0))]).map(|(at, [r, g, b, a])| {
            let c = if a > 0.0 { [r / a, g / a, b / a] } else { [0.0; 3] };
            Item::ComplexColorStop { color: Color::Absolute(AbsoluteColor::new(ColorSpace::Srgb, c[0], c[1], c[2], a)), position: share(at) }
        }).collect();
        let mut new = (**gradient).clone();
        if let Gradient::Linear { direction, items, .. } = &mut new { *direction = LineDirection::Angle(Angle::from_degrees(turn)); *items = all.into(); }
        Image::Gradient(Box::new(new))
    };
    let (a, b, c, d) = (along(0.0, 0.0), along(w, 0.0), along(0.0, h), along(w, h));
    let long_ = |v: f64| OrAuto::LengthPercentage(NonNegativeLengthPercentage::from(style::values::generics::NonNegative(LengthPercentage::new_length(CSSPixelLength::new(v as f32)))));
    let sides = [(strip(a, b, 90.0), w, edge.top as f64, 0.0, 0.0), (strip(c, d, 90.0), w, edge.bottom as f64, 0.0, 1.0), (strip(a, c, 180.0), edge.left as f64, h, 0.0, 0.0), (strip(b, d, 180.0), edge.right as f64, h, 1.0, 0.0)];
    drop(own);
    restyle(doc, id, |s| {
        let ground = s.mutate_background();
        let many = ground.background_image.0.len();
        // The page's own layers stay under the strips, each with what it said about itself.
        macro_rules! lay { ($name:ident, $side:ident => $new:expr) => {{
            let old: Vec<_> = (0..many).map(|n| ground.$name.0[n % ground.$name.0.len()].clone()).collect();
            ground.$name.0 = sides.iter().map(|$side| $new).chain(old).collect::<Vec<_>>().into();
        }} }
        lay!(background_size, s => Size::ExplicitSize { width: long_(s.1), height: long_(s.2) });
        lay!(background_position_x, s => share(s.3));
        lay!(background_position_y, s => share(s.4));
        lay!(background_repeat, _s => BackgroundRepeat(BackgroundRepeatKeyword::NoRepeat, BackgroundRepeatKeyword::NoRepeat));
        lay!(background_origin, _s => style::computed_values::background_origin::single_value::T::BorderBox);
        lay!(background_clip, _s => style::computed_values::background_clip::single_value::T::BorderBox);
        lay!(background_attachment, _s => style::computed_values::background_attachment::single_value::T::Scroll);
        lay!(background_image, s => s.0.clone());
        let border = s.mutate_border();
        for side in [&mut border.border_top_color, &mut border.border_right_color, &mut border.border_bottom_color, &mut border.border_left_color] { *side = Color::TRANSPARENT_BLACK; }
    });
}

/// A drawing's mask lets through what is under its light parts. The renderer looks only at how solid they are, so each
/// mask is drawn on its own and made as solid as it is light.
pub fn shine(scene: &mut Scene, room: Rect) {
    while let Some(from) = scene.commands.iter().rposition(|c| matches!(c, RenderCommand::PushMaskLayer(m) if m.mode == anyrender::MaskMode::Luminance)) {
        let mut deep = 0;
        let Some(to) = scene.commands.iter().enumerate().skip(from).find(|(_, c)| { if is_push(c) { deep += 1; } else if matches!(c, RenderCommand::PopLayer) { deep -= 1; } deep == 0 }).map(|(at, _)| at) else { return };
        let inside = scene.commands[from + 1..to].to_vec();
        let new = bounds(&inside).map(|r| r.intersect(room)).filter(|r| r.width() > 0.0 && r.height() > 0.0).and_then(|r| render(inside, r)).map(|mut own| {
            for dot in &mut own.dots { *dot = [0.0, 0.0, 0.0, 0.2126 * dot[0] + 0.7152 * dot[1] + 0.0722 * dot[2]]; }
            image(own)
        });
        if let RenderCommand::PushMaskLayer(m) = &mut scene.commands[from] { m.mode = anyrender::MaskMode::Alpha; }
        scene.commands.splice(from + 1..to, new);
    }
}

/// The shapes that the engine measures otherwise than a browser, point by point: a circle whose radius is a share of the
/// box, and a box with round corners.
fn outline(path: &style::values::computed::basic_shape::ClipPath, w: f64, h: f64) -> Option<style::values::computed::basic_shape::ClipPath> {
    use style::values::computed::basic_shape::ClipPath;
    use style::values::generics::basic_shape::{GenericBasicShape as Shape_, GenericShapeRadius, ShapeBox, ShapeGeometryBox};
    use style::values::generics::position::GenericPositionOrAuto;
    let ClipPath::Shape(shape, own) = path else { return None };
    if !matches!(own, ShapeGeometryBox::ElementDependent | ShapeGeometryBox::ShapeBox(ShapeBox::BorderBox)) { return None }
    let of = |l: &LengthPercentage, whole: f64| l.resolve(CSSPixelLength::new(whole as f32)).px() as f64;
    let path = match &**shape {
        Shape_::Circle(c) => {
            let GenericShapeRadius::Length(r) = &c.radius else { return None };
            let (x, y) = match &c.position { GenericPositionOrAuto::Auto => (w / 2.0, h / 2.0), GenericPositionOrAuto::Position(p) => (of(&p.horizontal, w), of(&p.vertical, h)) };
            kurbo::Circle::new((x, y), of(&r.0, w.hypot(h) / std::f64::consts::SQRT_2)).to_path(0.01)
        }
        Shape_::Rect(r) => {
            let (top, right, low, left) = (of(&r.rect.0, h), of(&r.rect.1, w), of(&r.rect.2, h), of(&r.rect.3, w));
            let round = [&r.round.top_left, &r.round.top_right, &r.round.bottom_right, &r.round.bottom_left].map(|c| (of(&c.0.width.0, w), of(&c.0.height.0, h)));
            if round.iter().all(|r| r.0 <= 0.0 || r.1 <= 0.0) { return None }
            rounded(Rect::new(left, top, (w - right).max(left), (h - low).max(top)), round)
        }
        _ => return None,
    };
    Some(polygon(&path))
}

fn polygon(path: &BezPath) -> style::values::computed::basic_shape::ClipPath {
    use style::values::computed::basic_shape::ClipPath;
    use style::values::generics::basic_shape::{GenericBasicShape as Shape_, Polygon, PolygonCoord, ShapeGeometryBox};
    let mut points = vec![];
    kurbo::flatten(path.iter(), 0.02, |el| if let kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) = el {
        points.push(PolygonCoord(LengthPercentage::new_length(CSSPixelLength::new(p.x as f32)), LengthPercentage::new_length(CSSPixelLength::new(p.y as f32))));
    });
    ClipPath::Shape(Box::new(Shape_::Polygon(Polygon { fill: Default::default(), coordinates: points.into() })), ShapeGeometryBox::ElementDependent)
}

/// A box whose corners are each as round as asked for, or as there is room for.
fn rounded(r: Rect, round: [(f64, f64); 4]) -> BezPath {
    let [a, b, c, d] = round;
    let fits = [(r.width(), a.0 + b.0), (r.width(), c.0 + d.0), (r.height(), b.1 + c.1), (r.height(), d.1 + a.1)].into_iter().filter(|(_, all)| *all > 0.0).map(|(room, all)| room / all).fold(1.0, f64::min);
    let [a, b, c, d] = round.map(|(x, y)| (x * fits, y * fits));
    const K: f64 = 0.552_284_75;
    let mut out = BezPath::new();
    out.move_to((r.x0 + a.0, r.y0));
    out.line_to((r.x1 - b.0, r.y0));
    out.curve_to((r.x1 - b.0 * (1.0 - K), r.y0), (r.x1, r.y0 + b.1 * (1.0 - K)), (r.x1, r.y0 + b.1));
    out.line_to((r.x1, r.y1 - c.1));
    out.curve_to((r.x1, r.y1 - c.1 * (1.0 - K)), (r.x1 - c.0 * (1.0 - K), r.y1), (r.x1 - c.0, r.y1));
    out.line_to((r.x0 + d.0, r.y1));
    out.curve_to((r.x0 + d.0 * (1.0 - K), r.y1), (r.x0, r.y1 - d.1 * (1.0 - K)), (r.x0, r.y1 - d.1));
    out.line_to((r.x0, r.y0 + a.1));
    out.curve_to((r.x0, r.y0 + a.1 * (1.0 - K)), (r.x0 + a.0 * (1.0 - K), r.y0), (r.x0 + a.0, r.y0));
    out.close_path();
    out
}

/// Does to the colours in a part of a line what is done to the part. A blur there is not drawn.
fn tint(doc: &mut BaseDocument, id: NodeId, opacity: f32, filters: &[Filter]) {
    let change = |colour: &Color, ink: &style::color::AbsoluteColor| {
        let was = colour.resolve_to_absolute(ink).to_color_space(style::color::ColorSpace::Srgb);
        let [r, g, b, a] = *was.raw_components();
        let mut dot = [r * a, g * a, b * a, a];
        for f in filters { if let Some(m) = matrix_of(f) { shade(&mut dot, &m); } }
        let a = dot[3];
        let part = |v: f32| if a > 0.0 { v / a } else { 0.0 };
        style::color::AbsoluteColor::new(style::color::ColorSpace::Srgb, part(dot[0]), part(dot[1]), part(dot[2]), a * opacity)
    };
    let mut stack = vec![id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id).filter(|n| n.is_element() && !crate::dom::is_svg(n)) else { continue };
        stack.extend(node.children.iter().copied());
        restyle(doc, id, |s| {
            let ink = s.get_inherited_text().color;
            let ground = Color::Absolute(change(&s.get_background().background_color, &ink));
            let line = Color::Absolute(change(&s.get_text().text_decoration_color, &ink));
            s.mutate_background().background_color = ground;
            s.mutate_text().text_decoration_color = line;
            let edge = s.mutate_border();
            for side in [&mut edge.border_top_color, &mut edge.border_right_color, &mut edge.border_bottom_color, &mut edge.border_left_color] { *side = Color::Absolute(change(side, &ink)); }
            s.mutate_inherited_text().color = change(&Color::Absolute(ink), &ink);
        });
    }
}

fn matrix_of(f: &Filter) -> Option<[f32; 20]> {
    let own: FilterEffect = match f {
        Filter::Brightness(v) => FilterEffect::brightness(v.0),
        Filter::Contrast(v) => FilterEffect::contrast(v.0),
        Filter::Grayscale(v) => FilterEffect::grayscale(v.0),
        Filter::HueRotate(v) => FilterEffect::hue_rotate(v.radians()),
        Filter::Invert(v) => FilterEffect::invert(v.0),
        Filter::Opacity(v) => FilterEffect::opacity(v.0),
        Filter::Saturate(v) => FilterEffect::saturate(v.0),
        Filter::Sepia(v) => FilterEffect::sepia(v.0),
        _ => return None,
    };
    match own { FilterEffect::ColorMatrix(m) => Some(m.0), _ => None }
}

/// What the marks on a layer say.
struct Marked {
    round: [(f64, f64); 4],
    size: (f64, f64),
    cut: bool,
    /// Whether that is only what is in the box, and not its shadow.
    inner: bool,
    masked: bool,
    behind: Vec<FilterEffect>,
}

fn marked(layer: &LayerCommand) -> Option<Marked> {
    let nodes = layer.backdrop_filter.as_ref()?.nodes();
    let at = nodes.len().checked_sub(MARKS)?;
    let mut said = [(0.0, 0.0); MARKS];
    for (n, said) in nodes[at..].iter().zip(&mut said) {
        let FilterEffect::DropShadow(s) = &n.effect else { return None };
        if s.color.components[3] != 0.0 { return None }
        *said = (s.dx as f64, s.dy as f64);
    }
    Some(Marked { round: [said[0], said[1], said[2], said[3]], size: said[4], cut: said[5].0 > 0.0, inner: said[5].0 > 1.0, masked: said[5].1 > 0.0, behind: nodes[..at].iter().map(|n| n.effect.clone()).collect() })
}

/// The same drawing with everything that is marked drawn as it should be. `w` and `h` are the size of the picture.
pub fn finish(scene: Scene, w: u32, h: u32) -> Scene {
    let mut out = Scene::with_tolerance(scene.tolerance);
    run(&scene.commands, &mut out.commands, Rect::new(0.0, 0.0, w as f64, h as f64));
    out
}

fn is_push(c: &RenderCommand) -> bool { matches!(c, RenderCommand::PushLayer(_) | RenderCommand::PushClipLayer(_) | RenderCommand::PushMaskLayer(_)) }

/// For each layer that is opened, where it is closed.
fn ends(all: &[RenderCommand]) -> Vec<usize> {
    let (mut out, mut open) = (vec![all.len(); all.len()], vec![]);
    for (at, c) in all.iter().enumerate() {
        if is_push(c) { open.push(at); } else if matches!(c, RenderCommand::PopLayer) && let Some(from) = open.pop() { out[from] = at; }
    }
    out
}

fn run(all: &[RenderCommand], out: &mut Vec<RenderCommand>, room: Rect) {
    let ends = ends(all);
    // The marked layer of each group: it is in the group's own, behind the one that cuts it and the one that masks it.
    let mut groups = std::collections::HashMap::new();
    let mut open: Vec<usize> = vec![];
    for (at, c) in all.iter().enumerate() {
        if is_push(c) {
            if let RenderCommand::PushLayer(layer) = c && let Some(own) = marked(layer) {
                let deep = 1 + own.cut as usize + own.masked as usize;
                if let Some(from) = open.len().checked_sub(deep).map(|n| open[n]) && matches!(&all[from], RenderCommand::PushLayer(l) if l.alpha < 1.0 && l.alpha > 0.999) { groups.insert(from, (at, own)); }
            }
            open.push(at);
        } else if matches!(c, RenderCommand::PopLayer) { open.pop(); }
    }
    let mut at = 0;
    while at < all.len() {
        let (Some((inner, own)), RenderCommand::PushLayer(group)) = (groups.get(&at), &all[at]) else {
            out.push(all[at].clone());
            at += 1;
            continue;
        };
        let (last, RenderCommand::PushLayer(layer)) = (ends[at], &all[*inner]) else { unreachable!() };
        let first = (at + 1..=*inner).find(|n| is_push(&all[*n])).unwrap_or(*inner);
        let grow = SCALE * layer.transform.determinant().abs().sqrt();
        let behind = if own.behind.is_empty() { None } else {
            let shape = rounded(Rect::new(0.0, 0.0, own.size.0 * SCALE, own.size.1 * SCALE), own.round.map(|(x, y)| (x * SCALE, y * SCALE)));
            let place = layer.transform.transform_rect_bbox(shape.bounding_box()).intersect(room);
            under(out, &own.behind, place, layer.transform, grow).map(|image| (shape, image))
        };
        let mut group = group.clone();
        if layer.alpha < 1.0 { group.alpha = layer.alpha; }
        out.push(RenderCommand::PushLayer(group));
        if own.inner { out.extend(all[at + 1..first].iter().cloned()); }
        out.extend(all[first..*inner].iter().cloned());
        if let Some((shape, image)) = behind {
            out.push(RenderCommand::PushClipLayer(ClipCommand { fill: Fill::NonZero, transform: layer.transform, clip: shape }));
            out.push(image);
            out.push(RenderCommand::PopLayer);
        }
        let mut inside = if own.inner { vec![] } else { all[at + 1..first].to_vec() };
        inside.extend(all[inner + 1..ends[*inner].min(last)].iter().cloned());
        let mut done = vec![];
        run(&inside, &mut done, room);
        match layer.filter.as_deref() {
            Some(filter) => out.extend(changed(done, filter, room, layer.transform, grow)),
            None => out.append(&mut done),
        }
        out.extend(all[(ends[*inner] + 1).min(all.len())..(last + 1).min(all.len())].iter().cloned());
        at = last + 1;
    }
}

/// What a drawing covers, at most.
fn bounds(all: &[RenderCommand]) -> Option<Rect> {
    let mut whole: Option<Rect> = None;
    let mut cuts: Vec<Option<Rect>> = vec![];
    for c in all {
        let cut = cuts.last().copied().flatten();
        let within = |r: Rect| cut.map_or(r, |c| r.intersect(c));
        let box_ = match c {
            RenderCommand::PushLayer(l) => { cuts.push(Some(within(l.transform.transform_rect_bbox(l.clip.bounding_box())))); continue }
            RenderCommand::PushClipLayer(l) => { cuts.push(Some(within(l.transform.transform_rect_bbox(l.clip.bounding_box())))); continue }
            RenderCommand::PushMaskLayer(_) => { cuts.push(cut); continue }
            RenderCommand::PopLayer => { cuts.pop(); continue }
            RenderCommand::Fill(f) => f.transform.transform_rect_bbox(f.shape.bounding_box()),
            RenderCommand::Stroke(s) => s.transform.transform_rect_bbox(s.shape.bounding_box().inflate(s.style.width * 2.0, s.style.width * 2.0)),
            RenderCommand::BoxShadow(s) => {
                let more = s.std_dev * 3.0 + s.spread.abs();
                s.transform.transform_rect_bbox((s.box_shape.bounding_box() + s.offset).inflate(more, more))
            }
            RenderCommand::GlyphRun(g) => {
                let far = g.font_size as f64 * 2.0;
                let Some(own) = g.glyphs.iter().map(|g| Rect::new(g.x as f64 - far, g.y as f64 - far, g.x as f64 + far, g.y as f64 + far)).reduce(|a, b| a.union(b)) else { continue };
                g.transform.transform_rect_bbox(own)
            }
        };
        let box_ = within(box_);
        if box_.width() > 0.0 && box_.height() > 0.0 { whole = Some(whole.map_or(box_, |w| w.union(box_))); }
    }
    whole
}

/// A piece of the picture, each dot's colours times how solid it is.
struct Dots { left: i64, top: i64, wide: usize, tall: usize, dots: Vec<[f32; 4]> }

fn render(all: Vec<RenderCommand>, r: Rect) -> Option<Dots> {
    use anyrender::{ImageRenderer, PaintScene};
    let r = r.expand();
    let (wide, tall) = (r.width() as usize, r.height() as usize);
    if wide == 0 || tall == 0 || wide > 60000 || tall > 60000 || wide * tall > 200_000_000 { return None }
    let mut scene = Scene::new();
    scene.commands = all;
    let mut bytes = vec![];
    anyrender_vello_cpu::VelloCpuImageRenderer::new(wide as u32, tall as u32).render_to_vec(|own| own.append_scene(scene, Affine::translate((-r.x0, -r.y0))), &mut bytes);
    let dots = bytes.as_chunks::<4>().0.iter().map(|p| p.map(|v| v as f32 / 255.0)).collect();
    Some(Dots { left: r.x0 as i64, top: r.y0 as i64, wide, tall, dots })
}

fn image(own: Dots) -> RenderCommand {
    let bytes: Vec<u8> = own.dots.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect();
    let data = peniko::ImageData { data: peniko::Blob::from(bytes), format: peniko::ImageFormat::Rgba8, alpha_type: peniko::ImageAlphaType::AlphaPremultiplied, width: own.wide as u32, height: own.tall as u32 };
    let brush = peniko::ImageBrush::new(data).with_quality(peniko::ImageQuality::Low);
    RenderCommand::Fill(FillCommand {
        fill: Fill::NonZero, transform: Affine::translate((own.left as f64, own.top as f64)), brush: anyrender::Paint::Image(brush), brush_transform: None,
        shape: Rect::new(0.0, 0.0, own.wide as f64, own.tall as f64).to_path(0.1), anti_aliasing: Default::default(),
    })
}

/// How far a filter can carry a dot.
fn reach(effects: &[FilterEffect], grow: f64) -> f64 {
    effects.iter().map(|e| match e {
        FilterEffect::GaussianBlur(b) => b.std_deviation_x as f64 * 3.0,
        FilterEffect::DropShadow(s) => s.std_deviation_x as f64 * 3.0 + s.dx.abs().max(s.dy.abs()) as f64 * 1.5,
        _ => 0.0,
    }).sum::<f64>() * grow + 2.0
}

fn changed(all: Vec<RenderCommand>, filter: &Drawn, room: Rect, turn: Affine, grow: f64) -> Option<RenderCommand> {
    let effects: Vec<FilterEffect> = filter.nodes().iter().map(|n| n.effect.clone()).collect();
    let far = reach(&effects, grow);
    let r = bounds(&all)?.inflate(far, far).intersect(room.inflate(far, far));
    if r.width() <= 0.0 || r.height() <= 0.0 { return None }
    let mut own = render(all, r)?;
    for e in &effects { apply(&mut own, e, turn, grow, false); }
    Some(image(own))
}

/// What is behind an element, seen through its backdrop-filter: all that was drawn so far in the layer it is in.
fn under(so_far: &[RenderCommand], effects: &[FilterEffect], place: Rect, turn: Affine, grow: f64) -> Option<RenderCommand> {
    if place.width() <= 0.0 || place.height() <= 0.0 { return None }
    let mut open = vec![];
    for (at, c) in so_far.iter().enumerate() { if is_push(c) { open.push(at); } else if matches!(c, RenderCommand::PopLayer) { open.pop(); } }
    let from = open.iter().rposition(|at| matches!(&so_far[*at], RenderCommand::PushLayer(l) if l.alpha < 0.9999 || l.blend != BlendMode::default()));
    let mut all = so_far[from.map_or(0, |n| open[n] + 1)..].to_vec();
    all.extend((from.map_or(0, |n| n + 1)..open.len()).map(|_| RenderCommand::PopLayer));
    let mut own = render(all, place)?;
    for e in effects { apply(&mut own, e, turn, grow, true); }
    Some(image(own))
}

/// The CSS filters work on the colours as they are, without how solid they are.
fn shade(dot: &mut [f32; 4], m: &[f32; 20]) {
    let a = dot[3];
    if a <= 0.0 { return }
    let c = [dot[0] / a, dot[1] / a, dot[2] / a, a];
    let new = [0, 5, 10, 15].map(|r| (m[r] * c[0] + m[r + 1] * c[1] + m[r + 2] * c[2] + m[r + 3] * c[3] + m[r + 4]).clamp(0.0, 1.0));
    *dot = [new[0] * new[3], new[1] * new[3], new[2] * new[3], new[3]];
}

fn apply(own: &mut Dots, effect: &FilterEffect, turn: Affine, grow: f64, mirror: bool) {
    match effect {
        FilterEffect::ColorMatrix(m) => for dot in &mut own.dots { shade(dot, &m.0); },
        FilterEffect::GaussianBlur(b) => blur(own, b.std_deviation_x as f64 * grow, mirror),
        FilterEffect::DropShadow(s) => {
            let [r, g, b, a] = s.color.components;
            let mut under = Dots { dots: own.dots.iter().map(|d| [r * a * d[3], g * a * d[3], b * a * d[3], a * d[3]]).collect(), ..*own };
            blur(&mut under, s.std_deviation_x as f64 * grow, false);
            let [a, b, c, d, ..] = turn.as_coeffs();
            let by = Vec2::new((a * s.dx as f64 + c * s.dy as f64) * SCALE, (b * s.dx as f64 + d * s.dy as f64) * SCALE);
            let (dx, dy) = (by.x.floor(), by.y.floor());
            let (fx, fy) = ((by.x - dx) as f32, (by.y - dy) as f32);
            let look = |x: i64, y: i64| if x < 0 || y < 0 || x >= own.wide as i64 || y >= own.tall as i64 { [0.0; 4] } else { under.dots[y as usize * own.wide + x as usize] };
            for y in 0..own.tall {
                for x in 0..own.wide {
                    let (sx, sy) = (x as i64 - dx as i64, y as i64 - dy as i64);
                    let mut from = look(sx, sy);
                    if fx > 0.001 || fy > 0.001 {
                        let (l, t, lt) = (look(sx - 1, sy), look(sx, sy - 1), look(sx - 1, sy - 1));
                        for n in 0..4 { from[n] = (from[n] * (1.0 - fx) + l[n] * fx) * (1.0 - fy) + (t[n] * (1.0 - fx) + lt[n] * fx) * fy; }
                    }
                    let dot = &mut own.dots[y * own.wide + x];
                    let clear = 1.0 - dot[3];
                    for n in 0..4 { dot[n] += from[n] * clear; }
                }
            }
        }
        _ => {}
    }
}

/// Blurs as Chrome's own renderer does: a small one by weight, a bigger one as three means, one after the other.
fn blur(own: &mut Dots, sigma: f64, mirror: bool) {
    if sigma <= 0.03 { return }
    let near = |at: i64, len: i64| if mirror { let at = at.rem_euclid(len * 2); if at < len { at } else { len * 2 - 1 - at } } else { at };
    let look = |line: &[[f32; 4]], at: i64| { let at = near(at, line.len() as i64); if at < 0 || at >= line.len() as i64 { [0.0; 4] } else { line[at as usize] } };
    let weights: Vec<f32> = {
        let far = (sigma * 3.0).ceil() as i64;
        let all: Vec<f64> = (-far..=far).map(|d| (-(d * d) as f64 / (2.0 * sigma * sigma)).exp()).collect();
        let sum: f64 = all.iter().sum();
        all.iter().map(|w| (w / sum) as f32).collect()
    };
    let window = (sigma * 3.0 * (2.0 * std::f64::consts::PI).sqrt() / 4.0 + 0.5).floor() as i64;
    // From where to where each mean goes, around its dot.
    let half = window / 2;
    let passes = if window % 2 == 1 { [(-half, half); 3] } else { [(-half, half - 1), (1 - half, half), (-half, half)] };
    let soften = |line: &mut Vec<[f32; 4]>, new: &mut Vec<[f32; 4]>| {
        if line.iter().all(|d| d[3] == 0.0) { return }
        if sigma < 2.0 {
            let far = weights.len() as i64 / 2;
            new.clear();
            new.extend((0..line.len() as i64).map(|at| {
                let mut sum = [0.0f32; 4];
                for (n, w) in weights.iter().enumerate() { let dot = look(line, at + n as i64 - far); for c in 0..4 { sum[c] += dot[c] * w; } }
                sum
            }));
            std::mem::swap(line, new);
            return;
        }
        for (from, to) in passes {
            let count = 1.0 / (to - from + 1) as f64;
            let mut sum = [0.0f64; 4];
            for at in from..=to { let dot = look(line, at); for c in 0..4 { sum[c] += dot[c] as f64; } }
            new.clear();
            for at in 0..line.len() as i64 {
                new.push(sum.map(|v| (v * count) as f32));
                let (add, off) = (look(line, at + to + 1), look(line, at + from));
                for c in 0..4 { sum[c] += add[c] as f64 - off[c] as f64; }
            }
            std::mem::swap(line, new);
        }
    };
    let (mut line, mut new) = (vec![], vec![]);
    for row in own.dots.chunks_exact_mut(own.wide) {
        line.clear();
        line.extend_from_slice(row);
        soften(&mut line, &mut new);
        row.copy_from_slice(&line);
    }
    for x in 0..own.wide {
        line.clear();
        line.extend((0..own.tall).map(|y| own.dots[y * own.wide + x]));
        soften(&mut line, &mut new);
        for (y, dot) in line.iter().enumerate() { own.dots[y * own.wide + x] = *dot; }
    }
}
