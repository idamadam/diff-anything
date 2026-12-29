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
pub const DEFAULTS: &str = "li{text-align:inherit}table[align=center i]{margin-inline:auto}input,select,textarea{color:#000}rt{line-height:normal}\
input,select,textarea,button{font-weight:400;font-style:normal;font-variant:normal;font-feature-settings:normal;font-variation-settings:normal}input,select,textarea{text-align:start}\
input,select,button{font-family:Arial;font-size:13.3333px}textarea{font-size:13.3333px;box-sizing:content-box}\
button,select,input[type=button],input[type=submit],input[type=reset]{box-sizing:border-box;border-width:2px}\
input{border-width:2px;padding:1px 2px}input[type=button],input[type=submit],input[type=reset],input[type=image]{width:auto;padding:1px 6px}\
input[type=checkbox],input[type=radio]{box-sizing:border-box;width:auto;height:auto;margin:3px 3px 3px 4px;padding:0}input[type=radio]{margin:3px 3px 0 5px}\
input[type=range]{width:auto;height:auto;margin:2px}textarea{overflow:auto}input[type=file],input[type=color]{width:auto;padding:0}";

/// How the room round words that flow starts.
pub const ROOM: &str = "content:\"\\a0\";";

/// The font of a page that names none.
const PLAIN: &str = if cfg!(target_os = "macos") { "html{font-family:Times}" } else { "html{font-family:\"Times New Roman\"}" };

/// Turns on what the engine reads only when asked.
pub fn allow() {
    stylo_static_prefs::set_pref!("layout.css.text-wrap-style.balance.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.text-wrap-style.pretty.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.has-selector.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.nth-child-of.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.at-scope.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.line-clamp.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.display-webkit-box.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.text-emphasis.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.appearance.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.container-queries.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.grid-template-subgrid-value.enabled", true);
}

/// What one search leaves for the next: the tables whose columns are not shared out yet, and where to look.
#[derive(Default)]
pub struct Work {
    /// What stays as it is while only what script laid over the page changes.
    metrics: Metrics,
    #[cfg(target_os = "linux")]
    faces: Vec<String>,
    tables: HashMap<NodeId, Table>,
    /// Where to look, when it isn't the whole page.
    pub within: Option<Vec<NodeId>>,
    /// The properties of our own that the page's style sheets came to. See `controls::read`.
    pub names: Vec<String>,
    /// The captions and the closed `<details>` that are not in their place yet.
    pub boxes: crate::boxes::Boxes,
    /// How far what stands for a missing picture goes below its line of words.
    pub drops: HashMap<NodeId, f64>,
    /// How far the small words of a `<ruby>` reach beside what they go over.
    pub over: HashMap<NodeId, (f64, f64)>,
}

impl Work {
    /// Whether every table's columns are shared out.
    pub fn shared(&self) -> bool {
        self.tables.is_empty()
    }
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
    /// What its containers say. See `containers.rs`.
    pub marks: Option<String>,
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
    /// The style sheets that was read from.
    heard: Option<Vec<(NodeId, String)>>,
    pub containers: crate::containers::Held,
    pub folds: crate::strips::Folds,
    /// What stands in the place of pictures that could not be loaded.
    pub missing: HashMap<NodeId, crate::missing::Shown>,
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
            let sheets: Vec<(NodeId, String)> = crate::dom::sheets(doc);
            if self.containers.read(doc, &sheets) { (self.work.within, again) = (None, true); }
            let new = (self.heard.as_ref() != Some(&sheets)).then(|| crate::controls::read(&sheets));
            self.heard = Some(sheets);
            if let Some((sheet, names)) = new && sheet != self.echo.0 {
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

    /// Whether a style sheet of the page goes by what is inside a thing, or none has been read yet.
    pub fn minds(&self) -> bool { self.heard.as_ref().is_none_or(|all| all.iter().any(|(_, sheet)| sheet.contains(":has("))) }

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
        if self.work.within.is_none() { crate::letters::back(doc); }
        let mut change = doc.mutate();
        for id in old.keys() {
            if change.doc.get_node(*id).is_some() {
                change.clear_attribute(*id, crate::dom::html_name(FIT));
            }
        }
        !old.is_empty()
    }

    /// Goes back to what was there before something was only tried.
    pub fn back(&mut self, doc: &mut BaseDocument, held: HashMap<NodeId, Fix>, tried: &[NodeId]) {
        self.fixes = held;
        for id in tried {
            doc.mutate().clear_attribute(*id, crate::dom::html_name(FIT));
            if self.fixes.contains_key(id) { self.put(doc, HashMap::from([(*id, Fix::default())])); }
        }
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
            if fix.marks.is_some() { held.marks = fix.marks; }
            names.extend(held.marks.clone().filter(|m| !m.is_empty()));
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

use crate::dom::px;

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
        // What is in something that is not shown has no style at all.
        if !node.is_element() || node.primary_styles().is_none() || crate::dom::is_svg(node) || matches!(tag(node), "script" | "style" | "template" | "iframe") {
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
    if fix.nudge != [0.0; 4] {
        held.nudge = fix.nudge;
    }
}

/// What is shown as a table but is none. This comes first, as the engine leaves out what is in it.
pub fn tables(doc: &BaseDocument, work: &Work) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for id in elements(doc, &work.within) { if let Some(node) = doc.get_node(id) { tabled(doc, node, &mut out); } }
    out
}

/// The fixes that follow from what the style sheets say.
pub fn from_style(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    #[cfg(target_os = "linux")]
    if work.within.is_none() { work.faces = faces(doc); }
    let all = elements(doc, &work.within);
    if work.within.is_none() { work.metrics.clear(); }
    for id in all.iter().copied() {
        let name = look(doc, id, "font-family");
        if !work.metrics.contains_key(&name) && let Some(own) = crate::dom::primary(doc, id) { work.metrics.insert(name, own); }
    }
    #[cfg(target_os = "linux")]
    let faces = &work.faces;
    let metrics = &work.metrics;
    for id in all.iter().copied() {
        let Some(node) = doc.get_node(id) else { continue };
        let name = tag(node);
        #[cfg(target_os = "linux")]
        weigh(doc, id, faces, &mut out);
        lift(doc, node, metrics, &work.drops, &mut out);
        if name == "button" || (name == "input" && matches!(kind(node).as_str(), "button" | "submit" | "reset")) {
            hug(doc, node, &mut out);
            sit(doc, node, metrics, &mut out);
        } else if matches!(name, "progress" | "meter") {
            // Stands where its style says, by its own edge.
        } else if name == "input" || (look(doc, id, "display").starts_with("inline-") && !work.drops.contains_key(&id)) {
            sit(doc, node, metrics, &mut out);
        } else if !matches!(name, "br" | "img" | "textarea" | "select" | "canvas" | "video" | "audio" | "object" | "embed" | "table" | "svg") && look(doc, id, "display") == "inline" {
            pad(doc, node, &mut out);
        } else if name == "table" && look(doc, id, "border-collapse") == "collapse" {
            share(doc, node, &mut out);
        }
        if name == "body" { windowed(doc, node, &mut out); }
        marked(doc, node, &mut out);
        clamp(doc, node, &mut out);
    }
    let mut counts = HashMap::new();
    crate::counting::count(doc, &mut counts);
    if work.within.is_some() {
        let inside: HashSet<_> = all.into_iter().collect();
        counts.retain(|id, _| inside.contains(id));
    }
    for (id, fix) in counts { add(&mut out, id, fix); }
    out
}

/// How the body says that it scrolls is how the window does, unless the page says that of its root: the body itself is
/// like any other box, and cuts nothing off.
fn windowed(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let plain = |id: NodeId| ["overflow-x", "overflow-y"].iter().all(|side| look(doc, id, side) == "visible");
    if plain(node.id) || !node.parent.is_some_and(plain) { return }
    let mut fix = Fix { own: "overflow-x:visible;overflow-y:visible;".into(), ..Default::default() };
    keep(doc, node.id, &mut fix, &["overflow-x", "overflow-y", "overflow"]);
    add(out, node.id, fix);
}

/// The mark of a list item stands on a line, also where there is nothing else on it.
fn marked(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    if look(doc, id, "display") != "list-item" || look(doc, id, "list-style-position") != "outside" || (look(doc, id, "list-style-type") == "none" && look(doc, id, "list-style-image") == "none") { return }
    if node.before().is_some() || node.after().is_some() { return }
    let l = node.unrounded_layout();
    let none = l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom < 0.01;
    // Where it holds something with no line in it, such as a rule, the layout gives the mark its line.
    if none && node.children.iter().all(|c| crate::dom::empty(doc, *c)) { add(out, id, Fix { before: "content:\"\u{200b}\";".into(), ..Default::default() }) }
}

/// What is shown as a table and has no rows or cells in it, but words or boxes: they are in one cell that nobody wrote.
fn tabled(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let shown = look(doc, node.id, "display");
    if !matches!(shown.as_str(), "table" | "inline-table") || tag(node) == "table" || node.children.iter().any(|c| doc.get_node(*c).is_some_and(|n| n.is_element()) && look(doc, *c, "display").starts_with("table")) { return }
    if node.children.iter().all(|c| doc.get_node(*c).is_none_or(|n| !n.is_element() && crate::dom::text_of(doc, *c).trim().is_empty())) { return }
    // Words with a line on both sides, which share what is left: that fills the width.
    let sides = [node.before(), node.after()].map(|side| side.filter(|s| look(doc, *s, "display") == "table-cell" && said(doc, *s, "width").1.is_some()));
    if shown == "table" && let [Some(_), Some(_)] = sides && node.children.iter().filter(|c| doc.get_node(**c).is_some_and(|n| n.is_element()) || !crate::dom::text_of(doc, **c).trim().is_empty()).count() == 1 {
        let side = "display:block;width:auto;flex:1 1 0px;";
        let mut fix = Fix { own: "display:flex;".into(), before: side.into(), after: side.into(), ..Default::default() };
        keep(doc, node.id, &mut fix, &["display"]);
        add(out, node.id, fix);
        return;
    }
    let mut fix = Fix { own: if shown == "table" { "display:flow-root;".into() } else { "display:inline-block;".into() }, ..Default::default() };
    keep(doc, node.id, &mut fix, &["display"]);
    if shown == "table" && node.primary_styles().is_some_and(|s| format!("{:?}", s.slow_clone_width()) == "Auto") { fix.own.push_str("width:fit-content;"); }
    add(out, node.id, fix);
}

/// A box that shows so many lines and no more, and one with a shape of its own and a greatest or least height, which
/// the engine makes narrower too, whatever width it was given.
fn clamp(doc: &BaseDocument, node: &Node, out: &mut HashMap<NodeId, Fix>) {
    let Some(style) = node.primary_styles() else { return };
    let id = node.id;
    let mut fix = Fix::default();
    if let Some(most) = crate::boxes::lines(doc, id)
        && let all = crate::boxes::lines_in(doc, id)
        && all.len() > most
        && let Some(at) = crate::dom::rect_of(doc, id)
    {
        let edge = if look(doc, id, "box-sizing") == "border-box" { px(doc, id, "padding-bottom") + px(doc, id, "border-bottom-width") } else { -px(doc, id, "padding-top") - px(doc, id, "border-top-width") };
        fix.own = format!("max-height:{}px;", plain(all[most - 1].2 - at.y + edge));
        keep(doc, id, &mut fix, &["max-height"]);
    } else if style.get_position().aspect_ratio.ratio != style::values::generics::position::PreferredRatio::None && look(doc, id, "position") != "absolute" && !matches!(tag(node), "img" | "video" | "canvas" | "svg") {
        let (high, low) = (look(doc, id, "max-height"), look(doc, id, "min-height"));
        let own = |v: &str| v.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 0.0);
        let wide = format!("{:?}", style.slow_clone_width()) != "Auto";
        let l = node.unrounded_layout();
        // Only where the height came from the width.
        if format!("{:?}", style.slow_clone_height()) == "Auto" && (own(&high).is_some_and(|h| (l.size.height as f64 - h).abs() < 0.02) || own(&low).is_some_and(|h| (l.size.height as f64 - h).abs() < 0.02)) && (wide || look(doc, id, "display") == "block") {
            fix.own = format!("aspect-ratio:auto;height:{}px;", if look(doc, id, "box-sizing") == "border-box" { l.size.height } else { l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom });
            keep(doc, id, &mut fix, &["aspect-ratio"]);
        }
    }
    if !fix.own.is_empty() { add(out, id, fix); }
}

/// The names of the fonts that a page brings along.
#[cfg(target_os = "linux")]
fn faces(doc: &BaseDocument) -> Vec<String> {
    let mut out = vec![];
    for (_, text) in crate::dom::sheets(doc) {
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

/// How far each typeface goes below the line, and how high its small letters are, for each dot of its size.
type Metrics = HashMap<String, (f64, f64)>;

/// On Linux, Chrome moves a dot of some typefaces from above the line to below it, where rounding has made them too
/// short there. The words themselves come out the same, but what stands on the line with them does not.
fn moved(doc: &BaseDocument, id: NodeId, metrics: &Metrics) -> f64 {
    let Some((below, _)) = metrics.get(&look(doc, id, "font-family")).filter(|_| cfg!(target_os = "linux")) else { return 0.0 };
    let below = below * px(doc, id, "font-size") * SCALE;
    if below.round() < below - 0.001 { 1.0 } else { 0.0 }
}

/// Where something in a line of words stands, for what the engine sees otherwise: it takes a length for so many dots, has
/// its own idea of how far a <sub> goes down, and knows nothing of `moved`.
fn lift(doc: &BaseDocument, node: &Node, metrics: &Metrics, drops: &HashMap<NodeId, f64>, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    let Some(up) = node.parent.filter(|_| look(doc, id, "display").starts_with("inline")) else { return };
    let said = look(doc, id, "vertical-align");
    let whole = matches!(tag(node), "svg" | "img" | "canvas" | "video") || look(doc, id, "display") != "inline";
    let size = px(doc, up, "font-size") * SCALE;
    let own = match said.as_str() {
        "baseline" => -drops.get(&id).unwrap_or(&0.0) * SCALE,
        "sub" => -(size / 5.0 + 1.0),
        "super" => size / 3.0 + 1.0,
        // Its middle is as high as half a small letter.
        "middle" if whole => match metrics.get(&look(doc, up, "font-family")) {
            Some((_, tall)) => size * tall / 2.0 - (node.unrounded_layout().size.height as f64 + px(doc, id, "margin-top") + px(doc, id, "margin-bottom")) * SCALE / 2.0,
            None => return,
        },
        part if part.ends_with('%') => match (part.trim_end_matches('%').parse::<f64>(), look(doc, id, "line-height").trim_end_matches("px").parse::<f64>()) { (Ok(part), Ok(line)) => part / 100.0 * line * SCALE, _ => return },
        length => match length.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()) { Some(v) => v * SCALE, None => return },
    };
    // One that stands by its own words has them moved too, and `sit` sees to it.
    // The engine takes a length in the screen's dots for a box, and in CSS pixels for words.
    let own = own + moved(doc, up, metrics) - if whole { 0.0 } else { moved(doc, id, metrics) };
    if own == 0.0 && said == "baseline" { return }
    let mut fix = Fix { own: format!("vertical-align:{}px;", plain(if whole { own } else { own / SCALE })), ..Default::default() };
    keep(doc, id, &mut fix, &["vertical-align"]);
    // Words are only put on their line again when something about their font is new. This is how they are set anyway.
    if !whole && look(doc, id, "font-feature-settings") == "normal" {
        fix.own.push_str("font-feature-settings:\"kern\" 1;");
        keep(doc, id, &mut fix, &["font-feature-settings"]);
    }
    // The engine puts a box on its line again when it is laid out anew.
    if whole {
        fix.own.push_str("contain:layout;");
        keep(doc, id, &mut fix, &["contain"]);
    }
    add(out, id, fix);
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
    // With nothing in it there is nothing to see but its padding.
    let bare = !taken && pl + pr == 0.0 && node.children.iter().all(|c| crate::dom::empty(doc, *c));
    // Something in it that is taller, or stands higher or lower, would make that box taller as well.
    let plain_words = taken || node.children.iter().all(|c| !doc.get_node(*c).is_some_and(|n| n.is_element()) || crate::dom::empty(doc, *c));
    if ((ml != 0.0 || mr != 0.0) && seen && !bare && plain_words) || taken {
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
fn sit(doc: &BaseDocument, node: &Node, metrics: &Metrics, out: &mut HashMap<NodeId, Fix>) {
    let id = node.id;
    let display = look(doc, id, "display");
    if !matches!(display.as_str(), "inline-block" | "inline-flex" | "inline-grid") {
        return;
    }
    let said = look(doc, id, "vertical-align");
    let Some(raised) = (if said == "baseline" { Some(0.0) } else { said.strip_suffix("px").and_then(|v| v.parse::<f64>().ok()) }) else { return };
    // Without words, or cut off at its edge, it stands on its foot.
    let mut foot = false;
    let button = tag(node) == "button" || matches!(kind(node).as_str(), "button" | "submit" | "reset");
    let own = node.unrounded_layout();
    let below = if tag(node) == "textarea" {
        foot = true;
        0.0
    } else if matches!(kind(node).as_str(), "checkbox" | "radio" | "range") {
        // One that the page draws is a plain box, and stands on its margin. A slider stands on its edge all the same.
        if look(doc, id, "appearance") == "none" && kind(node) != "range" { return; }
        0.0
    } else if kind(node) == "color" {
        px(doc, id, "padding-bottom") + px(doc, id, "border-bottom-width") + 4.0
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
        let Some(at) = crate::dom::rect_of(doc, id) else { return };
        // One that lays out its parts in a row stands by the first of them, by its foot if it has no words.
        let first = node.layout_children.borrow().as_ref().filter(|_| display == "inline-flex").and_then(|all| all.iter().copied().find(|c| !matches!(look(doc, *c, "position").as_str(), "absolute" | "fixed")));
        let line = match first.filter(|_| node.element_data().is_none_or(|e| e.inline_layout_data.is_none())) {
            Some(first) => crate::dom::stands_on(doc, first, false).or_else(|| crate::dom::rect_of(doc, first).map(|r| r.y + r.height + moved(doc, id, metrics) / SCALE)),
            None if !button && !matches!(tag(node), "select" | "input") && look(doc, id, "overflow-y") != "visible" => None,
            // A button without words stands on the foot of its inside.
            None => crate::dom::stands_on(doc, id, display == "inline-block" && !button).or(button.then(|| at.y + own.size.height as f64 - px(doc, id, "padding-bottom") - px(doc, id, "border-bottom-width"))),
        };
        foot = line.is_none();
        line.map_or(0.0, |line| at.y + own.size.height as f64 - line)
    };
    let shift = node.parent.map_or(0.0, |up| moved(doc, up, metrics)) - if foot { 0.0 } else { moved(doc, id, metrics) };
    // Its foot is that of its margin.
    let below = below + if foot { 0.0 } else { px(doc, id, "margin-bottom") } - shift / SCALE;
    let fix = out.entry(id).or_default();
    keep(doc, id, fix, &["vertical-align", "contain"]);
    fix.own.push_str(&format!("contain:layout;vertical-align:{}px;", plain((raised - below) * SCALE)));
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
    // Where a line of cells has borders of different widths, the widest says how far they all are from where a browser has them.
    let (mut down, mut over) = (vec![0.0f64; rows.len() + 1], vec![0.0f64; columns + 1]);
    for (own, (_, y, x, tall, wide)) in lines.iter().zip(&cells) {
        let wide_at = |line: &mut f64, wide: f64| *line = line.max(wide / 2.0);
        if *x == 0 { wide_at(&mut over[0], own[0].wide); }
        if *y == 0 { wide_at(&mut down[0], own[1].wide); }
        wide_at(&mut over[x + wide], own[2].wide);
        wide_at(&mut down[y + tall], own[3].wide);
    }
    for (at, (cell, y, x, tall, wide)) in cells.iter().enumerate() {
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
        fix.nudge = [if *x == 0 { over[0] } else { -over[*x] }, if *y == 0 { down[0] } else { -down[*y] }, -over[x + wide], -down[y + tall]];
        add(out, *cell, fix);
    }
    let mut fix = Fix { own: "border-collapse:separate;border-spacing:0px;border-width:0px;padding:0px;".into(), ..Default::default() };
    keep(doc, table.id, &mut fix, &["border-collapse", "border-spacing", "border-width", "border", "border-top-width", "border-right-width", "border-bottom-width", "border-left-width", "padding"]);
    add(out, table.id, fix);
}

/// Words take up whole 64ths of a dot in a browser, rounded up. That is too little to see, but where one box gets all
/// the room that is left in a row, its margin is what they all come to.
pub fn snug(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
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

/// How wide a table and its cells would be with nothing to go by but what is in them.
#[derive(Default, Clone, Copy)]
struct Room {
    /// With a break wherever there can be one, and with none.
    least: f64,
    most: f64,
    /// Whether it says how wide it is, and which part of the whole table it asks for, in hundredths.
    set: bool,
    part: f64,
}

/// A table whose columns go by what is in them.
struct Table {
    /// How many tables it is in.
    deep: usize,
    /// Each cell, its first column, how many it takes, and its room.
    cells: Vec<(NodeId, usize, usize, Room)>,
    columns: Vec<Room>,
    /// The room round and between the columns.
    round: f64,
    between: f64,
    whole: Room,
}

/// A length in the 64ths of a dot that a browser counts in, so that words that just fit still do.
fn up(css: f64) -> f64 {
    ((css * 128.0) - 0.01).ceil() / 128.0
}

fn down(css: f64) -> f64 {
    ((css * 128.0) + 0.001).floor() / 128.0
}

/// The share of `spare` that is due to `by` of `all`, in whole parts of a dot and never rounded up.
fn shared(spare: f64, by: f64, all: f64) -> f64 {
    let parts = |css: f64| (css * 128.0).round();
    // By columns that count as one each, or by how wide they are: the parts cancel out either way.
    (parts(spare) * by / all + 1e-7).floor() / 128.0
}

/// How wide the engine makes something that may be as narrow, or as wide, as it likes.
pub fn alone(doc: &mut BaseDocument, id: NodeId, least: bool) -> f64 {
    use taffy::{AvailableSpace, LayoutInput, LayoutPartialTree, Line, RequestedAxis, RunMode, Size, SizingMode};
    let across = if least { AvailableSpace::MinContent } else { AvailableSpace::MaxContent };
    let ask = LayoutInput {
        run_mode: RunMode::ComputeSize,
        sizing_mode: SizingMode::ContentSize,
        axis: RequestedAxis::Horizontal,
        known_dimensions: Size::NONE,
        known_dimensions_are_definite: Size { width: true, height: true },
        parent_size: Size::NONE,
        available_space: Size { width: across, height: AvailableSpace::MaxContent },
        vertical_margins_are_collapsible: Line { start: false, end: false },
    };
    blitz_dom::LayoutPassState::new(doc).compute_child_layout(taffy::NodeId::from(id.as_u64()), ask).size.width as f64
}

/// What a style sheet says about a length: so many dots, or a part of what it is in.
fn said(doc: &BaseDocument, id: NodeId, which: &str) -> (Option<f64>, Option<f64>) {
    use style::values::computed::{MaxSize, Size};
    let Some(style) = doc.get_node(id).and_then(|n| n.primary_styles()) else { return (None, None) };
    let of = |l: &style::values::computed::LengthPercentage| (l.to_length().map(|v| v.px() as f64), l.to_percentage().map(|p| p.0 as f64 * 100.0));
    match which {
        "width" => match style.slow_clone_width() { Size::LengthPercentage(l) => of(&l.0), _ => (None, None) },
        "min-width" => match style.slow_clone_min_width() { Size::LengthPercentage(l) => of(&l.0), _ => (None, None) },
        _ => match style.slow_clone_max_width() { MaxSize::LengthPercentage(l) => of(&l.0), _ => (None, None) },
    }
}

/// Shares `room` out over columns as a browser does. First each has what it needs, then the parts of the whole that were
/// asked for, then the widths that were, then what the rest would like, and what is left goes by how wide they are.
fn share_out(columns: &[Room], room: f64) -> Vec<f64> {
    let part = |c: &Room| if c.part > 0.0 { down(room * c.part / 100.0).max(c.least) } else { c.least };
    let steps: [Vec<f64>; 4] = [
        columns.iter().map(|c| c.least).collect(),
        columns.iter().map(part).collect(),
        columns.iter().map(|c| if c.part == 0.0 && c.set { c.most } else { part(c) }).collect(),
        columns.iter().map(|c| if c.part == 0.0 { c.most } else { part(c) }).collect(),
    ];
    let sum = |all: &[f64]| all.iter().sum::<f64>();
    let grow = |from: &[f64], by: Vec<f64>, spare: f64, kind: &dyn Fn(&Room) -> bool| {
        let all = sum(&by);
        let mut out: Vec<f64> = from.iter().zip(&by).map(|(own, by)| own + if all > 0.0 { shared(spare, *by, all) } else { 0.0 }).collect();
        // What rounding leaves over is the last one's of the kind that shares, also if that one has nothing to gain.
        if all > 0.0 && let Some(last) = columns.iter().rposition(kind) { out[last] += from.iter().sum::<f64>() + spare - sum(&out); }
        out
    };
    if room <= sum(&steps[0]) { return steps[0].clone(); }
    let kinds: [&dyn Fn(&Room) -> bool; 4] = [&|_| true, &|c| c.part > 0.0, &|c| c.part == 0.0 && c.set, &|c| c.part == 0.0 && !c.set];
    for at in 1..4 {
        let (low, high) = (&steps[at - 1], &steps[at]);
        if room < sum(high) {
            return grow(low, low.iter().zip(high).map(|(a, b)| b - a).collect(), room - sum(low), kinds[at]);
        }
    }
    let last = &steps[3];
    let by = |take: &dyn Fn(&Room) -> f64| columns.iter().map(take).collect::<Vec<f64>>();
    let ways: [Vec<f64>; 5] = [
        by(&|c| if !c.set && c.part == 0.0 { c.most } else { 0.0 }),
        by(&|c| if !c.set && c.part == 0.0 { 1.0 } else { 0.0 }),
        by(&|c| if c.part == 0.0 { c.most } else { 0.0 }),
        by(&|c| c.part),
        by(&|_| 1.0),
    ];
    let Some(way) = ways.iter().position(|w| sum(w) > 0.0) else { return last.clone() };
    let kind = [3, 3, 2, 1, 0][way];
    grow(last, ways[way].clone(), room - sum(last), &|c| kinds[kind](c) || (way == 2 && c.part == 0.0))
}

/// Each cell of a table with its first column and how many it takes, and how many columns there are. The columns that
/// are said by themselves come with them.
pub fn cells_of(doc: &BaseDocument, table: NodeId) -> (Vec<(NodeId, usize, usize)>, Vec<NodeId>) {
    let kids = |id: NodeId| doc.get_node(id).map(|n| n.children.to_vec()).unwrap_or_default();
    let shows = |id: NodeId| if doc.get_node(id).is_some_and(|n| n.is_element()) { look(doc, id, "display") } else { String::new() };
    let span = |id: NodeId, name: &str| doc.get_node(id).and_then(|n| n.attrs()).and_then(|all| all.iter().find(|a| &*a.name.local == name)).and_then(|a| a.value.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, 1000);
    let (mut parts, mut said): ([Vec<Vec<NodeId>>; 3], Vec<NodeId>) = Default::default();
    let row = |id: NodeId| kids(id).into_iter().filter(|c| shows(*c) == "table-cell").collect::<Vec<_>>();
    for id in kids(table) {
        let at = match shows(id).as_str() {
            "table-header-group" => 0, "table-row-group" => 1, "table-footer-group" => 2,
            "table-row" => { parts[1].push(row(id)); continue }
            "table-column" => { said.extend(vec![id; span(id, "span")]); continue }
            "table-column-group" => {
                let own: Vec<_> = kids(id).into_iter().filter(|c| shows(*c) == "table-column").collect();
                if own.is_empty() { said.extend(vec![id; span(id, "span")]); }
                for one in own { said.extend(vec![one; span(one, "span")]); }
                continue
            }
            _ => continue,
        };
        parts[at].extend(kids(id).into_iter().filter(|r| shows(*r) == "table-row").map(row));
    }
    let (mut out, mut taken) = (vec![], Vec::<usize>::new());
    for row in parts.into_iter().flatten() {
        let mut x = 0;
        for left in &mut taken { *left = left.saturating_sub(1); }
        for cell in row {
            while taken.get(x).is_some_and(|left| *left > 0) { x += 1; }
            let wide = span(cell, "colspan");
            if taken.len() < x + wide { taken.resize(x + wide, 0); }
            taken[x..x + wide].fill(span(cell, "rowspan"));
            out.push((cell, x, wide));
            x += wide;
        }
    }
    (out, said)
}

/// Whether a cell's padding on one side goes by how wide its table is.
fn parted(doc: &BaseDocument, cell: NodeId, side: &str) -> bool {
    doc.get_node(cell).and_then(|n| n.primary_styles()).is_some_and(|own| {
        let own = own.get_padding();
        match side { "left" => &own.padding_left, "right" => &own.padding_right, "top" => &own.padding_top, _ => &own.padding_bottom }.0.has_percentage()
    })
}

/// The padding of a cell on one side. A percentage is one of the room for the table's columns, or nothing where that is
/// not known yet.
fn padding(doc: &BaseDocument, cell: NodeId, side: &str, room: Option<f64>) -> f64 {
    let part = doc.get_node(cell).and_then(|n| n.primary_styles()).and_then(|own| {
        let own = own.get_padding();
        let said = match side { "left" => &own.padding_left, "right" => &own.padding_right, "top" => &own.padding_top, _ => &own.padding_bottom };
        said.0.has_percentage().then(|| said.0.resolve(style::values::computed::Length::new(room.unwrap_or(0.0) as f32)).px() as f64)
    });
    part.map_or_else(|| px(doc, cell, &format!("padding-{side}")), |own| down(own.max(0.0)))
}

/// The padding and the borders to the left and right of what is in a cell.
fn cell_edges(doc: &BaseDocument, cell: NodeId, room: Option<f64>) -> f64 {
    ["left", "right"].iter().map(|s| padding(doc, cell, s, room) + px(doc, cell, &format!("border-{s}-width"))).sum()
}

/// Asks each table how wide its columns need to be, and how wide they would like to be.
pub fn widest(doc: &mut BaseDocument, work: &mut Work, fixes: &HashMap<NodeId, Fix>) {
    for id in elements(doc, &work.within) {
        let Some(node) = doc.get_node(id) else { continue };
        if !matches!(look(doc, id, "display").as_str(), "table" | "inline-table") { continue }
        let wide_set = node.primary_styles().is_some_and(|s| format!("{:?}", s.slow_clone_width()) != "Auto");
        let fixed = wide_set && look(doc, id, "table-layout") == "fixed";
        let parent = node.parent;
        let (cells, cols) = cells_of(doc, id);
        if cells.is_empty() { continue }
        let mut deep = 0;
        let mut at = parent;
        while let Some(up) = at {
            deep += work.tables.contains_key(&up) as usize;
            at = doc.get_node(up).and_then(|n| n.parent);
        }
        let between = if look(doc, id, "border-collapse") == "collapse" { 0.0 } else { look(doc, id, "border-spacing").split(' ').next().and_then(|v| v.trim_end_matches("px").parse().ok()).unwrap_or(0.0) };
        let own = |side: &str| px(doc, id, &format!("padding-{side}")) + px(doc, id, &format!("border-{side}-width"));
        let (first, last) = (cells.iter().filter(|c| c.1 == 0).map(|c| c.0), cells.iter().map(|c| c.1 + c.2).max().unwrap_or(0));
        let half = |cell: NodeId, side: usize| fixes.get(&cell).map_or(0.0, |f| f.nudge[side].abs());
        let outer = first.map(|c| half(c, 0)).fold(0.0, f64::max) + cells.iter().filter(|c| c.1 + c.2 == last).map(|c| half(c.0, 2)).fold(0.0, f64::max);
        let round = outer + own("left") + own("right") + between * 2.0;
        // A cell that shares its borders has all of one here, where a browser gives it half of two.
        let over = |cell: NodeId| fixes.get(&cell).map_or(0.0, |f| f.nudge[2] - f.nudge[0]);
        let mut found = vec![];
        if fixed {
            let cells = cells.into_iter().map(|(cell, x, wide)| (cell, x, wide, Room::default())).collect();
            work.tables.insert(id, Table { deep, cells, columns: vec![], round, between, whole: Room { set: true, ..Default::default() } });
            continue;
        }
        for (cell, x, wide) in cells {
            let edge = cell_edges(doc, cell, None);
            let more = if look(doc, cell, "box-sizing") == "border-box" { 0.0 } else { edge };
            let of = |which: &str| said(doc, cell, which);
            let ((set, part), (low, _), (high, _)) = (of("width"), of("min-width"), of("max-width"));
            let set = set.filter(|w| *w > 0.0).map(|w| (w + more).max(edge));
            let (least, most) = (alone(doc, cell, true), alone(doc, cell, false));
            let least = up(least).max(low.map_or(0.0, |w| w + more));
            let mut most = set.unwrap_or(up(most)).max(least);
            if let Some(high) = high { most = most.min(high + more).max(least); }
            found.push((cell, x, wide, Room { least: least + over(cell), most: most + over(cell), set: set.is_some(), part: part.unwrap_or(0.0) }));
        }
        let count = found.iter().map(|(_, x, wide, _)| x + wide).max().unwrap_or(0);
        let mut columns = vec![Room::default(); count];
        for (at, col) in cols.iter().enumerate().take(count) {
            let ((set, part), (low, _)) = (said(doc, *col, "width"), said(doc, *col, "min-width"));
            let low = low.unwrap_or(0.0);
            columns[at] = Room { least: low, most: set.unwrap_or(0.0).max(low), set: set.is_some_and(|w| w > 0.0), part: part.unwrap_or(0.0) };
        }
        for (_, x, _, room) in found.iter().filter(|c| c.2 == 1) { columns[*x].hold(room); }
        let mut wide: Vec<_> = found.iter().filter(|c| c.2 > 1).copied().collect();
        wide.sort_by_key(|c| c.2);
        for (_, x, wide, room) in wide {
            let these = &mut columns[x..x + wide];
            let gaps = between * (wide - 1) as f64;
            let asked: f64 = these.iter().map(|c| c.part).sum();
            if room.part > asked && these.iter().any(|c| c.part == 0.0) {
                let free: Vec<f64> = these.iter().map(|c| if c.part == 0.0 { c.most } else { 0.0 }).collect();
                let (all, many) = (free.iter().sum::<f64>(), these.iter().filter(|c| c.part == 0.0).count() as f64);
                for (own, by) in these.iter_mut().zip(free) {
                    if own.part == 0.0 { own.part = (room.part - asked) * if all > 0.0 { by / all } else { 1.0 / many }; }
                }
            }
            let least = share_out(these, room.least - gaps);
            for (own, least) in these.iter_mut().zip(least) { own.least = own.least.max(least); own.most = own.most.max(own.least); }
            let most = share_out(these, room.most - gaps);
            for (own, most) in these.iter_mut().zip(most) { own.most = own.most.max(most); }
        }
        // No more than all of it can be asked for.
        let mut left = 100.0;
        for own in &mut columns { own.part = own.part.min(left); left -= own.part; }
        let gaps = round + between * (count - 1) as f64;
        let least = columns.iter().map(|c| c.least).sum::<f64>();
        let mut most = columns.iter().map(|c| c.most).sum::<f64>();
        for own in columns.iter().filter(|c| c.part > 0.0) { most = most.max(own.most * 100.0 / own.part); }
        let rest = columns.iter().filter(|c| c.part == 0.0).map(|c| c.most).sum::<f64>();
        if rest > 0.0 && left < 100.0 { most = most.max(if left > 0.0 { rest * 100.0 / left } else { 1e6 }); }
        let round_it = crate::boxes::narrowest(doc, id);
        let whole = Room { least: (least + gaps).max(round_it), most: (most + gaps).max(round_it), set: wide_set, part: 0.0 };
        work.tables.insert(id, Table { deep, cells: found, columns, round, between, whole });
    }
}

impl Room {
    /// Makes a column hold this cell too.
    fn hold(&mut self, cell: &Room) {
        self.least = self.least.max(cell.least);
        self.most = if cell.set && !self.set { cell.most } else if self.set && !cell.set { self.most } else { self.most.max(cell.most) }.max(self.least);
        self.set |= cell.set;
        self.part = self.part.max(cell.part);
    }
}

/// Gives the columns of the outermost tables that are left the widths a browser would. How wide those further in are
/// goes by them, so they come after.
pub fn columns(doc: &BaseDocument, work: &mut Work, fixes: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    let Some(deep) = work.tables.values().map(|t| t.deep).min() else { return out };
    for (id, table) in work.tables.extract_if(|_, t| t.deep == deep) {
        let Some(node) = doc.get_node(id) else { continue };
        let mut wide = node.unrounded_layout().size.width as f64;
        // As wide as it likes, where there is the room.
        if !table.whole.set && let Some(up) = node.parent.and_then(|up| doc.get_node(up)) && matches!(look(doc, up.id, "display").as_str(), "block" | "flow-root" | "list-item" | "table-cell") {
            let l = up.unrounded_layout();
            let inside = (l.size.width - l.padding.left - l.padding.right - l.border.left - l.border.right) as f64 - px(doc, id, "margin-left").max(0.0) - px(doc, id, "margin-right").max(0.0);
            wide = table.whole.most.min(inside).max(px(doc, id, "min-width"));
        }
        // The engine has the room round the cells beside the width that is said, where that is for what is inside.
        if table.whole.set && look(doc, id, "box-sizing") == "content-box" { wide -= table.between * 2.0; }
        let wide = wide.max(table.whole.least);
        let room = wide - table.round;
        for (cell, ..) in &table.cells {
            let own: String = ["top", "right", "bottom", "left"].iter().filter(|side| parted(doc, *cell, side)).map(|side| format!("padding-{side}:{}px;", plain(padding(doc, *cell, side, Some(room))))).collect();
            if !own.is_empty() { add(&mut out, *cell, Fix { own, ..Default::default() }); }
        }
        if table.columns.is_empty() { continue }
        let gaps = table.round + table.between * table.columns.len().saturating_sub(1) as f64;
        let widths = share_out(&table.columns, wide - gaps);
        let mut fix = Fix { own: format!("width:{0}px;min-width:{0}px;max-width:none;box-sizing:border-box;", plain(wide)), ..Default::default() };
        keep(doc, id, &mut fix, &["box-sizing", "min-width", "max-width"]);
        add(&mut out, id, fix);
        // What a <col> says has been taken into account, and the engine would hold on to it.
        for col in cells_of(doc, id).1.into_iter().collect::<HashSet<_>>() {
            let mut fix = Fix { own: "width:auto;min-width:0px;".into(), ..Default::default() };
            keep(doc, col, &mut fix, &["min-width"]);
            add(&mut out, col, fix);
        }
        let held = |cell: NodeId| fixes.get(&cell).map_or(0.0, |f| f.nudge[0] - f.nudge[2]);
        for (cell, x, span, _) in &table.cells {
            let own = held(*cell) + widths[*x..x + span].iter().sum::<f64>() + table.between * (span - 1) as f64;
            let own = plain(if look(doc, *cell, "box-sizing") == "border-box" { own } else { own - cell_edges(doc, *cell, Some(room)) }.max(0.0));
            let mut fix = Fix { own: format!("width:{0};min-width:{own}px;max-width:{own}px;", if *span == 1 { format!("{own}px") } else { "auto".into() }), ..Default::default() };
            keep(doc, *cell, &mut fix, &["min-width", "max-width"]);
            add(&mut out, *cell, fix);
        }
    }
    out
}

/// The cells of a row that go by their words have the first line of each at the same height, and one without a line goes by
/// the bottom of what is in it. The engine puts them all at the top.
pub fn level(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for row in elements(doc, &work.within) {
        if look(doc, row, "display") != "table-row" { continue }
        let Some(node) = doc.get_node(row) else { continue };
        let stand = |id: NodeId| {
            let at = crate::dom::rect_of(doc, id)?;
            let l = doc.get_node(id)?.unrounded_layout();
            let bare = (l.border.top + l.padding.top) as f64;
            if doc.get_node(id)?.children.iter().all(|c| crate::dom::empty(doc, *c)) { return None }
            let line = crate::dom::stands_on(doc, id, false).map(|line| line - at.y - moved(doc, id, &work.metrics) / SCALE);
            Some(line.unwrap_or_else(|| doc.get_node(id).map_or(bare, |n| n.layout_children.borrow().iter().flatten().filter_map(|c| doc.get_node(*c)).map(|c| { let l = c.unrounded_layout(); (l.location.y + l.size.height + l.margin.bottom) as f64 }).fold(bare, f64::max))))
        };
        let cells: Vec<(NodeId, f64)> = node.children.iter().copied()
            .filter(|c| doc.get_node(*c).is_some_and(|n| n.is_element()) && look(doc, *c, "display") == "table-cell" && !matches!(look(doc, *c, "vertical-align").as_str(), "top" | "middle" | "bottom"))
            .filter_map(|c| Some((c, stand(c)?))).collect();
        let low = cells.iter().map(|c| c.1).fold(0.0, f64::max);
        for (cell, own) in cells {
            if low - own < 0.005 { continue }
            let mut fix = Fix { own: format!("padding-top:{}px;", plain(px(doc, cell, "padding-top") + low - own)), ..Default::default() };
            keep(doc, cell, &mut fix, &["padding-top", "padding"]);
            add(&mut out, cell, fix);
        }
    }
    out
}

/// Breaks the lines of `text-wrap: balance` and `pretty` where Chrome does. Of all ways to set a balanced text in as many
/// lines, up to six, it takes the one whose lines come nearest to the full width, by the sum of the squares of what each
/// falls short, but leaves no word alone at the end of more than three. With three or fewer it looks only for the widest
/// line to be as narrow as can be. In a pretty one it does the same with the last four lines, where the last would be one word that is
/// shorter than a third of the width, and the last line may be as short as it likes if it has more than one word.
pub fn even(doc: &mut BaseDocument) {
    let all: Vec<(NodeId, bool)> = doc.tree().iter().filter(|(_, n)| n.element_data().and_then(|e| e.inline_layout_data.as_ref()).is_some_and(|t| t.layout.len() > 1)).filter_map(|(id, _)| {
        let style = look(doc, id, "text-wrap-style");
        let style = if style.is_empty() { look(doc, id, "text-wrap") } else { style };
        if style.contains("balance") { Some((id, true)) } else if style.contains("pretty") { Some((id, false)) } else { None }
    }).collect();
    for (id, balance) in all {
        let Some(node) = doc.get_node_mut(id) else { continue };
        let own = node.unrounded_layout();
        let room = (own.size.width - own.border.left - own.border.right - own.padding.left - own.padding.right) * SCALE as f32 + 0.05;
        let Some(text) = node.element_data_mut().and_then(|e| e.inline_layout_data.as_mut()) else { continue };
        let count = text.layout.len();
        if balance && count > 6 || text.text.contains(['\n', '\u{ad}']) || text.layout.inline_boxes().len() > 0 { continue }
        // Every piece that a line may end after, how wide it is, and how wide without the space at its end.
        let mut apart = text.layout.clone();
        apart.break_all_lines(Some(0.0));
        if apart.lines().any(|l| l.break_reason() == parley::BreakReason::Emergency) { continue }
        let pieces: Vec<(f32, f32)> = apart.lines().map(|l| { let m = l.metrics(); (m.advance, m.advance - m.hanging_advance) }).collect();
        let long = |from: usize, to: usize| pieces[from..to - 1].iter().map(|p| p.0).sum::<f32>() + pieces[to - 1].1;
        // What each line holds when it takes all it can.
        let mut ends = vec![];
        let mut from = 0;
        for to in 1..=pieces.len() { if to == pieces.len() || long(from, to + 1) > room { ends.push(to); from = to; } }
        if ends.len() != count || pieces.iter().any(|p| p.1 > room) { continue }
        let last = if count > 1 { ends[count - 2] } else { 0 };
        let mut first = 0;
        if !balance {
            if pieces.len() - last > 1 || long(last, pieces.len()) >= room / 3.0 { continue }
            if count > 4 { first = count - 4; }
        }
        let start = if first > 0 { ends[first - 1] } else { 0 };
        // The best way to come to each piece's end in one line, then in two, and so on.
        let mut best = vec![vec![(f64::MAX, 0usize); pieces.len() + 1]; count - first + 1];
        best[0][start] = (0.0, start);
        for line in 1..=count - first {
            for to in start + 1..=pieces.len() {
                for from in (start..to).rev() {
                    let wide = long(from, to);
                    if wide > room && from + 1 < to { break }
                    if best[line - 1][from].0 == f64::MAX { continue }
                    let short = (room - wide) as f64;
                    let widest = balance && pieces.len() <= 3;
                    let alone = to == pieces.len() && to - from == 1 && if balance { pieces.len() > 3 } else { wide < room / 3.0 };
                    let cost = if balance || to < pieces.len() { short * short } else { 0.0 } + if alone { 1e9 } else { 0.0 };
                    let sum = if widest { best[line - 1][from].0.max(wide as f64) } else { best[line - 1][from].0 + cost };
                    if sum < best[line][to].0 { best[line][to] = (sum, from); }
                }
            }
        }
        let mut at = pieces.len();
        if best[count - first][at].0 == f64::MAX { continue }
        for line in (1..=count - first).rev() { ends[first + line - 1] = at; at = best[line][at].1; }
        let mut wide = vec![];
        let mut from = 0;
        for to in ends { wide.push(long(from, to) + 0.1); from = to; }
        // How much of what a line leaves free is before it.
        let before = match (text.layout.alignment(), text.layout.is_rtl()) {
            (Some(parley::Alignment::Justify), _) => continue,
            (Some(parley::Alignment::Center), _) => 0.5,
            (Some(parley::Alignment::Right), _) | (Some(parley::Alignment::End), false) | (None | Some(parley::Alignment::Start), true) => 1.0,
            _ => 0.0,
        };
        let mut lines = text.layout.break_lines();
        lines.state_mut().set_layout_max_advance(room);
        for wide in wide {
            lines.state_mut().set_line_x((room - wide).max(0.0) * before);
            lines.state_mut().set_line_max_advance(wide);
            if lines.break_next().is_none() { break }
        }
        if !lines.is_done() { lines.state_mut().set_line_x(0.0); lines.break_remaining(room); }
    }
}

/// The same for a text with something else in it, by the room it gets.
pub fn from_lines(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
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
        // Where there is nothing but text, its lines are only broken elsewhere: see `even`.
        if !(balance && count <= 6 || pretty) || text.text.contains('\n') || text.layout.inline_boxes().len() == 0 {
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
