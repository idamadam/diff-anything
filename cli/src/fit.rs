//! What a browser lays out and the engine does not, said in CSS that it does know. The room round words that flow
//! (the padding of a <code> or a chip), a button that is only as wide as its label, borders that cells share, the
//! line a text field sits on, and headings whose lines are balanced. Each is worked out from the page as it was
//! written, put on it through a style sheet of our own, and never shown to anyone who asks about the page.

use blitz_dom::{BaseDocument, Node, NodeId, UserAgentStylesheet};
use std::collections::{HashMap, HashSet};

/// The attribute our own style sheet goes by.
pub const FIT: &str = "da-fit";

const SCALE: f64 = crate::dom::DENSITY as f64;

/// What a browser's own style sheet says and the engine's does not.
const DEFAULTS: &str = "li{text-align:inherit}input,select,textarea{color:#000}\
input,select,button{font-family:Arial;font-size:13.3333px}textarea{font-size:13.3333px;box-sizing:content-box}\
button,select,input[type=button],input[type=submit],input[type=reset]{box-sizing:border-box;border-width:2px}\
input{border-width:2px;padding:1px 2px}input[type=button],input[type=submit],input[type=reset],input[type=image]{width:auto;padding:1px 6px}\
input[type=checkbox],input[type=radio]{box-sizing:border-box;width:13px;height:13px;margin:3px 3px 3px 4px;padding:0}input[type=radio]{margin:3px 3px 0 5px}\
input[type=range]{width:129px;margin:2px}input[type=file],input[type=color]{width:auto;padding:0}";

/// How the room round words that flow starts.
const ROOM: &str = "content:\"\\a0\";";

/// The font of a page that names none.
const PLAIN: &str = if cfg!(target_os = "macos") { "html{font-family:Times}" } else { "html{font-family:\"Times New Roman\"}" };

/// Turns on what the engine reads only when asked.
pub fn allow() {
    stylo_static_prefs::set_pref!("layout.css.text-wrap-style.balance.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.text-wrap-style.pretty.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.appearance.enabled", true);
}

/// What one search leaves for the next: how wide each table is whose columns are being measured, and where to look.
#[derive(Default)]
pub struct Work {
    tables: HashMap<NodeId, f64>,
    /// Where to look, when it isn't the whole page.
    pub within: Option<Vec<NodeId>>,
    /// The properties of our own that the page's style sheets came to. See `controls::read`.
    pub names: Vec<String>,
}

#[derive(Default, Clone)]
pub struct Fix {
    pub own: String,
    pub before: String,
    pub after: String,
    /// What the page itself says for what was changed.
    pub said: HashMap<String, String>,
    /// How far each side of the box is from where a browser has it: left, top, right, bottom.
    pub nudge: [f64; 4],
}

impl Fix {
    /// Whether there is room put round words that flow.
    pub fn spaced(&self) -> bool {
        self.before.starts_with(ROOM) || self.after.starts_with(ROOM)
    }
}

#[derive(Default)]
pub struct Fits {
    pub fixes: HashMap<NodeId, Fix>,
    pub work: Work,
    keys: HashMap<String, usize>,
    document: usize,
    size: (f32, f32),
    pub stale: bool,
    /// The page's own rules that the engine doesn't read, said in a way that it does.
    echo: (String, Option<UserAgentStylesheet>),
    /// What script put on the page itself, and which of it has changed since last time.
    pub made: HashSet<NodeId>,
    pub touched: Vec<NodeId>,
}

impl Fits {
    /// Whether anything has changed since last time, and whether this is another document altogether.
    pub fn moved(&mut self, doc: &mut BaseDocument) -> (bool, bool) {
        let size = doc.viewport().logical_size();
        let fresh = self.document != doc.id();
        if fresh {
            *self = Fits { document: doc.id(), stale: true, ..Default::default() };
            doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(&format!("{DEFAULTS}{}{PLAIN}", crate::controls::DEFAULTS)));
        }
        let mut again = fresh;
        let mut moved = self.stale || (size != self.size && !self.fixes.is_empty());
        self.work.within = None;
        if !moved && !self.touched.is_empty() {
            // What script laid over the page changes nothing under it, so only that is looked at again.
            self.work.within = self.touched.iter().filter(|id| doc.get_node(**id).is_some_and(|n| n.flags.is_in_document())).map(|id| self.over(doc, *id)).collect();
            moved = self.work.within.as_ref().is_none_or(|all| !all.is_empty());
            if let Some(all) = &mut self.work.within {
                all.sort_by_key(|id| id.as_u64());
                all.dedup();
            }
        }
        if moved {
            let (sheet, names) = crate::controls::read(doc);
            if sheet != self.echo.0 {
                if let Some(old) = &self.echo.1 { doc.remove_user_agent_stylesheet(old); }
                let own = UserAgentStylesheet::parse(&sheet);
                doc.add_user_agent_stylesheet(own.clone());
                (self.echo, self.work.names, self.work.within) = ((sheet, Some(own)), names, None);
                again = true;
            }
        }
        self.touched.clear();
        self.size = size;
        self.stale = false;
        (moved, again)
    }

    /// The part of the page that script laid over it and that this is in, if it is in one.
    pub fn over(&self, doc: &BaseDocument, id: NodeId) -> Option<NodeId> {
        let mut at = Some(id);
        while let Some(id) = at {
            if self.made.contains(&id) && matches!(look(doc, id, "position").as_str(), "absolute" | "fixed") {
                return Some(id);
            }
            at = doc.get_node(id)?.parent;
        }
        None
    }

    /// Takes everything off again. Says whether there was anything.
    pub fn clear(&mut self, doc: &mut BaseDocument) -> bool {
        self.work.tables.clear();
        let mut old = std::mem::take(&mut self.fixes);
        if self.work.within.is_some() {
            let inside: HashSet<_> = elements(doc, &self.work.within).into_iter().collect();
            self.fixes = old.extract_if(|id, _| !inside.contains(id)).collect();
        }
        let mut change = doc.mutate();
        for id in old.keys() {
            if change.doc.get_node(*id).is_some() {
                change.clear_attribute(*id, crate::dom::html_name(FIT));
            }
        }
        !old.is_empty()
    }

    pub fn put(&mut self, doc: &mut BaseDocument, all: HashMap<NodeId, Fix>) {
        let mut sheet = String::new();
        for (id, fix) in all {
            let mut names = vec![];
            let held = self.fixes.entry(id).or_default();
            held.own.push_str(&fix.own);
            held.before.push_str(&fix.before);
            held.after.push_str(&fix.after);
            for (name, value) in fix.said {
                held.said.entry(name).or_insert(value);
            }
            if fix.nudge != [0.0; 4] {
                held.nudge = fix.nudge;
            }
            for (part, css) in [("", &held.own), ("::before", &held.before), ("::after", &held.after)] {
                if css.is_empty() {
                    continue;
                }
                let next = self.keys.len();
                let key = *self.keys.entry(format!("{part}{css}")).or_insert_with(|| {
                    let css: String = css.split_terminator(';').map(|one| format!("{one}!important;")).collect();
                    sheet.push_str(&format!("[{FIT}~=\"k{next}\"]{part}{{{css}}}"));
                    next
                });
                names.push(format!("k{key}"));
            }
            doc.mutate().set_attribute(id, crate::dom::html_name(FIT), &names.join(" "));
        }
        if !sheet.is_empty() {
            doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(&sheet));
        }
    }
}

/// How tall a line of a field with many is.
pub fn line(doc: &BaseDocument, id: NodeId) -> Option<f64> {
    let own = doc.get_node(id)?.element_data()?.text_input_data()?.editor.try_layout()?;
    own.lines().next().map(|l| l.metrics().line_height as f64 / SCALE)
}

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String {
    crate::dom::value_of(doc, id, name)
}

fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 {
    look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0)
}

fn tag(node: &Node) -> &str {
    node.element_data().map_or("", |e| &e.name.local)
}

/// The `type` of an input.
fn kind(node: &Node) -> String {
    node.attrs().and_then(|all| all.iter().find(|a| &*a.name.local == "type")).map(|a| a.value.to_string().to_lowercase()).unwrap_or_default()
}

fn plain(css: f64) -> f64 {
    (css * 10000.0).round() / 10000.0
}

/// Every element that takes part in the page, but for what is in a drawing.
pub fn elements(doc: &BaseDocument, within: &Option<Vec<NodeId>>) -> Vec<NodeId> {
    let mut out = vec![];
    let mut stack: Vec<NodeId> = within.clone().unwrap_or_else(|| doc.find_body_node().map(|n| n.id).into_iter().collect());
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else { continue };
        if node.is_element() && tag(node) == "svg" {
            out.push(id);
            continue;
        }
        if !node.is_element() || crate::dom::is_svg(node) || matches!(tag(node), "script" | "style" | "template" | "iframe") {
            continue;
        }
        out.push(id);
        stack.extend(node.children.iter().rev().copied());
    }
    out
}

fn add(out: &mut HashMap<NodeId, Fix>, id: NodeId, fix: Fix) {
    let held = out.entry(id).or_default();
    held.own.push_str(&fix.own);
    held.before.push_str(&fix.before);
    held.after.push_str(&fix.after);
    for (name, value) in fix.said {
        held.said.entry(name).or_insert(value);
    }
    held.nudge = fix.nudge;
}

/// The fixes that follow from what the style sheets say.
pub fn from_style(doc: &BaseDocument, work: &mut Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    #[cfg(target_os = "linux")]
    let faces = faces(doc);
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id) else { continue };
        let name = tag(node);
        #[cfg(target_os = "linux")]
        weigh(doc, id, &faces, &mut out);
        // A length here is taken for so many dots.
        if let Some(up) = look(doc, id, "vertical-align").strip_suffix("px").and_then(|v| v.parse::<f64>().ok()).filter(|v| *v != 0.0) {
            let fix = out.entry(id).or_default();
            keep(doc, id, fix, &["vertical-align", "contain"]);
            // Without the first, the engine doesn't see that there is anything to lay out again.
            fix.own.push_str(&format!("contain:layout;vertical-align:{}px;", plain(up * SCALE)));
        }
        #[cfg(target_os = "linux")]
        if matches!(name, "svg" | "img" | "canvas" | "video") {
            raise(doc, node, &mut out);
        }
        if name == "button" || (name == "input" && matches!(kind(node).as_str(), "button" | "submit" | "reset")) {
            hug(doc, node, &mut out);
            sit(doc, node, &mut out);
        } else if matches!(name, "progress" | "meter") {
            // Stands where its style says, by its own edge.
        } else if name == "input" || look(doc, id, "display").starts_with("inline-") {
            sit(doc, node, &mut out);
        } else if !matches!(name, "br" | "img" | "textarea" | "select" | "canvas" | "video" | "audio" | "object" | "embed" | "table" | "svg") && look(doc, id, "display") == "inline" {
            pad(doc, node, &mut out);
        } else if name == "table" && look(doc, id, "border-collapse") == "collapse" {
            share(doc, node, &mut out);
        }
    }
    out
}

/// The names of the fonts that a page brings along.
#[cfg(target_os = "linux")]
fn faces(doc: &BaseDocument) -> Vec<String> {
    let sheets = doc.query_selector_all("style").map(|all| all.to_vec()).unwrap_or_default();
    let mut out = vec![];
    for sheet in sheets {
        let text = crate::dom::text_of(doc, sheet);
        for rule in text.split("@font-face").skip(1) {
            let rule = &rule[..rule.find('}').unwrap_or(rule.len())];
            if let Some(name) = rule.split("font-family").nth(1).and_then(|r| r.trim_start().strip_prefix(':')).and_then(|r| r.split(';').next()) {
                out.push(name.trim().trim_matches(['"', '\'']).to_lowercase());
            }
        }
    }
    out
}

/// A weight between two that a font comes in. For the fonts of a Linux machine the nearest is taken, on a scale of
/// its own, where a web font has the next one up.
#[cfg(target_os = "linux")]
fn weigh(doc: &BaseDocument, id: NodeId, faces: &[String], out: &mut HashMap<NodeId, Fix>) {
    let Ok(weight) = look(doc, id, "font-weight").parse::<f64>() else { return };
    if weight % 100.0 == 0.0 || look(doc, id, "font-family").split(',').any(|f| faces.contains(&f.trim().trim_matches(['"', '\'']).to_lowercase())) {
        return;
    }
    const SCALE: [(f64, f64); 9] = [(100.0, 0.0), (200.0, 40.0), (300.0, 50.0), (400.0, 80.0), (500.0, 100.0), (600.0, 180.0), (700.0, 200.0), (800.0, 205.0), (900.0, 210.0)];
    let Some(at) = SCALE.iter().rposition(|(css, _)| *css < weight).filter(|at| at + 1 < SCALE.len()) else { return };
    let ((low, a), (high, b)) = (SCALE[at], SCALE[at + 1]);
    let own = a + (b - a) * (weight - low) / (high - low);
    let near = if (own - a - (b - own)).abs() < 0.001 { if high == 700.0 { high } else { low } } else if own - a < b - own { low } else { high };
    let mut fix = Fix { own: format!("font-weight:{near};"), ..Default::default() };
    keep(doc, id, &mut fix, &["font-weight"]);
    add(out, id, fix);
}

/// On Linux, Chrome moves a dot of some typefaces from above the line to below it. That shows where a picture stands
/// on a line by itself: the line is that much taller.
#[cfg(target_os = "linux")]
fn raise(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    if look(doc, id, "display") != "inline" || look(doc, id, "vertical-align") != "baseline" {
        return;
    }
    let Some(up) = node.parent else { return };
    // Words on the same line have the last say.
    if doc.get_node(up).is_some_and(|n| n.children.iter().any(|c| doc.get_node(*c).is_some_and(|n| n.is_text_node() && !crate::dom::text_of(doc, n.id).trim().is_empty()))) {
        return;
    }
    let face = |id: NodeId| (look(doc, id, "font-family"), look(doc, id, "font-weight"));
    let wanted = face(up);
    let size = px(doc, up, "font-size") * SCALE;
    let found = elements(doc, &None).into_iter().filter(|e| doc.get_node(*e).is_some_and(|n| n.element_data().is_some_and(|d| d.inline_layout_data.is_some()))).filter(|e| look(doc, *e, "font-family") == wanted.0).find_map(|e| crate::dom::below(doc, e));
    let Some(below) = found.map(|ratio| ratio * size) else { return };
    if below.round() < below {
        let mut fix = Fix { own: "vertical-align:1px;".into(), ..Default::default() };
        keep(doc, id, &mut fix, &["vertical-align"]);
        add(out, id, fix);
    }
}

fn keep(doc: &BaseDocument, id: NodeId, fix: &mut Fix, names: &[&str]) {
    for name in names {
        fix.said.insert(name.to_string(), look(doc, id, name));
    }
}

/// The room to the left and right of words that flow: a space with no size but for its spacing. A line can't break
/// between it and the word it is next to.
fn pad(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    let side = |which: &str| (px(doc, id, &format!("margin-{which}")), px(doc, id, &format!("padding-{which}")) + px(doc, id, &format!("border-{which}-width")));
    let ((ml, pl), (mr, pr)) = (side("left"), side("right"));
    if ml == 0.0 && mr == 0.0 && pl == 0.0 && pr == 0.0 {
        return;
    }
    let ways = ["top", "right", "bottom", "left"];
    let seen = !matches!(look(doc, id, "background-color").as_str(), "rgba(0, 0, 0, 0)" | "transparent")
        || look(doc, id, "background-image") != "none"
        || look(doc, id, "box-shadow") != "none"
        || ways.iter().any(|w| px(doc, id, &format!("border-{w}-width")) > 0.0);
    let taken = node.before().is_some() || node.after().is_some();
    let mut fix = Fix::default();
    if ((ml != 0.0 || mr != 0.0) && seen) || taken {
        // The space would be painted too. On one line, a box of its own comes out the same.
        let Some((over, under)) = crate::dom::typeface(doc, id) else { return };
        if crate::dom::lines_of(doc, id) != 1 {
            return;
        }
        let tall = over + under;
        let line = look(doc, id, "line-height").trim_end_matches("px").parse::<f64>().map_or(tall, |own| own * SCALE);
        let above = over + ((line - tall) / 2.0).floor();
        let edge = |which: &str| px(doc, id, &format!("padding-{which}")) + px(doc, id, &format!("border-{which}-width"));
        keep(doc, id, &mut fix, &["display", "line-height", "margin", "margin-top", "margin-bottom", "width", "height"]);
        fix.own = format!("display:inline-block;width:auto;height:auto;line-height:{}px;margin-top:{}px;margin-bottom:{}px;",
            plain(tall / SCALE), plain((above - over) / SCALE - edge("top")), plain((line - above - under) / SCALE - edge("bottom")));
    } else {
        let space = |wide: f64| if wide == 0.0 { String::new() } else {
            format!("{ROOM}display:inline;position:static;float:none;font-size:0;line-height:0;padding:0;margin:0;border:0;letter-spacing:{}px;", plain(wide))
        };
        fix.before = space(ml + pl);
        fix.after = space(mr + pr);
    }
    add(out, id, fix);
}

/// A button is as wide as its label where any other box would fill the row.
fn hug(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    let Some(style) = node.primary_styles() else { return };
    if format!("{:?}", style.slow_clone_width()) != "Auto" || look(doc, id, "display").starts_with("inline") || matches!(look(doc, id, "position").as_str(), "absolute" | "fixed") || look(doc, id, "float") != "none" {
        return;
    }
    let round = node.parent.map(|up| look(doc, up, "display")).unwrap_or_default();
    if !matches!(round.as_str(), "block" | "flow-root" | "list-item" | "table-cell" | "inline-block" | "inline") {
        return;
    }
    let fix = Fix { own: "width:fit-content;".into(), ..Default::default() };
    add(out, id, fix);
}

/// A box in a line of words sits on it by the words in the box. The engine leaves that out for text fields, and for
/// some others when it only measures them, so it is told how far down each reaches.
fn sit(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    let display = look(doc, id, "display");
    if !matches!(display.as_str(), "inline-block" | "inline-flex" | "inline-grid") || look(doc, id, "vertical-align") != "baseline" {
        return;
    }
    let button = tag(node) == "button" || matches!(kind(node).as_str(), "button" | "submit" | "reset");
    let own = node.unrounded_layout();
    let below = if matches!(kind(node).as_str(), "checkbox" | "radio" | "range") {
        // One that the page draws is a plain box, and stands on its margin.
        if look(doc, id, "appearance") == "none" { return; }
        0.0
    } else if kind(node) == "color" {
        px(doc, id, "padding-bottom") + px(doc, id, "border-bottom-width") + 5.0
    } else if let Some(field) = node.element_data().and_then(|e| e.text_input_data()) && !button {
        if matches!(kind(node).as_str(), "file" | "image" | "hidden") || field.is_multiline {
            return;
        }
        // Set in the middle of the box, whether or not there is anything in it.
        let Some((over, under)) = crate::dom::face(doc, id) else { return };
        let edge = |which: &str| px(doc, id, &format!("padding-{which}")) + px(doc, id, &format!("border-{which}-width"));
        let inside = own.size.height as f64 - edge("top") - edge("bottom");
        edge("bottom") + (((inside * SCALE - over - under) / 2.0).ceil() + under) / SCALE
    } else {
        if !button && !matches!(tag(node), "select" | "input") && look(doc, id, "overflow-y") != "visible" {
            return;
        }
        let Some(at) = crate::dom::rect_of(doc, id) else { return };
        let empty = button.then(|| at.y + own.size.height as f64 - px(doc, id, "padding-bottom") - px(doc, id, "border-bottom-width"));
        let Some(line) = crate::dom::stands_on(doc, id, display == "inline-block").or(empty) else { return };
        at.y + own.size.height as f64 - line
    };
    let below = below + px(doc, id, "margin-bottom");
    let fix = out.entry(id).or_default();
    keep(doc, id, fix, &["vertical-align", "contain"]);
    fix.own.push_str(&format!("contain:layout;vertical-align:-{}px;", plain(below * SCALE)));
}

#[derive(Clone, Default)]
struct Edge {
    wide: f64,
    style: String,
    colour: String,
}

/// Cells that share their borders. Each line between two of them is given to the one above it or to the left of it.
fn share(doc: &BaseDocument, table: &Node, out: &mut HashMap<NodeId, Fix>) {
    const RANK: [&str; 8] = ["inset", "groove", "outset", "ridge", "dotted", "dashed", "solid", "double"];
    let edge = |id: NodeId, side: &str| {
        let style = look(doc, id, &format!("border-{side}-style"));
        let wide = if matches!(style.as_str(), "none" | "hidden") { 0.0 } else { px(doc, id, &format!("border-{side}-width")) };
        Edge { wide, colour: look(doc, id, &format!("border-{side}-color")), style }
    };
    let wins = |all: Vec<Edge>| {
        if all.iter().any(|e| e.style == "hidden") {
            return Edge::default();
        }
        let rank = |e: &Edge| RANK.iter().position(|r| *r == e.style).map_or(-1, |at| at as i32);
        all.into_iter().reduce(|a, b| if b.wide > a.wide || (b.wide == a.wide && rank(&b) > rank(&a)) { b } else { a }).unwrap_or_default()
    };
    let mut rows: Vec<(NodeId, NodeId)> = vec![];
    let kids = |id: NodeId| doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default();
    let shows = |id: NodeId| if doc.get_node(id).is_some_and(|n| n.is_element()) { look(doc, id, "display") } else { String::new() };
    let mut parts: [Vec<(NodeId, NodeId)>; 3] = Default::default();
    for group in kids(table.id) {
        let at = match shows(group).as_str() { "table-header-group" => 0, "table-footer-group" => 2, "table-row-group" => 1, "table-row" => { parts[1].push((group, group)); continue } _ => continue };
        parts[at].extend(kids(group).into_iter().filter(|r| shows(*r) == "table-row").map(|r| (r, group)));
    }
    // The engine keeps the order they are written in.
    rows.extend(parts.into_iter().flatten());
    let mut grid: Vec<Vec<Option<usize>>> = vec![vec![]; rows.len()];
    // The cell, its first row and column, and how many of each it takes.
    let mut cells: Vec<(NodeId, usize, usize, usize, usize)> = vec![];
    for (y, (row, _)) in rows.iter().enumerate() {
        let mut x = 0;
        for cell in kids(*row) {
            if shows(cell) != "table-cell" {
                continue;
            }
            let span = |name: &str| doc.get_node(cell).and_then(|n| n.attrs()).and_then(|all| all.iter().find(|a| &*a.name.local == name)).and_then(|a| a.value.parse::<usize>().ok()).unwrap_or(1).max(1);
            let (wide, tall) = (span("colspan").min(1000), span("rowspan").min(rows.len() - y));
            while grid[y].get(x).is_some_and(|c| c.is_some()) {
                x += 1;
            }
            for line in &mut grid[y..y + tall] {
                if line.len() < x + wide {
                    line.resize(x + wide, None);
                }
                line[x..x + wide].fill(Some(cells.len()));
            }
            cells.push((cell, y, x, tall, wide));
            x += wide;
        }
    }
    let columns = grid.iter().map(|r| r.len()).max().unwrap_or(0);
    let of = |id: NodeId, side: &str| edge(id, side);
    let mut lines: Vec<[Edge; 4]> = vec![];
    for (cell, y, x, tall, wide) in &cells {
        let (row, group) = rows[*y];
        let (low, low_group) = rows[y + tall - 1];
        let (first, last, left, right) = (*y == 0, y + tall == rows.len(), *x == 0, x + wide == columns);
        let mut top = vec![];
        if first {
            top = vec![of(*cell, "top"), of(row, "top"), of(group, "top"), of(table.id, "top")];
        }
        let mut bottom = vec![of(*cell, "bottom")];
        if last {
            bottom.extend([of(low, "bottom"), of(low_group, "bottom"), of(table.id, "bottom")]);
        } else {
            let (next, next_group) = rows[y + tall];
            bottom.extend(grid[y + tall].get(*x).copied().flatten().map(|n| of(cells[n].0, "top")));
            bottom.extend([of(low, "bottom"), of(next, "top")]);
            if next_group != low_group {
                bottom.extend([of(low_group, "bottom"), of(next_group, "top")]);
            }
        }
        let mut before = vec![];
        if left {
            before = vec![of(*cell, "left"), of(row, "left"), of(group, "left"), of(table.id, "left")];
        }
        let mut after = vec![of(*cell, "right")];
        if right {
            after.extend([of(row, "right"), of(group, "right"), of(table.id, "right")]);
        } else {
            after.extend(grid[*y].get(x + wide).copied().flatten().map(|n| of(cells[n].0, "left")));
        }
        lines.push([wins(before), wins(top), wins(after), wins(bottom)]);
    }
    for (at, (cell, y, x, ..)) in cells.iter().enumerate() {
        let mut fix = Fix::default();
        for (side, own) in ["left", "top", "right", "bottom"].iter().zip(&lines[at]) {
            let names = ["width", "style", "color"].map(|what| format!("border-{side}-{what}"));
            keep(doc, *cell, &mut fix, &names.each_ref().map(|n| n.as_str()));
            keep(doc, *cell, &mut fix, &[&format!("border-{side}")]);
            if own.wide == 0.0 {
                fix.own.push_str(&format!("border-{side}-width:0px;border-{side}-style:none;"));
            } else {
                fix.own.push_str(&format!("border-{side}-width:{}px;border-{side}-style:{};border-{side}-color:{};", own.wide, own.style, own.colour));
            }
        }
        keep(doc, *cell, &mut fix, &["border-width", "border-style", "border-color", "border"]);
        // Half of a shared line is this cell's, and half is its neighbour's.
        let beside = |line: usize, column: usize, side: usize| grid.get(line).and_then(|r| r.get(column)).copied().flatten().map_or(0.0, |n| lines[n][side].wide / 2.0);
        fix.nudge = [
            if *x == 0 { lines[at][0].wide / 2.0 } else { -beside(*y, x - 1, 2) },
            if *y == 0 { lines[at][1].wide / 2.0 } else { -beside(y - 1, *x, 3) },
            -lines[at][2].wide / 2.0,
            -lines[at][3].wide / 2.0,
        ];
        add(out, *cell, fix);
    }
    let mut fix = Fix { own: "border-collapse:separate;border-spacing:0px;border-width:0px;padding:0px;".into(), ..Default::default() };
    keep(doc, table.id, &mut fix, &["border-collapse", "border-spacing", "border-width", "border", "border-top-width", "border-right-width", "border-bottom-width", "border-left-width", "padding"]);
    add(out, table.id, fix);
}

/// The cells of a table that take one column each, by column. Nothing where a column has none, or has a width of its own.
fn by_column(doc: &BaseDocument, table: NodeId) -> Option<Vec<NodeId>> {
    let mut first: Option<NodeId> = None;
    let mut stack = vec![table];
    while let Some(id) = stack.pop() {
        for child in doc.get_node(id)?.children.iter().copied() {
            let Some(node) = doc.get_node(child).filter(|n| n.is_element()) else { continue };
            match look(doc, child, "display").as_str() {
                "table-row" => first = first.or(Some(child)),
                "table-row-group" | "table-header-group" | "table-footer-group" if first.is_none() => {
                    first = node.children.iter().copied().find(|r| look(doc, *r, "display") == "table-row");
                }
                "table-column" | "table-column-group" => return None,
                _ => {}
            }
        }
    }
    let cells: Vec<NodeId> = doc.get_node(first?)?.children.iter().copied().filter(|c| look(doc, *c, "display") == "table-cell").collect();
    let plain = cells.iter().all(|c| doc.get_node(*c).is_some_and(|n| {
        !n.attrs().unwrap_or(&[]).iter().any(|a| &*a.name.local == "colspan" && a.value != "1") && n.primary_styles().is_some_and(|s| format!("{:?}", s.slow_clone_width()) == "Auto")
    }));
    (plain && !cells.is_empty()).then_some(cells)
}

/// Words take up whole 64ths of a dot in a browser, rounded up. That is too little to see, but where one box gets all
/// the room that is left in a row, its margin is what they all come to.
pub fn snug(doc: &BaseDocument, work: &mut Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    let auto = |id: NodeId| doc.get_node(id).and_then(|n| n.primary_styles().map(|s| [format!("{:?}", s.slow_clone_margin_left()), format!("{:?}", s.slow_clone_margin_right())].iter().any(|m| m == "Auto"))).unwrap_or(false);
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id) else { continue };
        if !look(doc, id, "display").ends_with("flex") || !node.children.iter().any(|c| auto(*c)) {
            continue;
        }
        let mut stack = node.children.to_vec();
        while let Some(at) = stack.pop() {
            let Some(node) = doc.get_node(at).filter(|n| n.is_element()) else { continue };
            let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()) else {
                stack.extend(node.children.iter().copied());
                continue;
            };
            let row = node.parent.is_some_and(|up| look(doc, up, "display").ends_with("flex") && look(doc, up, "flex-direction").starts_with("row"));
            if !row || text.layout.len() != 1 || look(doc, at, "flex-grow") != "0" || !node.primary_styles().is_some_and(|s| format!("{:?}", s.slow_clone_width()) == "Auto") {
                continue;
            }
            const PART: f64 = 64.0 * SCALE;
            let own = node.unrounded_layout();
            let edges = if look(doc, at, "box-sizing") == "border-box" { 0.0 } else { (own.padding.left + own.padding.right + own.border.left + own.border.right) as f64 };
            let mut fix = Fix { own: format!("min-width:{}px;", (own.size.width as f64 * PART - 0.01).ceil() / PART - edges), ..Default::default() };
            keep(doc, at, &mut fix, &["min-width"]);
            add(&mut out, at, fix);
        }
    }
    out
}

/// Asks each table that is wider than it needs to be how wide its columns would be if it weren't.
pub fn widest(doc: &BaseDocument, work: &mut Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id).filter(|n| tag(n) == "table") else { continue };
        if look(doc, id, "table-layout") == "fixed" || by_column(doc, id).is_none() {
            continue;
        }
        work.tables.insert(id, node.unrounded_layout().size.width as f64);
        let mut fix = Fix { own: "width:max-content;min-width:0px;max-width:none;".into(), ..Default::default() };
        keep(doc, id, &mut fix, &["min-width", "max-width"]);
        add(&mut out, id, fix);
    }
    out
}

/// Shares a table's spare room out as a browser does: to each column by how wide it would like to be.
pub fn columns(doc: &BaseDocument, work: &mut Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for (id, room) in work.tables.drain() {
        let Some(cells) = by_column(doc, id) else { continue };
        let wide = |id: NodeId| doc.get_node(id).map_or(0.0, |n| n.unrounded_layout().size.width as f64);
        let likes: Vec<f64> = cells.iter().map(|c| wide(*c)).collect();
        let (all, whole) = (likes.iter().sum::<f64>(), wide(id));
        let mut fix = Fix { own: format!("width:{room}px;box-sizing:border-box;"), ..Default::default() };
        keep(doc, id, &mut fix, &["box-sizing"]);
        add(&mut out, id, fix);
        let spare = room - whole;
        if spare < 0.0 || all <= 0.0 {
            continue;
        }
        for (cell, like) in cells.iter().zip(&likes) {
            let mut fix = Fix { own: format!("box-sizing:border-box;width:{}px;", like + spare * like / all), ..Default::default() };
            keep(doc, *cell, &mut fix, &["box-sizing"]);
            add(&mut out, *cell, fix);
        }
    }
    out
}

/// The fixes that need to know where lines break: `text-wrap: balance` and `pretty`.
pub fn from_lines(doc: &BaseDocument, work: &mut Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    let mut done = HashSet::new();
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(text) = node.element_data().and_then(|e| e.inline_layout_data.as_ref()) else { continue };
        let count = text.layout.len();
        if count < 2 || !done.insert(id) {
            continue;
        }
        let style = look(doc, id, "text-wrap-style");
        let style = if style.is_empty() { look(doc, id, "text-wrap") } else { style };
        let (balance, pretty) = (style.contains("balance"), style.contains("pretty"));
        if !(balance && count <= 6 || pretty) || text.text.contains('\n') {
            continue;
        }
        let layout = node.unrounded_layout();
        let room = (layout.size.width - layout.border.left - layout.border.right - layout.padding.left - layout.padding.right) as f64;
        let broken = |wide: f64| {
            let mut copy = text.layout.clone();
            copy.break_all_lines(Some((wide * SCALE) as f32));
            copy
        };
        let ends = |wide: f64| {
            let copy = broken(wide);
            (copy.len(), copy.lines().last().map_or(0.0, |l| { let m = l.metrics(); (m.advance - m.hanging_advance) as f64 / SCALE }))
        };
        let good = |wide: f64| {
            let (lines, last) = ends(wide);
            lines <= count && (balance || last >= room / 3.0)
        };
        if pretty && ends(room).1 >= room / 3.0 {
            continue;
        }
        // The narrowest that keeps to as many lines, or for `pretty` the widest that leaves no short last one.
        let found = if balance {
            let (mut low, mut high) = (room / 2.0 / count as f64, room);
            while high - low > 0.5 {
                let mid = (low + high) / 2.0;
                if good(mid) { high = mid } else { low = mid }
            }
            high
        } else {
            let mut at = room;
            while at > room * 0.6 && !good(at) {
                at -= 1.0;
            }
            if !good(at) { continue }
            at
        };
        let spare = room - found.ceil();
        if spare < 1.0 {
            continue;
        }
        let align = look(doc, id, "text-align");
        let rtl = look(doc, id, "direction") == "rtl";
        let (left, right) = match align.as_str() {
            "center" => (spare / 2.0, spare / 2.0),
            "right" => (spare, 0.0),
            "left" => (0.0, spare),
            "end" if !rtl => (spare, 0.0),
            _ if rtl => (spare, 0.0),
            _ => (0.0, spare),
        };
        let mut fix = Fix::default();
        keep(doc, id, &mut fix, &["padding", "padding-left", "padding-right", "width", "min-width", "max-width", "box-sizing"]);
        fix.own = format!("box-sizing:border-box;width:{0}px;min-width:{0}px;max-width:{0}px;padding-left:{1}px;padding-right:{2}px;",
            layout.size.width, plain(layout.padding.left as f64 + left), plain(layout.padding.right as f64 + right));
        if look(doc, id, "box-sizing") != "border-box" && !look(doc, id, "height").is_empty() && node.primary_styles().is_some_and(|s| format!("{:?}", s.slow_clone_height()) != "Auto") {
            continue;
        }
        add(&mut out, id, fix);
    }
    out
}
