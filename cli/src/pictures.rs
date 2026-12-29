//! Two pictures instead of two pages: what read-pictures.sh finds, listed by where it is, and drawn with the names the
//! agent gives it.
use std::path::Path;

use serde_json::{Value, json};

use crate::{Failure, Pair, cli, inline, options, pages, shot, words, write, wrong};

/// The callouts of a page of parts have the same line that a compare page has. Checks are told by their names.
pub const MARKED: (&str, &str) = ("if (note.written) node.dataset.written = \"true\";", "if (note.written) node.dataset.written = \"true\"; if (window.diffAnythingChecks.includes((note.calm && note.calm.where) || note.title)) node.dataset.check = \"true\";");

/// Its lines, and the same with what is needed to take those that stop at the edge to where they point.
pub const LINES: &[(&str, &str)] = &[
    ("const put = (cx, cy, d) => svg.append(make(\"path\", { d }), make(\"circle\", { cx, cy, r: 2.5 }));", "const put = (cx, cy, d) => { const path = make(\"path\", item.node.querySelector(\"[data-check]\") ? { d, \"data-check\": \"true\" } : { d }), dot = make(\"circle\", { cx, cy, r: 2.5 }); svg.append(path, dot); if (!start.open) (window.diffAnythingShort ||= []).push({ dot, paths: [path], box: start.at, shown: shell, view: item.view, lanes: [-36, -27, -18, -9, 9, 18, 27, 36] }); };"),
    ("const notShown = [], plainValue =", "for (const view of views) {
    const short = (window.diffAnythingShort || []).filter((one) => one.view === view), dots = short.length && dotsOf(view.of); if (!short.length) continue;
    const shell = view.shell.getBoundingClientRect(), left = shell.left + view.shell.clientLeft - view.box.x * view.scale, top = shell.top + view.shell.clientTop - view.box.y * view.scale;
    // How often the picture changes along a row or a column of its dots, up to each one: read once, and asked thousands of times.
    const kept = new Map(), step = dots ? dots.step : 1, along = (flat, at) => {
      const key = (flat ? 'r' : 'c') + at; let own = kept.get(key); if (own) return own;
      const long = Math.max(2, Math.ceil((flat ? view.box.x + view.box.width : view.box.y + view.box.height) / step) + 2); own = new Int32Array(long); let last = null;
      for (let n = 0; n < long; n += 1) { const dot = flat ? dots.at((n + 0.5) * step, (at + 0.5) * step) : dots.at((at + 0.5) * step, (n + 0.5) * step); own[n] = (n ? own[n - 1] : 0) + (last && Math.max(Math.abs(dot[0] - last[0]), Math.abs(dot[1] - last[1]), Math.abs(dot[2] - last[2])) > 26 ? 1 : 0); last = dot; }
      kept.set(key, own); return own;
    };
    diffAnythingReach.draw(svg, short, callouts.map((item) => item.node.getBoundingClientRect()), [], dots ? dots.at(2, 2) : null, (a, b) => {
      if (!dots) return 0;
      const flat = Math.abs(b[1] - a[1]) <= Math.abs(b[0] - a[0]), [x, y] = flat ? [0, 1] : [1, 0]; if (Math.abs(b[y] - a[y]) > 4) return 1000;
      const [far, near] = [[left, top][x], [left, top][y]], cell = (value) => Math.max(0, Math.floor(value / view.scale / step)), [from, to] = [cell(Math.min(a[x], b[x]) - far), cell(Math.max(a[x], b[x]) - far)];
      const count = (by) => { const own = along(flat, cell((a[y] + b[y]) / 2 - near + by * view.scale)); return own[Math.min(to, own.length - 1)] - own[Math.min(from, own.length - 1)]; };
      // A little to either side of it too: a line between two lines of words touches neither, and still runs through them.
      return Math.max(count(0), count(-4) - 1, count(4) - 1) * 9;
    });
  }
  const notShown = [], plainValue ="),
];

pub fn pair(before: &Path, after: &Path, look: &cli::Look) -> Result<Pair, Failure> {
    let read = |file: &Path| std::fs::read(file).map(|b| inline::base64(&b)).map_err(|e| wrong(format!("{} could not be read: {e}", file.display())));
    Ok(Pair { before: read(before)?, after: read(after)?, look: look.clone(), theme: Value::Null })
}

/// Where a box is, as somebody would say it.
fn place(at: &Value, size: (u32, u32)) -> String {
    let n = |key: &str| at[key].as_f64().unwrap_or(0.0);
    let third = |middle: f64, whole: u32, names: [&'static str; 3]| names[((middle / whole.max(1) as f64 * 3.0) as usize).min(2)];
    let (down, across) = (third(n("top") + n("height") / 2.0, size.1, ["top", "middle", "bottom"]), third(n("left") + n("width") / 2.0, size.0, ["left", "", "right"]));
    let named = if n("width") > size.0 as f64 * 0.6 { down.into() } else { format!("{down} {across}").trim().to_string() };
    format!("{named}, {} px from the left and {} px down, {} x {}", n("left").round(), n("top").round(), n("width").round(), n("height").round())
}

/// Reads the two, and puts in the state what the rest needs: one group for each change, named by its hint.
pub fn open(before: &Path, after: &Path, look: &cli::Look, state: &mut Value) -> Result<(Pair, Value), Failure> {
    let list = pages::read_pictures(&before.to_string_lossy(), &after.to_string_lossy(), look.scale.as_deref()).map_err(wrong)?;
    let list: Value = serde_json::from_str(&list).map_err(|e| format!("What changed on the pictures could not be read: {e}"))?;
    let shrunk = look.scale.as_deref().and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
    let size = image::image_dimensions(after).map(|(w, h)| (w / shrunk, h / shrunk)).unwrap_or((400, 400));
    let changes = list["changes"].as_array().cloned().unwrap_or_default();
    let (mut groups, mut lines) = (vec![], vec![]);
    for (at, change) in changes.iter().enumerate() {
        let id = words::call("letter", &[&json!(at)])?;
        let hint = change["hint"].as_str().unwrap_or("changed");
        // Nothing here can read, and a number that changed is easy to miss.
        let read = if ["looks different", "new colour", "new background", "another size"].iter().any(|look| hint.contains(look)) { " (compare every word and number in it, one by one: one can have changed along with the look)" } else if hint.contains("other words") { " (read every word and number there, in both)" } else if hint.contains("new, ") { " (read what it says)" } else { "" };
        let measured: Vec<String> = change["measurements"].as_object().into_iter().flatten().filter(|(_, v)| v.is_object()).map(|(name, v)| format!("{} {} -> {}", name.to_lowercase(), v["from"].as_str().unwrap_or("none"), v["to"].as_str().unwrap_or("none"))).collect();
        let spot = place(if change["whereAfter"].is_object() { &change["whereAfter"] } else { &change["whereBefore"] }, size);
        lines.push(format!("{}  {spot}: {}", id.as_str().unwrap_or(""), [vec![format!("{hint}{read}")], measured].concat().join("; ")));
        groups.push(json!({ "id": id, "title": hint, "rows": [], "n": [at + 1], "pairs": {}, "warn": [], "hint": [] }));
    }
    let pair = pair(before, after, look)?;
    let numbers: Vec<Value> = (1..=changes.len()).map(|n| json!({ "n": n })).collect();
    let seen = json!({ "pictures": true, "lines": lines, "loose": list["warnings"].as_array().cloned().unwrap_or_default(), "page": "", "top": "", "parts": [], "groups": groups });
    for (key, value) in [("pictures", json!(true)), ("size", json!([size.0, size.1])), ("inputs", json!(pair.print())), ("options", options(look)), ("data", json!({ "changes": numbers })), ("look", seen.clone()), ("list", list)] { state[key] = value; }
    Ok((pair, seen))
}

/// One box round all of these.
fn around<'a>(all: impl Iterator<Item = &'a Value>) -> Value {
    let sides: Vec<[f64; 4]> = all.filter(|b| b.is_object()).map(|b| { let n = |k: &str| b[k].as_f64().unwrap_or(0.0); [n("left"), n("top"), n("left") + n("width"), n("top") + n("height")] }).collect();
    if sides.is_empty() { return Value::Null; }
    let [left, top, right, bottom] = [0, 1, 2, 3].map(|i| sides.iter().map(|s| s[i]).fold(if i < 2 { f64::MAX } else { f64::MIN }, if i < 2 { f64::min } else { f64::max }));
    json!({ "left": left, "top": top, "width": right - left, "height": bottom - top })
}

/// Where to point for several changes: at all of them where they lie together. Apart, the box round them has other things in
/// it, and a line to its edge would end at one of those: it goes to the one it can get to most easily, the furthest right.
fn spot(all: Vec<&Value>) -> Value {
    let area = |b: &Value| b["width"].as_f64().unwrap_or(0.0) * b["height"].as_f64().unwrap_or(0.0);
    let far = |b: &Value| b["left"].as_f64().unwrap_or(0.0) + b["width"].as_f64().unwrap_or(0.0);
    let (whole, own) = (around(all.iter().copied()), all.iter().filter(|b| b.is_object()).map(|b| area(b)).sum::<f64>());
    if whole.is_null() || area(&whole) <= own * 1.6 { return whole; }
    all.into_iter().filter(|b| b.is_object()).max_by(|a, b| far(a).total_cmp(&far(b)).then(b["top"].as_f64().unwrap_or(0.0).total_cmp(&a["top"].as_f64().unwrap_or(0.0)))).cloned().unwrap_or(whole)
}

/// What the agent said about these, put on the list: joined into one change, named and explained.
fn told(state: &Value, said: &Value) -> (Value, Vec<String>) {
    let all = state["list"]["changes"].as_array().cloned().unwrap_or_default();
    let (mut out, mut taken, mut checks) = (vec![], vec![], vec![]);
    let name = |wanted: &str, out: &[Value]| (1..).map(|n| if n == 1 { wanted.to_string() } else { format!("{wanted} ({n})") }).find(|name| !out.iter().any(|c: &Value| c["name"] == **name)).unwrap_or_default();
    for note in said["notes"]["notes"].as_array().into_iter().flatten() {
        let members: Vec<usize> = note["changes"].as_array().into_iter().flatten().filter_map(|n| Some(n.as_u64()? as usize - 1)).filter(|n| !taken.contains(n)).collect();
        if note["title"].is_null() && note["hide"] != true { continue; }
        taken.extend(&members);
        if note["hide"] == true || members.is_empty() { continue; }
        let mut one = all[members[0]].clone();
        if members.len() > 1 {
            for side in ["whereBefore", "whereAfter"] { one[side] = spot(members.iter().map(|m| &all[*m][side]).collect()); if one[side].is_null() { one.as_object_mut().unwrap().remove(side); } }
            for side in ["before", "after"] { one["marks"][side] = members.iter().flat_map(|m| all[*m]["marks"][side].as_array().cloned().unwrap_or_default()).collect(); }
            for m in &members[1..] { for (key, value) in all[*m]["measurements"].as_object().into_iter().flatten() { if one["measurements"][key].is_null() { one["measurements"][key] = value.clone(); } } }
            if members.iter().any(|m| all[*m]["kind"] != one["kind"]) { one["kind"] = "changed".into(); }
        }
        one["name"] = name(note["title"].as_str().unwrap_or(""), &out).into();
        if let Some(say) = note["say"].as_str() { one["comment"] = say.into(); }
        if note["check"] == true { checks.push(one["name"].as_str().unwrap_or("").to_string()); }
        out.push(one);
    }
    for (_, change) in all.iter().enumerate().filter(|(at, _)| !taken.contains(at)) {
        let hint = change["hint"].as_str().unwrap_or("changed");
        let mut one = change.clone();
        one["name"] = name(&(hint[..1].to_uppercase() + &hint[1..]), &out).into();
        out.push(one);
    }
    let mut list = state["list"].clone();
    list["changes"] = out.into();
    (list, checks)
}

/// Draws the two with what changed beside them, and what the page says of its callouts.
pub fn draw(pair: &Pair, state: &Value, said: &Value, picture: &Path, page: Option<&Path>) -> Result<Value, Failure> {
    let look = &pair.look;
    let (list, checks) = told(state, said);
    let files = ["before", "after"].map(|side| Path::new(state[side].as_str().unwrap_or("")));
    let wide = state["size"][0].as_u64().unwrap_or(400) as u32;
    let stack = look.layout == "stack" || (look.layout != "side" && wide > 640);
    let text = |key: &str| said["notes"][key].as_str().unwrap_or("");
    let around = pages::Words { headline: text("headline"), summary: text("summary"), labels: [&look.labels.0, &look.labels.1], width: wide.min(if stack { 760 } else { 360 }), stack };
    let mut html = pages::board(files, &list, &around, look.theme.as_deref())?;
    if !checks.is_empty() {
        let names = json!(checks).to_string().replace("</", "<\\/");
        html = html.replace(MARKED.0, MARKED.1).replacen("</head>", &format!("{}<script>window.diffAnythingChecks = {names};</script>\n</head>", crate::CHECKS), 1);
    }
    let reach = crate::reach(!said.is_null());
    if !reach.is_empty() { html = LINES.iter().fold(html, |html, (own, ours)| html.replace(own, ours)).replacen("</head>", &(reach + "</head>"), 1); }
    write(page, &html)?;
    let (_, seen) = shot::look(&html, 700, Some(&picture.to_string_lossy()), Some(&words::asking("Words.laid([])")), |_, _| true)?;
    serde_json::from_str(&seen).map_err(|e| format!("The page could not be read: {e}").into())
}
