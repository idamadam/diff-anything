//! The page's own way of scoring what may be the same thing on both sides (`scorePair` and `relocationScore` in its
//! script), number for number: see rank.js, which hands over every record as plain numbers. Equal values have equal
//! numbers, and one that JavaScript takes for false is below 0.

struct Record<'a> { one: &'a [f64], classes: &'a [f64], under: &'a [f64], own: &'a [f64] }

const TAG: usize = 0;
const PLAIN: usize = 1;
const TEST: usize = 2;
const NAME: usize = 3;
const ID: usize = 4;
const ROLE: usize = 5;
const TYPE: usize = 6;
const UNDER: usize = 7;
const TEXT: usize = 8;
const PRINT: usize = 9;
const PLACE: usize = 10;
const NEAR: usize = 11;
const SIZE: usize = 15;
const ALL: usize = 17;

fn read(mut from: &[f64]) -> Vec<Record<'_>> {
    fn list<'a>(from: &mut &'a [f64]) -> &'a [f64] {
        let (out, rest) = from[1..].split_at(from[0] as usize);
        *from = rest;
        out
    }
    let mut out = vec![];
    while !from.is_empty() {
        let (one, rest) = from.split_at(ALL);
        from = rest;
        out.push(Record { one, classes: list(&mut from), under: list(&mut from), own: list(&mut from) });
    }
    out
}

fn common(a: &[f64], b: &[f64]) -> usize {
    let (mut i, mut j, mut n) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] { n += 1; i += 1; j += 1 } else if a[i] < b[j] { i += 1 } else { j += 1 }
    }
    n
}

impl Record<'_> {
    fn same(&self, b: &Self, what: usize) -> bool { self.one[what] > 0.0 && self.one[what] == b.one[what] }
    fn both(&self, b: &Self, what: usize) -> bool { self.one[what] > 0.0 && b.one[what] > 0.0 }

    fn mismatch(&self, b: &Self) -> bool {
        self.one[PLAIN] == 1.0 && !(self.same(b, TEST) || self.same(b, NAME) || (self.same(b, ROLE) && self.one[NAME] == b.one[NAME]))
            && (self.one[UNDER] > 0.0) != (b.one[UNDER] > 0.0)
    }

    fn start(&self, b: &Self, from: f64) -> f64 {
        let mut score = from;
        if self.mismatch(b) { score -= 0.5 }
        for (what, worth) in [(ID, 2.0), (ROLE, 2.0), (NAME, 4.0), (TYPE, 2.0)] {
            if self.same(b, what) { score += worth }
        }
        let shared = common(self.classes, b.classes);
        score + if self.classes.is_empty() && b.classes.is_empty() { 1.0 } else { shared as f64 / (self.classes.len() + b.classes.len() - shared).max(1) as f64 } * 2.0
    }
}

fn alike(a: &[f64], b: &[f64]) -> f64 { common(a, b) as f64 / a.len().max(b.len()).max(1) as f64 }

fn shape(a: [f64; 4], b: [f64; 4]) -> f64 {
    let scale = a[2].max(a[3]).max(b[2]).max(b[3]).max(40.0);
    let delta = (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs() + (a[3] - b[3]).abs();
    (1.0 - delta / (scale * 2.0)).max(0.0)
}

fn pair(a: &Record, b: &Record, siblings: f64) -> f64 {
    if a.one[TAG] != b.one[TAG] { return f64::NEG_INFINITY }
    let mut score = a.start(b, 3.0);
    score += (1.0 - (a.one[PLACE] - b.one[PLACE]).abs() / siblings.max(1.0)).max(0.0) * 2.0;
    let near = |r: &Record| [r.one[NEAR], r.one[NEAR + 1], r.one[NEAR + 2], r.one[NEAR + 3]];
    score += shape(near(a), near(b)) * 2.0;
    if a.same(b, TEXT) { score += 8.0 } else if a.both(b, TEXT) { score += alike(a.own, b.own) * 3.0 }
    if a.same(b, UNDER) { score += 4.0 } else if a.both(b, UNDER) { score += alike(a.under, b.under) * 2.0 }
    score
}

fn moved(a: &Record, b: &Record) -> f64 {
    if a.one[TAG] != b.one[TAG] { return f64::NEG_INFINITY }
    let mut score = a.start(b, 0.0);
    let size = |r: &Record| [0.0, 0.0, r.one[SIZE], r.one[SIZE + 1]];
    score += shape(size(a), size(b)) * 2.0;
    if a.same(b, UNDER) { score += 7.0 } else if a.both(b, UNDER) { score += alike(a.under, b.under) * 4.0 }
    if a.same(b, PRINT) { score += 3.0 } else if a.both(b, TEXT) { score += if a.same(b, TEXT) { 1.0 } else { alike(a.own, b.own) } * 6.0 }
    score
}

/// For everything on the left, which two on the right score highest, and their scores. The first of equals comes first.
pub fn rank(how: u32, siblings: f64, left: Vec<f64>, right: Vec<f64>) -> Vec<f64> {
    let (left, right) = (read(&left), read(&right));
    let mut out = Vec::with_capacity(left.len() * 4);
    for a in &left {
        let mut best = [(-1.0, f64::NEG_INFINITY); 2];
        for (at, b) in right.iter().enumerate() {
            let new = (at as f64, if how == 0 { pair(a, b, siblings) } else { moved(a, b) });
            if best[0].0 < 0.0 || new.1 > best[0].1 { best = [new, best[0]] } else if best[1].0 < 0.0 || new.1 > best[1].1 { best[1] = new }
        }
        out.extend(best.iter().flat_map(|(at, score)| [*at, *score]));
    }
    out
}

/// Boxes that script asks about often: which of them a line runs through. `hold` gives a list of them (left, top, right,
/// bottom) a number, and `find` says which of that list are there, in their order.
pub fn near<'js>(c: &rquickjs::Ctx<'js>) -> rquickjs::Result<rquickjs::Object<'js>> {
    use std::{cell::RefCell, rc::Rc};
    let held: Rc<RefCell<Vec<Vec<f64>>>> = Rc::default();
    let (out, own) = (rquickjs::Object::new(c.clone())?, held.clone());
    out.set("hold", rquickjs::Function::new(c.clone(), move |all: Vec<f64>| { own.borrow_mut().push(all); own.borrow().len() - 1 })?)?;
    out.set("find", rquickjs::Function::new(c.clone(), move |list: usize, left: f64, top: f64, right: f64, bottom: f64| -> Vec<u32> {
        let held = held.borrow();
        let Some(all) = held.get(list) else { return vec![] };
        all.chunks_exact(4).enumerate().filter(|(_, own)| own[2] > left && own[0] < right && own[3] > top && own[1] < bottom).map(|(at, _)| at as u32).collect()
    })?)?;
    Ok(out)
}
