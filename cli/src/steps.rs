//! The filters of SVG drawings, step by step. The renderer knows only a blur and a shadow. So what a filter works on is
//! drawn on its own, taken through each of its steps dot by dot, and put in its place.
use crate::dom::effects::{Dots, blur, bounds, image, is_push, render, shade};
use anyrender::filters::{EdgeMode, FilterColorSpace, FilterEffect, FilterInput, FilterSource, component_transfer::TransferFunction, composite::CompositeOperator, displacement::ColorChannel, morphology::MorphologyOperator, turbulence::{TurbulenceFilter, TurbulenceType}};
use anyrender::recording::{RenderCommand, Scene};
use anyrender::{Filter, PaintScene};
use kurbo::{Affine, Point, Rect, Shape, Vec2};
use peniko::Mix;

type Dot = [f32; 4];

/// Whether it is the filter of a drawing. One that comes from CSS starts with what is there, and doesn't say so.
fn is_drawn(filter: &Filter) -> bool {
    filter.nodes().first().is_some_and(|n| n.inputs.primary.is_some() || matches!(n.effect, FilterEffect::Flood(_) | FilterEffect::Turbulence(_) | FilterEffect::Image(_)))
}

/// The same drawing with those filters done. `w` and `h` are the size of the picture.
pub fn finish(scene: &mut Scene, w: u32, h: u32) {
    let any = |c: &RenderCommand| matches!(c, RenderCommand::PushLayer(l) if l.filter.as_ref().is_some_and(|f| is_drawn(f)));
    if !scene.commands.iter().any(|c| any(c) || is_mask(c)) { return }
    let all = std::mem::take(&mut scene.commands);
    scene.commands = run(all, Rect::new(0.0, 0.0, w as f64, h as f64));
}

/// A mask that goes by how light it is. The renderer takes each for one that goes by how solid it is.
fn is_mask(c: &RenderCommand) -> bool { matches!(c, RenderCommand::PushMaskLayer(m) if m.mode == anyrender::MaskMode::Luminance) }

fn run(all: Vec<RenderCommand>, room: Rect) -> Vec<RenderCommand> {
    let mut out = vec![];
    // What is in each filter that is open, and how many layers are open inside it.
    let mut open: Vec<(RenderCommand, Vec<RenderCommand>, usize)> = vec![];
    for c in all {
        if is_mask(&c) || matches!(&c, RenderCommand::PushLayer(layer) if layer.filter.as_ref().is_some_and(|f| is_drawn(f))) {
            open.push((c, vec![], 0));
            continue;
        }
        if let Some((_, inside, deep)) = open.last_mut() {
            let ends = matches!(c, RenderCommand::PopLayer) && *deep == 0;
            if !ends {
                if is_push(&c) { *deep += 1; } else if matches!(c, RenderCommand::PopLayer) { *deep -= 1; }
                inside.push(c);
                continue;
            }
            let Some((mut layer, inside, _)) = open.pop() else { unreachable!() };
            let done = match &mut layer {
                RenderCommand::PushLayer(layer) => layer.filter.take().and_then(|f| all_steps(inside, &f, layer.transform, room)),
                _ => lightness(inside, room),
            };
            let to = open.last_mut().map_or(&mut out, |(_, inside, _)| inside);
            // Behind a mask with nothing in it there is nothing to see, while a filter that comes to nothing can go.
            if done.is_some() || matches!(layer, RenderCommand::PushMaskLayer(_)) { to.push(layer); to.extend(done); to.push(RenderCommand::PopLayer); }
            continue;
        }
        out.push(c);
    }
    out
}

fn lightness(inside: Vec<RenderCommand>, room: Rect) -> Option<RenderCommand> {
    let mut own = render_within(inside, room)?;
    for d in &mut own.dots { *d = [0.0, 0.0, 0.0, 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2]]; }
    Some(image(own))
}

fn render_within(inside: Vec<RenderCommand>, room: Rect) -> Option<Dots> {
    let r = bounds(&inside)?.intersect(room);
    if r.width() <= 0.0 || r.height() <= 0.0 { return None }
    render(inside, r)
}

/// What a step came to, and whether its colours are as light as they look or as their numbers say.
#[derive(Clone)]
struct Done { dots: std::rc::Rc<Vec<Dot>>, linear: bool }

fn to_linear(v: f32) -> f32 { if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn to_web(v: f32) -> f32 { if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } }

fn turned(dots: &mut [Dot], linear: bool) {
    let by = if linear { to_linear } else { to_web };
    let table: Vec<f32> = (0..=4095).map(|n| by(n as f32 / 4095.0)).collect();
    for d in dots.iter_mut().filter(|d| d[3] > 0.0) {
        for c in 0..3 { d[c] = table[((d[c] / d[3]).clamp(0.0, 1.0) * 4095.0 + 0.5) as usize] * d[3]; }
    }
}

fn all_steps(inside: Vec<RenderCommand>, filter: &Filter, turn: Affine, room: Rect) -> Option<RenderCommand> {
    let nodes = filter.nodes();
    let [a, b, c, d, ..] = turn.as_coeffs();
    let (grow_x, grow_y) = (a.hypot(b), c.hypot(d));
    // Dots just out of the picture can still come into it.
    let far = nodes.iter().map(|n| match &n.effect {
        FilterEffect::GaussianBlur(b) => 3.0 * b.std_deviation_x.max(b.std_deviation_y) as f64,
        FilterEffect::DropShadow(s) => 3.0 * s.std_deviation_x.max(s.std_deviation_y) as f64 + s.dx.abs().max(s.dy.abs()) as f64,
        FilterEffect::Offset(by) => by.x.abs().max(by.y.abs()),
        FilterEffect::Morphology(m) => m.radius_x.max(m.radius_y) as f64,
        FilterEffect::DisplacementMap(m) => m.scale.abs() as f64 / 2.0,
        FilterEffect::Tile => 4000.0,
        _ => 0.0,
    }).sum::<f64>() * grow_x.max(grow_y);
    let region = nodes.iter().map(|n| n.region).reduce(|a, b| a.union(b))?;
    let r = turn.transform_rect_bbox(region).expand().intersect(room.inflate(far.min(8000.0), far.min(8000.0)).expand());
    if r.width() <= 0.0 || r.height() <= 0.0 { return None }
    let (wide, tall) = (r.width() as usize, r.height() as usize);
    let blank = || Dots { left: r.x0 as i64, top: r.y0 as i64, wide, tall, dots: vec![[0.0; 4]; wide * tall] };
    let source = if bounds(&inside).is_some() { render(inside, r)? } else { blank() };
    let source = Done { dots: std::rc::Rc::new(source.dots), linear: false };
    let mut done: Vec<Option<Done>> = vec![];
    // Where each is last asked for, so as not to keep them all.
    let mut last = vec![0; nodes.len()];
    for (at, n) in nodes.iter().enumerate() { for i in [&n.inputs.primary, &n.inputs.secondary].into_iter().flatten() { if let FilterInput::Result(id) = i { last[id.0 as usize] = at; } } }
    let back = turn.inverse();
    // Whether a dot is in a box of the drawing. A box that stands straight is cut at whole dots.
    let straight = b.abs() < 1e-9 && c.abs() < 1e-9;
    for (at, node) in nodes.iter().enumerate() {
        let linear = node.color_space == FilterColorSpace::LinearRgb;
        let get = |input: &Option<FilterInput>| -> Vec<Dot> {
            let own = match input {
                Some(FilterInput::Result(id)) => done[id.0 as usize].clone(),
                Some(FilterInput::Source(FilterSource::SourceAlpha)) => return source.dots.iter().map(|d| [0.0, 0.0, 0.0, d[3]]).collect(),
                _ => Some(source.clone()),
            };
            let Some(own) = own else { return vec![[0.0; 4]; wide * tall] };
            let mut dots = std::rc::Rc::unwrap_or_clone(own.dots);
            if own.linear != linear { turned(&mut dots, linear); }
            dots
        };
        let moved = |by: Vec2| Vec2::new(a * by.x + c * by.y, b * by.x + d * by.y);
        let place = |dots: Vec<Dot>| Dots { left: r.x0 as i64, top: r.y0 as i64, wide, tall, dots };
        let colour = |c: peniko::Color| { let [r, g, b, a] = c.components; let by = |v: f32| if linear { to_linear(v) } else { v } * a; [by(r), by(g), by(b), a] };
        let mut own = match &node.effect {
            FilterEffect::Flood(c) => vec![colour(*c); wide * tall],
            FilterEffect::ColorMatrix(m) => { let mut own = get(&node.inputs.primary); for d in &mut own { shade(d, &m.0); } own }
            FilterEffect::GaussianBlur(b) => {
                let mut own = place(get(&node.inputs.primary));
                blur(&mut own, b.std_deviation_x as f64 * grow_x, b.std_deviation_y as f64 * grow_y, b.edge_mode == EdgeMode::Mirror);
                own.dots
            }
            FilterEffect::DropShadow(s) => {
                let own = get(&node.inputs.primary);
                let ink = colour(s.color);
                let mut under = place(own.iter().map(|d| ink.map(|v| v * d[3])).collect());
                blur(&mut under, s.std_deviation_x as f64 * grow_x, s.std_deviation_y as f64 * grow_y, false);
                let under = shifted(&under.dots, wide, tall, moved(Vec2::new(s.dx as f64, s.dy as f64)));
                own.iter().zip(under).map(|(d, u)| std::array::from_fn(|c| d[c] + u[c] * (1.0 - d[3]))).collect()
            }
            FilterEffect::Offset(by) => { let own = get(&node.inputs.primary); if *by == Vec2::ZERO { own } else { shifted(&own, wide, tall, moved(*by)) } }
            FilterEffect::Composite(how) => {
                let (over, under) = (get(&node.inputs.primary), get(&node.inputs.secondary));
                over.iter().zip(&under).map(|(s, d)| {
                    let mix = |a: f32, b: f32| std::array::from_fn(|c| (s[c] * a + d[c] * b).clamp(0.0, 1.0));
                    match how {
                        CompositeOperator::Over => mix(1.0, 1.0 - s[3]),
                        CompositeOperator::In => mix(d[3], 0.0),
                        CompositeOperator::Out => mix(1.0 - d[3], 0.0),
                        CompositeOperator::Atop => mix(d[3], 1.0 - s[3]),
                        CompositeOperator::Xor => mix(1.0 - d[3], 1.0 - s[3]),
                        CompositeOperator::Lighter => mix(1.0, 1.0),
                        CompositeOperator::Arithmetic(k) => {
                            let new: Dot = std::array::from_fn(|c| (k.k1 * s[c] * d[c] + k.k2 * s[c] + k.k3 * d[c] + k.k4).clamp(0.0, 1.0));
                            [new[0].min(new[3]), new[1].min(new[3]), new[2].min(new[3]), new[3]]
                        }
                    }
                }).collect()
            }
            FilterEffect::Blend(how) => { let (over, under) = (get(&node.inputs.primary), get(&node.inputs.secondary)); over.iter().zip(&under).map(|(s, d)| blended(*how, s, d)).collect() }
            FilterEffect::Morphology(m) => {
                let grows = matches!(m.operator, MorphologyOperator::Dilate);
                spread(get(&node.inputs.primary), wide, tall, (m.radius_x as f64 * grow_x).round() as usize, (m.radius_y as f64 * grow_y).round() as usize, grows)
            }
            FilterEffect::ComponentTransfer(t) => {
                let tables = [&t.red_function, &t.green_function, &t.blue_function, &t.alpha_function].map(|f| (0..=1023).map(|n| transfer(f, n as f32 / 1023.0)).collect::<Vec<f32>>());
                let look = |c: usize, v: f32| tables[c][(v.clamp(0.0, 1.0) * 1023.0 + 0.5) as usize];
                let mut own = get(&node.inputs.primary);
                for d in &mut own {
                    let part = |v: f32| if d[3] > 0.0 { v / d[3] } else { 0.0 };
                    let alpha = look(3, d[3]);
                    *d = [look(0, part(d[0])) * alpha, look(1, part(d[1])) * alpha, look(2, part(d[2])) * alpha, alpha];
                }
                own
            }
            FilterEffect::Tile => {
                let own = get(&node.inputs.primary);
                let from = match &node.inputs.primary { Some(FilterInput::Result(id)) => nodes[id.0 as usize].subregion, _ => node.region };
                let from = turn.transform_rect_bbox(from);
                let (w, h) = (from.width().round().max(1.0), from.height().round().max(1.0));
                let start = ((from.x0 - r.x0).round(), (from.y0 - r.y0).round());
                (0..wide * tall).map(|n| {
                    let (x, y) = (((n % wide) as f64 - start.0).rem_euclid(w) + start.0, ((n / wide) as f64 - start.1).rem_euclid(h) + start.1);
                    if x < 0.0 || y < 0.0 || x >= wide as f64 || y >= tall as f64 { [0.0; 4] } else { own[y as usize * wide + x as usize] }
                }).collect()
            }
            FilterEffect::Image(own) => {
                let mut scene = Scene::new();
                scene.append_scene(own.scene.clone(), turn);
                let mut dots = render(scene.commands, r)?.dots;
                if linear { turned(&mut dots, true); }
                dots
            }
            FilterEffect::Turbulence(own) => noise(own, node.subregion, wide, tall, |x, y| back * Point::new(r.x0 + x as f64 + 0.5, r.y0 + y as f64 + 0.5)),
            FilterEffect::DisplacementMap(m) => {
                let (own, map) = (get(&node.inputs.primary), get(&node.inputs.secondary));
                let part = |d: &Dot, which: &ColorChannel| match which {
                    ColorChannel::Alpha => d[3],
                    other => if d[3] > 0.0 { d[match other { ColorChannel::Red => 0, ColorChannel::Green => 1, _ => 2 }] / d[3] } else { 0.0 },
                };
                map.iter().enumerate().map(|(n, d)| {
                    let by = moved(Vec2::new(m.scale as f64 * (part(d, &m.x_channel) - 0.5) as f64, m.scale as f64 * (part(d, &m.y_channel) - 0.5) as f64));
                    let (x, y) = (((n % wide) as f64 + 0.5 + by.x).floor(), ((n / wide) as f64 + 0.5 + by.y).floor());
                    if x < 0.0 || y < 0.0 || x >= wide as f64 || y >= tall as f64 { [0.0; 4] } else { own[y as usize * wide + x as usize] }
                }).collect()
            }
            // Left as it was: see README.md.
            FilterEffect::ConvolveMatrix(_) | FilterEffect::DiffuseLighting(_) | FilterEffect::SpecularLighting(_) => get(&node.inputs.primary),
        };
        let cut = node.subregion;
        let on = turn.transform_rect_bbox(cut);
        let on = Rect::new(on.x0.round(), on.y0.round(), on.x1.round(), on.y1.round());
        for y in 0..tall {
            for x in 0..wide {
                let at = Point::new(r.x0 + x as f64 + 0.5, r.y0 + y as f64 + 0.5);
                if !(if straight { on.contains(at) } else { cut.contains(back * at) }) { own[y * wide + x] = [0.0; 4]; }
            }
        }
        done.push(Some(Done { dots: std::rc::Rc::new(own), linear }));
        for n in 0..at { if last[n] <= at { done[n] = None; } }
    }
    let end = done.swap_remove(filter.output().0 as usize)?;
    let mut dots = std::rc::Rc::unwrap_or_clone(end.dots);
    if end.linear { turned(&mut dots, false); }
    Some(image(Dots { left: r.x0 as i64, top: r.y0 as i64, wide, tall, dots }))
}

fn shifted(from: &[Dot], wide: usize, tall: usize, by: Vec2) -> Vec<Dot> {
    let (dx, dy) = (by.x.floor(), by.y.floor());
    let (fx, fy) = ((by.x - dx) as f32, (by.y - dy) as f32);
    let look = |x: i64, y: i64| if x < 0 || y < 0 || x >= wide as i64 || y >= tall as i64 { [0.0; 4] } else { from[y as usize * wide + x as usize] };
    let still = fx < 0.001 && fy < 0.001;
    (0..wide * tall).map(|n| {
        let (x, y) = ((n % wide) as i64 - dx as i64, (n / wide) as i64 - dy as i64);
        let own = look(x, y);
        if still { return own }
        let (l, t, lt) = (look(x - 1, y), look(x, y - 1), look(x - 1, y - 1));
        std::array::from_fn(|c| (own[c] * (1.0 - fx) + l[c] * fx) * (1.0 - fy) + (t[c] * (1.0 - fx) + lt[c] * fx) * fy)
    }).collect()
}

/// The most, or the least, of the dots around each.
fn spread(mut dots: Vec<Dot>, wide: usize, tall: usize, rx: usize, ry: usize, grows: bool) -> Vec<Dot> {
    let pick = |a: f32, b: f32| if grows { a.max(b) } else { a.min(b) };
    let mut pass = |count: usize, len: usize, step: usize, next: usize, far: usize| {
        if far == 0 { return }
        let mut line = vec![[0.0f32; 4]; len];
        for n in 0..count {
            for (at, d) in line.iter_mut().enumerate() { *d = dots[n * next + at * step]; }
            for at in 0..len {
                // Out of the picture there is nothing.
                let edge = at < far || at + far >= len;
                let mut own = if edge && !grows { [0.0; 4] } else { line[at] };
                if grows || !edge { for d in &line[at.saturating_sub(far)..(at + far + 1).min(len)] { for c in 0..4 { own[c] = pick(own[c], d[c]); } } }
                dots[n * next + at * step] = own;
            }
        }
    };
    pass(tall, wide, 1, wide, rx);
    pass(wide, tall, wide, 1, ry);
    dots
}

fn transfer(how: &TransferFunction, v: f32) -> f32 {
    match how {
        TransferFunction::Identity => v,
        TransferFunction::Table(all) => {
            let n = all.len() - 1;
            let k = ((v * n as f32) as usize).min(n.saturating_sub(1));
            all[k] + (v * n as f32 - k as f32) * (all[(k + 1).min(n)] - all[k])
        }
        TransferFunction::Discrete(all) => all[((v * all.len() as f32) as usize).min(all.len() - 1)],
        TransferFunction::Linear(l) => l.slope * v + l.intercept,
        TransferFunction::Gamma(g) => g.amplitude * v.powf(g.exponent) + g.offset,
    }.clamp(0.0, 1.0)
}

/// `s` over `d`, as CSS says each way to blend goes.
fn blended(how: Mix, s: &Dot, d: &Dot) -> Dot {
    let part = |v: &Dot| if v[3] > 0.0 { [v[0] / v[3], v[1] / v[3], v[2] / v[3]] } else { [0.0; 3] };
    let (cs, cb) = (part(s), part(d));
    let light = |c: [f32; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let with_light = |c: [f32; 3], l: f32| {
        let by = l - light(c);
        let c = c.map(|v| v + by);
        let (l, n, x) = (light(c), c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        let c = if n < 0.0 { c.map(|v| l + (v - l) * l / (l - n)) } else { c };
        if x > 1.0 { c.map(|v| l + (v - l) * (1.0 - l) / (x - l)) } else { c }
    };
    let rich = |c: [f32; 3]| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
    let with_rich = |c: [f32; 3], s: f32| { let (n, all) = (c[0].min(c[1]).min(c[2]), rich(c)); c.map(|v| if all > 0.0 { (v - n) * s / all } else { 0.0 }) };
    let hard = |b: f32, s: f32| if s <= 0.5 { b * 2.0 * s } else { let s = 2.0 * s - 1.0; b + s - b * s };
    let each = |f: &dyn Fn(f32, f32) -> f32| std::array::from_fn::<f32, 3, _>(|c| f(cb[c], cs[c]));
    let new = match how {
        Mix::Multiply => each(&|b, s| b * s),
        Mix::Screen => each(&|b, s| b + s - b * s),
        Mix::Overlay => each(&|b, s| hard(s, b)),
        Mix::Darken => each(&|b, s| b.min(s)),
        Mix::Lighten => each(&|b, s| b.max(s)),
        Mix::ColorDodge => each(&|b, s| if b <= 0.0 { 0.0 } else if s >= 1.0 { 1.0 } else { (b / (1.0 - s)).min(1.0) }),
        Mix::ColorBurn => each(&|b, s| if b >= 1.0 { 1.0 } else if s <= 0.0 { 0.0 } else { 1.0 - ((1.0 - b) / s).min(1.0) }),
        Mix::HardLight => each(&hard),
        Mix::SoftLight => each(&|b, s| if s <= 0.5 { b - (1.0 - 2.0 * s) * b * (1.0 - b) } else { b + (2.0 * s - 1.0) * (if b <= 0.25 { ((16.0 * b - 12.0) * b + 4.0) * b } else { b.sqrt() } - b) }),
        Mix::Difference => each(&|b, s| (b - s).abs()),
        Mix::Exclusion => each(&|b, s| b + s - 2.0 * b * s),
        Mix::Hue => with_light(with_rich(cs, rich(cb)), light(cb)),
        Mix::Saturation => with_light(with_rich(cb, rich(cs)), light(cb)),
        Mix::Color => with_light(cs, light(cb)),
        Mix::Luminosity => with_light(cb, light(cs)),
        _ => cs,
    };
    let mix = |c: usize| (1.0 - d[3]) * s[c] + (1.0 - s[3]) * d[c] + s[3] * d[3] * new[c];
    [mix(0), mix(1), mix(2), s[3] + d[3] * (1.0 - s[3])]
}

/// The noise of feTurbulence, with the numbers that the SVG standard gives for it.
fn noise(how: &TurbulenceFilter, tile: Rect, wide: usize, tall: usize, place: impl Fn(usize, usize) -> Point + Sync) -> Vec<Dot> {
    const SIZE: usize = 256;
    let mut seed = { let s = how.seed as i64; if s <= 0 { -(s % 2147483646) + 1 } else { s.min(2147483646) } };
    let mut next = || { let r = 16807 * (seed % 127773) - 2836 * (seed / 127773); seed = if r <= 0 { r + 2147483647 } else { r }; seed };
    let mut lattice = [0usize; SIZE * 2 + 2];
    let mut slopes = vec![[[0.0f64; 2]; SIZE * 2 + 2]; 4];
    for all in slopes.iter_mut() {
        for (i, own) in all.iter_mut().take(SIZE).enumerate() {
            lattice[i] = i;
            for v in own.iter_mut() { *v = ((next() % (2 * SIZE as i64)) - SIZE as i64) as f64 / SIZE as f64; }
            let long = own[0].hypot(own[1]);
            if long > 0.0 { *own = own.map(|v| v / long); }
        }
    }
    for i in (1..SIZE).rev() { lattice.swap(i, next() as usize % SIZE); }
    for i in 0..SIZE + 2 { lattice[SIZE + i] = lattice[i]; for all in slopes.iter_mut() { all[SIZE + i] = all[i]; } }
    let (mut fx, mut fy) = (how.base_frequency_x as f64, how.base_frequency_y as f64);
    if how.stitch_tiles {
        let fit = |f: f64, size: f64| if f <= 0.0 || size <= 0.0 { f } else { let (low, high) = ((size * f).floor() / size, (size * f).ceil() / size); if low > 0.0 && f / low < high / f { low } else { high } };
        (fx, fy) = (fit(fx, tile.width()), fit(fy, tile.height()));
    }
    let at = |slopes: &[[f64; 2]], x: f64, y: f64, wrap: Option<[i64; 4]>| {
        let (tx, ty) = (x + 4096.0, y + 4096.0);
        let (mut x0, mut y0) = (tx as i64, ty as i64);
        let (rx0, ry0) = (tx - x0 as f64, ty - y0 as f64);
        let (mut x1, mut y1) = (x0 + 1, y0 + 1);
        if let Some([w, h, wx, wy]) = wrap {
            if x0 >= wx { x0 -= w; }
            if x1 >= wx { x1 -= w; }
            if y0 >= wy { y0 -= h; }
            if y1 >= wy { y1 -= h; }
        }
        let [x0, x1, y0, y1] = [x0, x1, y0, y1].map(|v| (v & 255) as usize);
        let (rx1, ry1) = (rx0 - 1.0, ry0 - 1.0);
        let (i, j) = (lattice[x0], lattice[x1]);
        let ease = |t: f64| t * t * (3.0 - 2.0 * t);
        let (sx, sy) = (ease(rx0), ease(ry0));
        let dot = |n: usize, x: f64, y: f64| x * slopes[n][0] + y * slopes[n][1];
        let top = { let (u, v) = (dot(lattice[i + y0], rx0, ry0), dot(lattice[j + y0], rx1, ry0)); u + sx * (v - u) };
        let low = { let (u, v) = (dot(lattice[i + y1], rx0, ry1), dot(lattice[j + y1], rx1, ry1)); u + sx * (v - u) };
        top + sy * (low - top)
    };
    let fractal = matches!(how.turbulence_type, TurbulenceType::FractalNoise);
    let octaves = how.num_octaves.min(12);
    let row = |y: usize| -> Vec<Dot> {
        (0..wide).map(|x| {
            let p = place(x, y);
            let own: Dot = std::array::from_fn(|c| {
                let (mut sum, mut vx, mut vy, mut ratio) = (0.0, p.x * fx, p.y * fy, 1.0);
                let mut wrap = how.stitch_tiles.then(|| { let (w, h) = ((tile.width() * fx + 0.5) as i64, (tile.height() * fy + 0.5) as i64); [w, h, (tile.x0 * fx) as i64 + 4096 + w, (tile.y0 * fy) as i64 + 4096 + h] });
                for _ in 0..octaves {
                    let n = at(&slopes[c], vx, vy, wrap);
                    sum += if fractal { n } else { n.abs() } / ratio;
                    (vx, vy, ratio) = (vx * 2.0, vy * 2.0, ratio * 2.0);
                    if let Some(w) = &mut wrap { *w = [w[0] * 2, w[1] * 2, 2 * w[2] - 4096, 2 * w[3] - 4096]; }
                }
                (if fractal { (sum + 1.0) / 2.0 } else { sum }).clamp(0.0, 1.0) as f32
            });
            [own[0] * own[3], own[1] * own[3], own[2] * own[3], own[3]]
        }).collect()
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(tall.max(1));
    let each = tall.div_ceil(cores).max(1);
    let row = &row;
    std::thread::scope(|on| {
        let all: Vec<_> = (0..tall).step_by(each).map(|from| on.spawn(move || (from..(from + each).min(tall)).flat_map(row).collect::<Vec<Dot>>())).collect();
        all.into_iter().flat_map(|one| one.join().unwrap_or_default()).collect()
    })
}

/// A picture drawn at less than half its size is first made smaller, half by half, as Chrome does. Otherwise most of its
/// dots would be left out.
pub fn smooth(scene: &mut Scene) { smaller(scene, Affine::IDENTITY, &mut Default::default()); }

type Smaller = std::collections::HashMap<(u64, u32), peniko::ImageData>;

fn smaller(scene: &mut Scene, turn: Affine, made: &mut Smaller) {
    for c in &mut scene.commands {
        let RenderCommand::Fill(own) = c else { continue };
        let place = turn * own.transform * own.brush_transform.unwrap_or_default();
        if let anyrender::Paint::Pattern(pattern) = &mut own.brush {
            let has = |c: &RenderCommand| matches!(c, RenderCommand::Fill(f) if matches!(f.brush, anyrender::Paint::Image(_)));
            if pattern.scene().commands.iter().any(has) {
                let mut scene = pattern.scene().clone();
                smaller(&mut scene, place, made);
                *pattern = anyrender::Pattern::new(scene, pattern.tile());
            }
            continue;
        }
        let anyrender::Paint::Image(brush) = &mut own.brush else { continue };
        if brush.sampler.quality == peniko::ImageQuality::Low { continue }
        let [a, b, c, d, ..] = place.as_coeffs();
        let size = a.hypot(b).max(c.hypot(d));
        if size <= 0.0 || size > 0.5 { continue }
        let times = ((1.0 / size).log2() + 1e-6).floor().min(12.0) as u32;
        let (wide, tall) = (brush.image.width, brush.image.height);
        let new = made.entry((brush.image.data.id(), times)).or_insert_with(|| (0..times).fold(brush.image.clone(), |image, _| halved(&image))).clone();
        let by = Affine::scale_non_uniform(wide as f64 / new.width as f64, tall as f64 / new.height as f64);
        // One that is drawn once ends at its edge, and does not start again.
        let shape = own.shape.bounding_box();
        let whole = own.brush_transform.unwrap_or_default().transform_rect_bbox(Rect::new(0.0, 0.0, wide as f64, tall as f64)).inflate(0.01, 0.01);
        if whole.contains(shape.origin()) && whole.contains(Point::new(shape.x1, shape.y1)) { (brush.sampler.x_extend, brush.sampler.y_extend) = (peniko::Extend::Pad, peniko::Extend::Pad); }
        brush.image = new;
        own.brush_transform = Some(own.brush_transform.unwrap_or_default() * by);
    }
}

fn halved(from: &peniko::ImageData) -> peniko::ImageData {
    let (w, h) = (from.width as usize, from.height as usize);
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let dots = from.data.data();
    let whole = from.alpha_type == peniko::ImageAlphaType::AlphaPremultiplied;
    // What goes into each new dot along one side. Of an odd number, the one in the middle goes to both.
    let from_which = |at: usize, len: usize| if len == 1 { vec![(0, 4u32)] } else if len % 2 == 1 { vec![(at * 2, 1), (at * 2 + 1, 2), (at * 2 + 2, 1)] } else { vec![(at * 2, 2), (at * 2 + 1, 2)] };
    let across: Vec<_> = (0..nw).map(|x| from_which(x, w)).collect();
    let mut out = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        let down = from_which(y, h);
        for across in &across {
            let (mut sum, mut solid) = ([0u32; 3], 0u32);
            for (y, more) in &down {
                for (x, much) in across {
                    let d = &dots[(y * w + x) * 4..][..4];
                    let a = d[3] as u32 * more * much;
                    solid += a;
                    for c in 0..3 { sum[c] += d[c] as u32 * if whole { more * much * 255 } else { a }; }
                }
            }
            let by = if whole { 16 * 255 } else { solid.max(1) };
            out.extend(sum.map(|v| ((v + by / 2) / by) as u8));
            out.push(((solid + 8) / 16) as u8);
        }
    }
    peniko::ImageData { data: peniko::Blob::from(out), width: nw as u32, height: nh as u32, ..from.clone() }
}
