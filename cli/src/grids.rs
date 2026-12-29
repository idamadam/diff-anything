//! `subgrid`: a grid that takes its rows or its columns from the one it is in, as cards do whose parts line up. The engine
//! has none, but it can say how big the tracks would be. What is in each such grid is put straight into the outer one for
//! a moment, with the room at its edges as margins, and both are then given the sizes that come out.

use crate::fit::{Fix, Fits, elements};
use blitz_dom::{BaseDocument, NodeId};
use std::collections::HashMap;
use style::values::generics::grid::GridTemplateComponent;

/// A grid in another: which of them, how many of these are round it, and whether it takes the columns and the rows.
pub struct Sub { up: NodeId, id: NodeId, deep: usize, takes: [bool; 2] }

/// First the line it starts at and the one it ends at across, then down.
type Spot = [(u16, u16); 2];
const AXES: [(&str, [&str; 2]); 2] = [("column", ["left", "right"]), ("row", ["top", "bottom"])];

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { crate::dom::value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }

/// Every grid that takes something from the one it is in, the outer ones first.
pub fn subs(doc: &BaseDocument) -> Vec<Sub> {
    let mut out: Vec<Sub> = vec![];
    for id in elements(doc, &None) {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(style) = node.primary_styles() else { continue };
        let own = style.get_position();
        let takes = [&own.grid_template_columns, &own.grid_template_rows].map(|t| matches!(t, GridTemplateComponent::Subgrid(_)));
        let Some(up) = node.parent.filter(|up| takes != [false; 2] && look(doc, id, "display").ends_with("grid") && look(doc, *up, "display").ends_with("grid")) else { continue };
        let deep = out.iter().find(|s| s.id == up).map_or(0, |s| s.deep + 1);
        out.push(Sub { up, id, deep, takes });
    }
    out.sort_by_key(|s| s.deep);
    out
}

/// What stands in a grid and where, and the sizes of its columns and its rows.
fn grid(doc: &BaseDocument, id: NodeId) -> Option<(Vec<(NodeId, Spot)>, [Vec<f64>; 2])> {
    let node = doc.get_node(id)?;
    let taffy::DetailedLayoutInfo::Grid(info) = &node.element_data()?.detailed_layout_info else { return None };
    let all = node.layout_children.borrow();
    let inside = all.as_ref()?.iter().copied().filter(|c| look(doc, *c, "display") != "none" && !matches!(look(doc, *c, "position").as_str(), "absolute" | "fixed"));
    let spots = info.items.iter().map(|i| [(i.column_start, i.column_end), (i.row_start, i.row_end)]);
    let sizes = [&info.columns, &info.rows].map(|t| t.positions.iter().map(|p| (p.end - p.start) as f64).collect());
    Some((inside.zip(spots).collect(), sizes))
}

fn gap(doc: &BaseDocument, sub: &Sub, axis: usize) -> (f64, f64) {
    let of = |id: NodeId| look(doc, id, &format!("{}-gap", AXES[axis].0));
    let outer = of(sub.up).trim_end_matches("px").parse().unwrap_or(0.0);
    (outer, of(sub.id).trim_end_matches("px").parse().unwrap_or(outer))
}

/// The room between the edge of the tracks a grid takes and what is in it, on one side.
fn edge(doc: &BaseDocument, id: NodeId, side: &str) -> f64 {
    px(doc, id, &format!("margin-{side}")) + px(doc, id, &format!("border-{side}-width")) + px(doc, id, &format!("padding-{side}"))
}

fn pinned(at: Spot) -> String { format!("grid-column:{}/{};grid-row:{}/{};", at[0].0, at[0].1, at[1].0, at[1].1) }

/// Gives each grid as many tracks as it takes, so that what is in it finds its place.
fn count(doc: &BaseDocument, subs: &[Sub]) -> HashMap<NodeId, Fix> {
    let mut out: HashMap<NodeId, Fix> = HashMap::new();
    for sub in subs {
        let Some((all, _)) = grid(doc, sub.up) else { continue };
        let Some((_, at)) = all.into_iter().find(|(id, _)| *id == sub.id) else { continue };
        let fix = out.entry(sub.id).or_default();
        for axis in (0..2).filter(|a| sub.takes[*a]) {
            let name = AXES[axis].0;
            fix.own += &format!("grid-template-{name}s:repeat({},{});{name}-gap:{}px;", at[axis].1 - at[axis].0, if axis == 0 { "minmax(0px,1fr)" } else { "auto" }, gap(doc, sub, axis).1);
            for name in [format!("grid-template-{name}s"), format!("{name}-gap")] { fix.said.insert(name.clone(), look(doc, sub.id, &name)); }
        }
    }
    out
}

/// Puts what is in the inner grids into the outer ones.
fn loosen(doc: &BaseDocument, subs: &[&Sub], axis: usize) -> HashMap<NodeId, Fix> {
    let mut out: HashMap<NodeId, Fix> = HashMap::new();
    let mut set = |id: NodeId, css: String| out.entry(id).or_default().own += &css;
    for sub in subs {
        let (Some((outer, _)), Some((inner, _))) = (grid(doc, sub.up), grid(doc, sub.id)) else { continue };
        let Some(at) = outer.iter().find(|(id, _)| *id == sub.id).map(|(_, at)| *at) else { continue };
        for (id, at) in &outer { if !subs.iter().any(|s| s.id == *id) { set(*id, pinned(*at)); } }
        set(sub.id, "display:contents;".into());
        let (wide, own) = gap(doc, sub, axis);
        for (id, own_at) in inner {
            let mut to = at;
            for way in (0..2).filter(|w| sub.takes[*w]) { to[way] = (at[way].0 + own_at[way].0 - 1, (at[way].0 + own_at[way].1 - 1).min(at[way].1)); }
            let mut css = pinned(to);
            for (side, last) in AXES[axis].1.iter().zip([to[axis].0 == at[axis].0, to[axis].1 == at[axis].1]) {
                css += &format!("margin-{side}:{}px;", px(doc, id, &format!("margin-{side}")) + if last { edge(doc, sub.id, side) } else { (own - wide) / 2.0 });
            }
            // The columns are settled by the time the rows are looked at.
            if axis == 1 && let Some(node) = doc.get_node(id) { css += &format!("box-sizing:border-box;width:{}px;min-width:0px;max-width:none;justify-self:start;", node.unrounded_layout().size.width); }
            set(id, css);
        }
    }
    out
}

/// Gives the outer grid the sizes that came out, and each inner one its share.
fn fasten(doc: &BaseDocument, subs: &[&Sub], axis: usize, sizes: &HashMap<NodeId, Vec<f64>>) -> HashMap<NodeId, Fix> {
    let mut out: HashMap<NodeId, Fix> = HashMap::new();
    let name = format!("grid-template-{}s", AXES[axis].0);
    let list = |all: &[f64]| all.iter().map(|v| format!("{}px", (v * 10000.0).round() / 10000.0)).collect::<Vec<_>>().join(" ");
    for sub in subs {
        let (Some((outer, _)), Some(sizes)) = (grid(doc, sub.up), sizes.get(&sub.up)) else { continue };
        let Some(at) = outer.iter().find(|(id, _)| *id == sub.id).map(|(_, at)| at[axis]) else { continue };
        if !out.contains_key(&sub.up) {
            for (id, at) in &outer {
                let fix = out.entry(*id).or_default();
                fix.own += &pinned(*at);
                for name in ["grid-column", "grid-column-start", "grid-column-end", "grid-row", "grid-row-start", "grid-row-end"] { fix.said.insert(name.into(), look(doc, *id, name)); }
            }
            let fix = out.entry(sub.up).or_default();
            fix.own += &format!("{name}:{};", list(sizes));
            fix.said.insert(name.clone(), list(sizes));
        }
        let (wide, own) = gap(doc, sub, axis);
        let mut mine: Vec<f64> = sizes.get(at.0 as usize - 1..(at.1 as usize - 1).min(sizes.len())).unwrap_or_default().to_vec();
        let last = mine.len().saturating_sub(1);
        for (n, size) in mine.iter_mut().enumerate() {
            let [low, high] = AXES[axis].1;
            *size -= if n == 0 { edge(doc, sub.id, low) } else { (own - wide) / 2.0 } + if n == last { edge(doc, sub.id, high) } else { (own - wide) / 2.0 };
            *size = size.max(0.0);
        }
        out.entry(sub.id).or_default().own += &format!("{name}:{};", list(&mine));
    }
    out
}

/// Lines up what is in every such grid. `act` does something to the page and lays it out again.
pub fn line_up(subs: Vec<Sub>, fits: &mut Fits, act: &mut dyn FnMut(&mut dyn FnMut(&mut BaseDocument))) {
    act(&mut |doc| { let all = count(doc, &subs); fits.put(doc, all); });
    for deep in 0..=subs.last().map_or(0, |s| s.deep) {
        for axis in 0..2 {
            let these: Vec<&Sub> = subs.iter().filter(|s| s.deep == deep && s.takes[axis]).collect();
            if these.is_empty() { continue }
            let held = fits.fixes.clone();
            let mut loose = vec![];
            act(&mut |doc| { let all = loosen(doc, &these, axis); loose = all.keys().copied().collect(); fits.put(doc, all); });
            let mut sizes = HashMap::new();
            act(&mut |doc| {
                for sub in &these { if let Some((_, own)) = grid(doc, sub.up) { sizes.insert(sub.up, own[axis].clone()); } }
                fits.back(doc, held.clone(), &loose);
            });
            act(&mut |doc| { let all = fasten(doc, &these, axis, &sizes); fits.put(doc, all); });
        }
    }
}
