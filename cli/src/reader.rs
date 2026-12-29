//! The parts of ../skills/diff-anything/read-pictures.js that look at every dot, for a script engine that is slow at
//! that. Each is the function of the same name there, to the letter: that file says what they are for, and runs its own
//! where these are not offered.
use rquickjs::{Ctx, Function, Object, Result, TypedArray};

type Dots<'js> = TypedArray<'js, u32>;

fn near(p: u32, q: u32, t: i32) -> bool {
    let part = |by: u32| ((p >> by & 255) as i32 - (q >> by & 255) as i32).abs() <= t;
    part(0) && part(8) && part(16)
}
/// What a typed array holds. Nothing here runs script while it looks, so it stays where it is.
fn seen<'a, T: Copy>(all: &'a TypedArray<'_, T>) -> &'a [T] {
    match all.as_raw() {
        // SAFETY: the engine keeps the array for as long as `all` holds it, with room for `len` bytes, set on its own size.
        Some(raw) if raw.len() > 0 => unsafe { std::slice::from_raw_parts(raw.as_ptr().cast(), raw.len() / size_of::<T>()) },
        _ => &[],
    }
}

struct Thing { x0: usize, y0: usize, x1: usize, y1: usize, ink: usize }

fn things(p: &[u32], w: usize, h: usize, k: usize, t: i32) -> Vec<Thing> {
    let mut m = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let at = y * w + x;
            if x + 1 < w && !near(p[at], p[at + 1], t) { m[at] = 1; m[at + 1] = 1; }
            if y + 1 < h && !near(p[at], p[at + w], t) { m[at] = 1; m[at + w] = 1; }
        }
    }
    let mut j = m.clone();
    for y in 0..h {
        let mut last = None;
        for x in (0..w).filter(|x| m[y * w + x] == 1) {
            if let Some(l) = last && x - l > 1 && x - l <= 9 * k { j[y * w + l..y * w + x].fill(1); }
            last = Some(x);
        }
    }
    let mut last = vec![usize::MAX; w];
    for y in 0..h {
        for x in 0..w {
            if m[y * w + x] == 0 { continue; }
            let l = last[x];
            if l != usize::MAX && y - l > 1 && y - l <= 3 * k { for t in l..y { j[t * w + x] = 1; } }
            last[x] = y;
        }
    }
    let (mut out, mut todo) = (vec![], vec![]);
    for s in 0..j.len() {
        if j[s] != 1 { continue; }
        let mut o = Thing { x0: w, y0: h, x1: 0, y1: 0, ink: 0 };
        // Two for one that has been seen.
        j[s] = 2;
        todo.push(s);
        while let Some(at) = todo.pop() {
            let (x, y) = (at % w, at / w);
            if m[at] == 1 { o.ink += 1; o.x0 = o.x0.min(x); o.x1 = o.x1.max(x); o.y0 = o.y0.min(y); o.y1 = o.y1.max(y); }
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let q = ny * w + nx;
                    if j[q] == 1 { j[q] = 2; todo.push(q); }
                }
            }
        }
        out.push(o);
    }
    out
}

/// The colour there is most of, and the one that stands out from it most, or -1. Of two with as many, the one met first.
fn paint(p: &[u32], w: usize, [x0, y0, x1, y1]: [usize; 4]) -> [f64; 2] {
    let mut count: std::collections::HashMap<u32, (usize, usize)> = Default::default();
    let mut last: (u32, usize) = (u32::MAX, 0);
    let mut add = |(v, n): (u32, usize)| if n > 0 { let next = count.len(); count.entry(v).or_insert((next, 0)).1 += n; };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let v = p[y * w + x] & 0xffffff;
            if v == last.0 { last.1 += 1; } else { add(last); last = (v, 1); }
        }
    }
    add(last);
    let mut all: Vec<(u32, usize, usize)> = count.into_iter().map(|(v, (order, n))| (v, n, order)).collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let bg = all[0].0;
    let far = |v: u32| [0, 8, 16].map(|by| ((v >> by & 255) as i32 - (bg >> by & 255) as i32).abs()).iter().sum::<i32>() as f64;
    let (mut ink, mut best) = (-1.0, 0.0);
    for (v, n, _) in all.iter().take(40) {
        let q = far(*v) * (*n as f64).sqrt();
        if q > best { best = q; ink = *v as f64; }
    }
    [bg as f64, ink]
}

fn table<'js>(c: Ctx<'js>, a: Dots<'js>, b: Dots<'js>, worth: TypedArray<'js, u8>, da: TypedArray<'js, f32>, db: TypedArray<'js, f32>, by: Vec<f64>) -> Result<rquickjs::Array<'js>> {
    let (top, n, m, wide, row) = (by[0] as usize, by[1] as usize, by[2] as usize, by[3] as usize, by[4]);
    let (a, b, worth, da, db): (&[u32], &[u32], &[u8], &[f32], &[f32]) = (seen(&a), seen(&b), seen(&worth), seen(&da), seen(&db));
    let (mut e, mut l) = (vec![0u8; n * m], vec![0u16; (n + 1) * (m + 1)]);
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let (u, v) = (top + i, top + j);
            let same = a[u] == b[v] || (wide > 0 && da[u * wide..(u + 1) * wide].iter().zip(&db[v * wide..(v + 1) * wide]).all(|(p, q)| !((*p as f64 - *q as f64).abs() > row)));
            let at = i * (m + 1) + j;
            e[i * m + j] = same as u8;
            l[at] = if same { l[at + m + 2].wrapping_add(worth[u] as u16) } else { l[at + m + 1].max(l[at + 1]) };
        }
    }
    let out = rquickjs::Array::new(c.clone())?;
    out.set(0, TypedArray::new(c.clone(), e)?)?;
    out.set(1, TypedArray::new(c, l)?)?;
    Ok(out)
}

/// The radius that fits the corners of a shape best, and how many dots it is off by. `on` says how many of the four
/// corners are filled at each dot from the edge. A round corner leaves out the start of each row, so what a radius is off
/// by is what none would be, put right by those starts: their sums are kept, and nothing is counted twice.
fn corners(on: impl Fn(usize, usize) -> bool, w: usize, h: usize) -> [f64; 2] {
    let m = w.min(h) / 2;
    let (mut all, mut sums) = (0i64, vec![0i64; m * (m + 1)]);
    for y in 0..m {
        for x in 0..m {
            let filled = [on(x, y), on(w - 1 - x, y), on(x, h - 1 - y), on(w - 1 - x, h - 1 - y)].into_iter().filter(|f| *f).count() as i64;
            all += 4 - filled;
            sums[y * (m + 1) + x + 1] = sums[y * (m + 1) + x] + 2 * filled - 4;
        }
    }
    let mut best = (i64::MAX, 0);
    for r in 0..=m {
        let mut miss = all;
        for y in 0..r {
            let (r, dy) = (r as i64, 2 * (r as i64 - y as i64) - 1);
            // How far in from the edge the dots of this row are outside the circle.
            let half = (((4 * r * r - dy * dy) as f64).sqrt() as i64 - 2 * r + 1) / -2;
            let mut out = (half - 2).max(0);
            while out < r && (2 * (r - out) - 1).pow(2) + dy * dy > 4 * r * r { out += 1; }
            miss += sums[y * (m + 1) + out as usize];
        }
        if miss < best.0 { best = (miss, r); }
    }
    [best.1 as f64, best.0 as f64]
}

/// The dots of two patches that are not the same, in groups: left, top, right, bottom and how many of each.
fn bits(p: &[u32], q: &[u32], [w, from, v, to, wide, tall]: [usize; 6], t: i32) -> Vec<f64> {
    let mut groups: Vec<[usize; 5]> = vec![];
    for y in 0..tall {
        for x in 0..wide {
            if near(p[from + y * w + x], q[to + y * v + x], t) { continue; }
            match groups.iter_mut().find(|c| x + 10 >= c[0] && x <= c[2] + 10 && y + 4 >= c[1] && y <= c[3] + 4) {
                Some(c) => *c = [c[0].min(x), c[1].min(y), c[2].max(x), c[3].max(y), c[4] + 1],
                None => groups.push([x, y, x, y, 1]),
            }
        }
    }
    groups.into_iter().flatten().map(|n| n as f64).collect()
}

/// Whether two patches are the same but for noise, a stretch at a time.
fn still(p: &[u32], q: &[u32], by: [i64; 9]) -> bool {
    let [wa, wb, dx, x0, x1, ya, yb, n, wide] = by;
    let light = |p: &[u32], w: i64, x: i64, y: i64| {
        let mut sum = 0i64;
        for j in -1..2 { for i in -1..2 {
            let d = p[((y + j) * w + x + i).clamp(0, p.len() as i64 - 1) as usize];
            sum += ((d & 255) + 2 * (d >> 8 & 255) + (d >> 16 & 255)) as i64;
        } }
        sum as f64 / 4.0 / 9.0
    };
    let (mut worst, mut s) = (0f64, x0);
    while s <= x1 {
        let (mut bad, mut t) = (0, 0);
        for y in 0..n { for x in s..=x1.min(s + wide - 1) {
            if x < 1 || x + dx < 1 || x >= wa - 1 || x + dx >= wb - 1 { continue; }
            t += 1;
            if (light(p, wa, x, ya + y) - light(q, wb, x + dx, yb + y)).abs() > 22.0 { bad += 1; }
        } }
        if t > n * 12 { worst = worst.max(bad as f64 / t as f64); }
        s += wide;
    }
    worst < 0.02
}

/// Fills outwards from round a patch with the colour it is on. Nothing if that gets out, or else the dots it filled and
/// its left, top, right and bottom.
fn fill(p: &[u32], by: [usize; 10]) -> Option<(Vec<u8>, [usize; 4])> {
    let [w, l, r, t, b, x, y, wide, tall, c] = by;
    let (v, mut on, mut todo, mut box_) = (r - l, vec![0u8; (r - l) * (b - t)], vec![], [usize::MAX, usize::MAX, 0, 0]);
    let same = |at: usize| near(p[at], c as u32, 4);
    for u in x as i64 - 2..(x + wide) as i64 + 2 {
        for v in [y as i64 - 2, (y + tall) as i64 + 1] {
            if u >= l as i64 && u < r as i64 && v >= t as i64 && v < b as i64 && same(v as usize * w + u as usize) { todo.push(v as usize * w + u as usize); }
        }
    }
    while let Some(q) = todo.pop() {
        let (u, h) = (q % w, q / w);
        let at = (h - t) * v + u - l;
        if on[at] > 0 { continue; }
        on[at] = 1;
        if u <= l || u + 1 >= r || h <= t || h + 1 >= b { return None; }
        box_ = [box_[0].min(u), box_[1].min(h), box_[2].max(u), box_[3].max(h)];
        for n in [q - 1, q + 1, q - w, q + w] { if same(n) { todo.push(n); } }
    }
    Some((on, box_))
}

pub fn offer<'js>(c: &Ctx<'js>) -> Result<()> {
    let out = Object::new(c.clone())?;
    out.set("cols", Function::new(c.clone(), |c, p: Dots, w: usize, h: usize| {
        let (p, mut o) = (seen(&p), vec![0f32; w]);
        for y in (0..h).step_by(2) { for x in 1..w { if !near(p[y * w + x], p[y * w + x - 1], 30) { o[x] += 1.0; } } }
        TypedArray::new(c, o)
    })?)?;
    out.set("jumpy", Function::new(c.clone(), |p: Dots, w: usize, h: usize| {
        let (p, mut a, mut b) = (seen(&p), 0, 0);
        for y in (8..h).step_by(3) { for x in (8..w).step_by(3) {
            let d = ((p[y * w + x] >> 8 & 255) as i32 - (p[y * w + x - 1] >> 8 & 255) as i32).abs();
            if d > 0 { b += 1; if d < 7 { a += 1; } }
        } }
        if b > 0 { a as f64 / b as f64 } else { 0.0 }
    })?)?;
    out.set("hash", Function::new(c.clone(), |c, p: Dots, w: usize, h: usize, x: usize, l: usize, r: usize| {
        let p: &[u32] = seen(&p);
        TypedArray::new(c, (0..h).map(|y| p[y * w + x + l..y * w + x + r].iter().fold(2166136261u32, |v, d| (v ^ (d & 0xf8f8f8)).wrapping_mul(16777619))).collect::<Vec<u32>>())
    })?)?;
    // Whether a row of one is a row of the other, give or take a hair.
    out.set("row", Function::new(c.clone(), |p: Dots, from: usize, q: Dots, to: usize, n: usize, t: i32| {
        seen(&p)[from..from + n].iter().zip(&seen(&q)[to..to + n]).all(|(a, b)| near(*a, *b, t))
    })?)?;
    // Which rows are the same, and the longest run of them from each pair on.
    out.set("table", Function::new(c.clone(), table)?)?;
    // Left, top, right, bottom and ink of each.
    out.set("things", Function::new(c.clone(), |p: Dots, w: usize, h: usize, k: usize, t: i32| {
        things(seen(&p), w, h, k, t).into_iter().flat_map(|o| [o.x0, o.y0, o.x1, o.y1, o.ink]).map(|n| n as f64).collect::<Vec<f64>>()
    })?)?;
    // How many dots of a patch are the same in both.
    out.set("same", Function::new(c.clone(), |p: Dots, q: Dots, by: Vec<usize>, t: i32| {
        let [w, from, v, to, wide, tall] = by[..] else { return 0 };
        let (p, q): (&[u32], &[u32]) = (seen(&p), seen(&q));
        (0..tall).map(|y| p[from + y * w..][..wide].iter().zip(&q[to + y * v..][..wide]).filter(|(a, b)| near(**a, **b, t)).count()).sum::<usize>()
    })?)?;
    out.set("paint", Function::new(c.clone(), |p: Dots, w: usize, x0: usize, y0: usize, x1: usize, y1: usize| paint(seen(&p), w, [x0, y0, x1, y1]).to_vec())?)?;
    // How many dots of two patches are both ground, or both not.
    out.set("shape", Function::new(c.clone(), |p: Dots, q: Dots, by: Vec<usize>| {
        let [w, from, k, v, to, l, wide, tall] = by[..] else { return 0 };
        let (k, l) = (k as u32, l as u32);
        let (p, q): (&[u32], &[u32]) = (seen(&p), seen(&q));
        (0..tall).map(|y| (0..wide).filter(|x| near(p[from + y * w + x], k, 40) == near(q[to + y * v + x], l, 40)).count()).sum::<usize>()
    })?)?;
    out.set("bits", Function::new(c.clone(), |p: Dots, q: Dots, by: Vec<usize>, t: i32| match by.try_into() {
        Ok(by) => bits(seen(&p), seen(&q), by, t),
        Err(_) => vec![],
    })?)?;
    // The best radius, and how far off it is: for a filled patch, one apart from the colour round it, and for one marked dot by dot.
    out.set("cornersOf", Function::new(c.clone(), |p: Dots, by: Vec<usize>, t: i32| {
        let [w, from, wide, tall, c] = by[..] else { return vec![] };
        let p = seen(&p);
        corners(|x, y| !near(p[from + y * w + x], c as u32, t), wide, tall).to_vec()
    })?)?;
    out.set("cornersIn", Function::new(c.clone(), |on: TypedArray<u8>, by: Vec<usize>| {
        let [w, from, wide, tall] = by[..] else { return vec![] };
        let on = seen(&on);
        corners(|x, y| on[from + y * w + x] > 0, wide, tall).to_vec()
    })?)?;
    // How light each row is, and how busy, in as many stretches as `n`.
    out.set("rows", Function::new(c.clone(), |c, p: Dots, by: Vec<usize>| {
        let (p, mut o) = (seen(&p), vec![]);
        if let [w, h, x, l, r, n] = by[..] {
            let green = |at: usize| (p[at] >> 8 & 255) as i32;
            for y in 0..h { for b in 0..n {
                let u = l + (r - l) * b / n;
                let v = (u + 1).max(l + (r - l) * (b + 1) / n);
                let (mut m, mut g) = (0, 0);
                for i in u..v {
                    let at = y * w + x + i;
                    m += green(at);
                    if i > 0 { g += ((green(at) - green(at - 1)).abs() - 12).max(0); }
                }
                o.push((m as f64 / (v - u) as f64) as f32);
                o.push((g as f64 / (v - u) as f64) as f32);
            } }
        }
        TypedArray::new(c, o)
    })?)?;
    out.set("still", Function::new(c.clone(), |p: Dots, q: Dots, by: Vec<i64>| by.try_into().is_ok_and(|by| still(seen(&p), seen(&q), by)))?)?;
    out.set("fill", Function::new(c.clone(), |c: Ctx<'js>, p: Dots<'js>, by: Vec<usize>| -> Result<Option<rquickjs::Array<'js>>> {
        let Some((on, ends)) = by.try_into().ok().and_then(|by| fill(seen(&p), by)) else { return Ok(None) };
        let out = rquickjs::Array::new(c.clone())?;
        out.set(0, TypedArray::new(c, on)?)?;
        for (at, end) in ends.into_iter().enumerate() { out.set(at + 1, if end == usize::MAX { 1e9 } else { end as f64 })?; }
        Ok(Some(out))
    })?)?;
    c.globals().set("diffAnythingFast", out)
}
