//! `transform` in three dimensions. The engine leaves it out and draws the element flat. Its box is worked out here, and
//! for the picture the element is drawn by itself first, and that is seen from where the page says.

use crate::dom::{DENSITY, rect_of, value_of};
use blitz_dom::{BaseDocument, NodeId};
use euclid::default::{Point3D, Transform3D};
use kurbo::{Affine, Rect};
use style::values::generics::{box_::Perspective, transform::Rotate};

/// How an element is turned, on the page, with the perspective of what it is in. Nothing if the engine does it itself.
pub fn turn(doc: &BaseDocument, id: NodeId) -> Option<Transform3D<f64>> {
    let node = doc.get_node(id).filter(|n| n.is_element())?;
    let style = node.primary_styles()?;
    let own = style.get_box();
    let around = |own: &style::values::computed::LengthPercentage, whole: f64| own.resolve(style::values::computed::CSSPixelLength::new(whole as f32)).px() as f64;
    let spin = match &own.rotate { Rotate::Rotate3D(x, y, z, angle) if *x != 0.0 || *y != 0.0 => Some((*x as f64, *y as f64, *z as f64, angle.radians64())), _ => None };
    if own.transform.0.is_empty() && spin.is_none() { return None }
    if node.transform().is_some() && spin.is_none() { return None }
    let at = rect_of(doc, id)?;
    let long = |v: f64| style::values::computed::CSSPixelLength::new(v as f32);
    let size = euclid::Rect::new(euclid::Point2D::new(long(0.0), long(0.0)), euclid::Size2D::new(long(at.width), long(at.height)));
    let (list, _) = own.transform.to_transform_3d_matrix_f64(Some(&size)).ok()?;
    // One that moves nothing, such as `translate(0, 0)`, is flat too, though the engine says nothing of it.
    if spin.is_none() && list.is_2d() { return None }
    let mut all = Transform3D::from_untyped(&list.to_untyped());
    if let Some((x, y, z, by)) = spin { let long = (x * x + y * y + z * z).sqrt(); all = all.then(&Transform3D::rotation(x / long, y / long, z / long, euclid::Angle::radians(by))); }
    let from = (at.x + around(&own.transform_origin.horizontal, at.width), at.y + around(&own.transform_origin.vertical, at.height), own.transform_origin.depth.px() as f64);
    all = Transform3D::translation(-from.0, -from.1, -from.2).then(&all).then(&Transform3D::translation(from.0, from.1, from.2));
    if let Some(up) = node.parent && let Some(style) = doc.get_node(up).and_then(|n| n.primary_styles()) && let Perspective::Length(far) = &style.get_box().perspective && let Some(at) = rect_of(doc, up) {
        let eye = &style.get_box().perspective_origin;
        let (x, y) = (at.x + around(&eye.horizontal, at.width), at.y + around(&eye.vertical, at.height));
        all = all.then(&Transform3D::translation(-x, -y, 0.0)).then(&Transform3D::perspective((far.0.px() as f64).max(1.0))).then(&Transform3D::translation(x, y, 0.0));
    }
    Some(all)
}

fn keeps(doc: &BaseDocument, id: NodeId) -> bool { value_of(doc, id, "transform-style") == "preserve-3d" }

/// The same with that of what it is in, where that keeps the depth of what is in it.
fn whole(doc: &BaseDocument, id: NodeId) -> Transform3D<f64> {
    let mut all = turn(doc, id).unwrap_or_default();
    let mut at = doc.get_node(id).and_then(|n| n.parent);
    while let Some(up) = at.filter(|up| keeps(doc, *up)) {
        if let Some(own) = turn(doc, up) { all = all.then(&own); }
        at = doc.get_node(up).and_then(|n| n.parent);
    }
    all
}

/// Where some points of an element come to. They are flat again unless what it is in keeps their depth.
pub fn move_points(doc: &BaseDocument, id: NodeId, own: &Transform3D<f64>, points: &mut [Point3D<f64>]) {
    for p in points.iter_mut() { if let Some(to) = own.transform_point3d(*p) { *p = to; } }
    if !doc.get_node(id).and_then(|n| n.parent).is_some_and(|up| keeps(doc, up)) { for p in points { p.z = 0.0; } }
}

/// Every element that has to be drawn by itself, with those in it that have to be drawn by themselves too.
pub fn all(doc: &BaseDocument) -> Vec<(NodeId, Vec<NodeId>)> {
    let mut out: Vec<(NodeId, Vec<NodeId>)> = vec![];
    for id in crate::fit::elements(doc, &None) {
        if turn(doc, id).is_none() { continue }
        let mut at = doc.get_node(id).and_then(|n| n.parent);
        while let Some(up) = at { if out.iter().any(|(own, _)| *own == up) { break } at = doc.get_node(up).and_then(|n| n.parent); }
        match at {
            // In one that is flat it is drawn along with it.
            Some(up) if !keeps(doc, up) => continue,
            Some(up) => if let Some(own) = out.iter_mut().find(|(own, _)| *own == up) { own.1.push(id); },
            None => {}
        }
        out.push((id, vec![]));
    }
    out
}

/// Puts a drawing of the page with only this element on it where the element is seen.
pub fn draw(scene: &mut impl anyrender::PaintScene, doc: &BaseDocument, id: NodeId, mut flat: anyrender::Scene, (w, h): (u32, u32)) {
    use anyrender::ImageRenderer;
    const SCALE: f64 = DENSITY as f64;
    let (Some(at), turn) = (rect_of(doc, id), whole(doc, id)) else { return };
    // From a dot of the picture to one of the page, and back.
    let m = [[turn.m11, turn.m21, turn.m41], [turn.m12, turn.m22, turn.m42], [turn.m14, turn.m24, turn.m44]];
    let small = |a: usize, b: usize, c: usize, d: usize| m[a][c] * m[b][d] - m[a][d] * m[b][c];
    let det = m[0][0] * small(1, 2, 1, 2) - m[0][1] * small(1, 2, 0, 2) + m[0][2] * small(1, 2, 0, 1);
    if det.abs() < 1e-9 { return }
    if det < 0.0 && value_of(doc, id, "backface-visibility") == "hidden" { return }
    let back = [
        [small(1, 2, 1, 2), -small(0, 2, 1, 2), small(0, 1, 1, 2)],
        [-small(1, 2, 0, 2), small(0, 2, 0, 2), -small(0, 1, 0, 2)],
        [small(1, 2, 0, 1), -small(0, 2, 0, 1), small(0, 1, 0, 1)],
    ].map(|row| row.map(|v| v / det));
    let put = |m: &[[f64; 3]; 3], x: f64, y: f64| { let [a, b, c] = [0, 1, 2].map(|r| m[r][0] * x + m[r][1] * y + m[r][2]); (a / c, b / c, c) };
    // With room for its shadow.
    let round = Rect::new(at.x, at.y, at.x + at.width, at.y + at.height).inflate(40.0, 40.0);
    let ends = [(round.x0, round.y0), (round.x1, round.y0), (round.x1, round.y1), (round.x0, round.y1)].map(|(x, y)| put(&m, x, y));
    if ends.iter().any(|e| e.2 <= 0.0) { return }
    let most = |by: fn(f64, f64) -> f64, of: fn(&(f64, f64, f64)) -> f64| ends.iter().map(of).reduce(by).unwrap_or(0.0) * SCALE;
    let (x0, y0) = (most(f64::min, |e| e.0).floor().max(0.0), most(f64::min, |e| e.1).floor().max(0.0));
    let (x1, y1) = (most(f64::max, |e| e.0).ceil().min(w as f64), most(f64::max, |e| e.1).ceil().min(h as f64));
    if x1 <= x0 || y1 <= y0 { return }
    let (left, top) = ((round.x0 * SCALE).floor(), (round.y0 * SCALE).floor());
    let (wide, tall) = ((round.width() * SCALE).ceil().min(8000.0) as usize, (round.height() * SCALE).ceil().min(8000.0) as usize);
    crate::steps::finish(&mut flat, w, h);
    let mut from = vec![];
    anyrender_vello_cpu::VelloCpuImageRenderer::new(wide as u32, tall as u32).render_to_vec(|own| anyrender::PaintScene::append_scene(own, crate::dom::effects::finish(flat, w, h), Affine::translate((-left, -top))), &mut from);
    let (cols, rows) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut out = vec![0u8; cols * rows * 4];
    let dot = |x: i64, y: i64, c: usize| if x < 0 || y < 0 || x >= wide as i64 || y >= tall as i64 { 0.0 } else { from[(y as usize * wide + x as usize) * 4 + c] as f64 };
    for y in 0..rows {
        for x in 0..cols {
            // Four looks at each dot, each between the four nearest.
            let mut sum = [0.0f64; 4];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let (sx, sy, _) = put(&back, (x0 + x as f64 + dx) / SCALE, (y0 + y as f64 + dy) / SCALE);
                let (sx, sy) = (sx * SCALE - left - 0.5, sy * SCALE - top - 0.5);
                if sx < -1.0 || sy < -1.0 || sx > wide as f64 || sy > tall as f64 { continue }
                let (ix, iy) = (sx.floor(), sy.floor());
                let (fx, fy) = (sx - ix, sy - iy);
                let (ix, iy) = (ix as i64, iy as i64);
                for (c, sum) in sum.iter_mut().enumerate() { *sum += (dot(ix, iy, c) * (1.0 - fx) + dot(ix + 1, iy, c) * fx) * (1.0 - fy) + (dot(ix, iy + 1, c) * (1.0 - fx) + dot(ix + 1, iy + 1, c) * fx) * fy; }
            }
            for (c, sum) in sum.iter().enumerate() { out[(y * cols + x) * 4 + c] = (sum / 4.0).round() as u8; }
        }
    }
    let image = peniko::ImageData { data: peniko::Blob::from(out), format: peniko::ImageFormat::Rgba8, alpha_type: peniko::ImageAlphaType::AlphaPremultiplied, width: cols as u32, height: rows as u32 };
    let brush = peniko::ImageBrush::new(image);
    scene.draw_image(brush.as_ref(), Affine::translate((x0, y0)));
}
