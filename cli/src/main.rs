mod boxes;
mod cli;
mod containers;
mod controls;
mod counting;
mod dom;
mod drawing;
mod fit;
mod fonts;
mod grids;
mod guest;
mod inline;
mod ink;
mod letters;
mod marked;
mod marks;
mod missing;
mod pages;
mod picture;
mod pictures;
mod rank;
mod reader;
mod reads;
mod ready;
mod ruby;
mod script;
mod shadow;
mod shot;
mod steps;
mod strips;
mod times;
mod tiles;
mod turns;
mod beside;
mod web;
mod words;

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// Why nothing was drawn: 1 when the input is wrong, 2 when it could not run.
#[derive(Debug)]
pub struct Failure { pub code: i32, pub says: String }
pub fn wrong(says: impl Into<String>) -> Failure { Failure { code: 1, says: says.into() } }
impl From<String> for Failure { fn from(says: String) -> Self { Failure { code: 2, says } } }

const TEMPLATE: &str = include_str!("../../skills/diff-anything/compare-template.html");
/// When a line goes all the way to the thing it is about, over whatever is between: "never", "annotated" (on a picture
/// that somebody wrote on) or "always". Where it does not, it stops at the picture's edge, as the skill's own page has it.
const REACH: &str = "annotated";
const REACHES: &str = include_str!("reach.js");
/// A line that goes on over the picture, and what stands in the page for it.
fn reach(annotated: bool) -> String {
    let on = REACH == "always" || (REACH == "annotated" && annotated);
    if on { format!("<style>\n  path.reached {{ stroke: var(--dot) !important; }} path.reached[data-check] {{ stroke: var(--check) !important; }} circle.reached {{ stroke: var(--paper); stroke-width: 1.5px; }}\n</style>\n<script>\n{REACHES}</script>\n") } else { String::new() }
}
/// Names a file as this program's own, so it never writes over somebody else's.
const MARK: &str = "diff-anything";

/// What screenshot.sh does with a page that is already made: its result, and its picture.
fn draw(html: &str, png: Option<&Path>) -> Result<String, String> {
    shot::shot(html, shot::width_of(html), png.map(|p| p.to_string_lossy()).as_deref())
}

/// The result as the page wrote it, with where the picture and the page went.
fn with_places(result: &str, picture: Option<&Path>, page: Option<&Path>) -> String {
    let mut out = result.trim_end().strip_suffix('}').unwrap_or(result).to_string();
    let mut add = |key: &str, value: String| out += &format!("  ,\"{key}\": {}\n", Value::from(value));
    if let Some(picture) = picture { add("picture", picture.display().to_string()); }
    add("engine", "diff-anything".into());
    if let Some(page) = page { add("pageFile", page.display().to_string()); }
    out + "}\n"
}

/// `probe page.html script.js width`: what a script says about a page, for comparing the layout with a browser's.
fn probe(args: &[String]) -> Result<String, String> {
    let read = |at: usize| args.get(at).ok_or("Usage: probe page.html script.js width [picture.png] [height]".to_string()).and_then(|path| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}")));
    let width = args.get(2).and_then(|w| w.parse().ok()).unwrap_or(640);
    let height = args.get(4).and_then(|h| h.parse().ok()).unwrap_or(900);
    let (pages, engine) = dom::Pages::new(&read(0)?, std::sync::Arc::new(shot::Inside), width, height, script::Engine::new);
    let page = script::Page::open(pages, engine?)?;
    let answer = page.ask(&read(1)?)?.unwrap_or_default();
    if let Some(png) = args.get(3).filter(|p| !p.is_empty()) { let picture = page.pages.borrow_mut().picture(width, height); shot::save(png, &picture)?; }
    Ok(answer)
}

/// The folder a file is in.
fn folder(file: &Path) -> &Path { file.parent().filter(|at| !at.as_os_str().is_empty()).unwrap_or(Path::new(".")) }

/// The two inputs as the page takes them, and the options that go with them.
#[derive(Clone)]
struct Pair { before: String, after: String, look: cli::Look, theme: Value }

impl Pair {
    fn open(before: &Path, after: &Path, look: &cli::Look) -> Result<Pair, Failure> {
        let read = |file: &Path| -> Result<String, Failure> {
            let (html, missing) = inline::inline(file).map_err(|e| wrong(format!("{} could not be read: {e}", file.display())))?;
            for link in missing { eprintln!("Not found, so not shown: {link}"); }
            if html.trim().is_empty() { return Err(wrong(format!("{} is empty.", file.display()))); }
            Ok(html)
        };
        let theme = match &look.theme {
            None => Value::Null,
            Some(file) => std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).map_err(|e| wrong(format!("{} is not a theme: {e}. --theme none leaves it out.", file.display())))?,
        };
        let (folders, before, mut after) = ([folder(before), folder(after)], read(before)?, read(after)?);
        // Only a file beside them was changed. A space that shows nowhere tells the two pages apart.
        if before == after && folders[0] != folders[1] && let Some(at) = after.to_ascii_lowercase().find("<script ") { after.insert(at + 7, ' '); }
        beside::note(folders[0], &before);
        beside::note(folders[1], &after);
        fonts::begin();
        Ok(Pair { before, after, look: look.clone(), theme })
    }

    /// Tells the same inputs from changed ones. FNV-1a, so that it is the same in every build.
    fn print(&self) -> String {
        let hash = self.before.bytes().chain([0]).chain(self.after.bytes()).fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        format!("{hash:016x}")
    }

    /// The compare page, as compare.sh makes it. With `room`, long values in the callouts wrap.
    /// `as_it_was`: with nothing of ours that shows.
    fn page(&self, notes: &Value, room: bool, as_it_was: bool) -> String {
        let look = &self.look;
        let all = notes["notes"].as_array().map(Vec::as_slice).unwrap_or_default();
        let checks = all.iter().any(|n| n["check"] == true);
        let settings = json!({ "width": look.width, "labels": [look.labels.0, look.labels.1], "fit": look.fit, "layout": look.layout, "bands": look.bands, "closeUps": look.close_ups, "theme": self.theme, "notes": notes });
        let settings = serde_json::to_string_pretty(&settings).unwrap_or_default().replace("</", "<\\/");
        let mut out = String::with_capacity(TEMPLATE.len() + self.before.len() + self.after.len() + settings.len());
        let mut lines = TEMPLATE.lines();
        while let Some(line) = lines.next() {
            match line {
                "PASTE THE BEFORE HTML HERE" => slot(&mut out, &self.before),
                "PASTE THE AFTER HTML HERE" => slot(&mut out, &self.after),
                "<script type=\"application/json\" id=\"diff-anything-settings\">" => {
                    out += &format!("{line}\n{settings}\n</script>\n");
                    lines.by_ref().find(|l| *l == "</script>");
                }
                "</head>" => {
                    if checks { out += CHECKS; }
                    if room { out += ROOM; }
                    out += &reach(!notes.is_null() && !as_it_was);
                    out += "</head>\n";
                }
                // The page's own script comes next, with the engine loaded before it.
                "<script>" if checks || notes["once"].is_array() || all.iter().any(|n| n["groups"].is_array()) => { out += NOTES; out += "<script>\n"; }
                _ => {
                    match marked::MARKED.iter().find(|(own, _)| line.contains(own)) { Some((own, ours)) => out += &line.replace(own, ours), None => out += line }
                    out.push('\n');
                }
            }
        }
        out
    }

    /// Draws it: the result, the page, and what Words says of it. Without `groups` that is everything the list needs.
    /// Where callouts run into each other it is drawn again with room for them, unless it is asked for `as_it_was`. Where the
    /// line of somebody's own note stops short, the notes are tried beside the piece, if it stays big enough to read there.
    fn draw(&self, notes: &Value, picture: Option<&Path>, groups: Option<&Value>, as_it_was: bool) -> Result<Drawn, Failure> {
        let short = |seen: &Value| seen["short"].as_u64().unwrap_or(0);
        if as_it_was || groups.is_none() || REACH == "never" || self.look.layout != "auto" || self.look.fit.is_some() || self.look.width > WIDE { return self.draw_as(notes, picture, groups, as_it_was, |_, _| true); }
        // Of two that are tried, only the one that is kept has its picture taken: the first waits for how the other comes out.
        let other: Arc<Mutex<Option<Result<Drawn, Failure>>>> = Arc::default();
        let (found, pair, notes_too, picture_too, groups_too) = (other.clone(), self.clone(), notes.clone(), picture.map(Path::to_path_buf), groups.cloned());
        let own = self.draw_as(notes, picture, groups, false, move |_, seen| {
            let least = short(seen);
            if least == 0 { return true }
            let beside = Pair { look: cli::Look { layout: "side".into(), fit: Some(WIDEST), ..pair.look.clone() }, ..pair.clone() };
            let better = move |result: &str, seen: &Value| {
                let big = data(result).ok().is_some_and(|data| data["scale"].as_f64().is_some_and(|s| s >= 0.45));
                big && short(seen) < least && seen["clash"].as_array().is_none_or(Vec::is_empty)
            };
            let drawn = beside.draw_as(&notes_too, picture_too.as_deref(), groups_too.as_ref(), false, better);
            let keeps = drawn.as_ref().is_ok_and(|(result, _, seen)| !better(result, seen));
            *found.lock().unwrap_or_else(|broken| broken.into_inner()) = if keeps { None } else { Some(drawn) };
            keeps
        })?;
        let other = other.lock().unwrap_or_else(|broken| broken.into_inner()).take();
        other.unwrap_or(Ok(own))
    }

    /// `keep` says whether what came out is the one to take a picture of.
    fn draw_as(&self, notes: &Value, picture: Option<&Path>, groups: Option<&Value>, as_it_was: bool, keep: impl Fn(&str, &Value) -> bool + Send + Sync + 'static) -> Result<Drawn, Failure> {
        let asks = words::asking(&match groups {
            Some(groups) => format!("Words.laid({groups})"),
            None => "((look) => ({ ...look, ...Words.laid(look.groups) }))(Words.look(window.diffAnythingResult))".into(),
        });
        let png = picture.map(|p| p.to_string_lossy());
        let (mut room, wrote, keep) = (as_it_was, groups.is_some(), Arc::new(keep));
        // A picture nobody wrote on stays as it is unless something can't be read.
        let fine = move |seen: &Value| seen["clash"].as_array().is_none_or(Vec::is_empty) && (!wrote || seen["runs"] != true);
        loop {
            let (html, keep) = (self.page(notes, room && !as_it_was, as_it_was), keep.clone());
            let (result, seen) = shot::look(&html, self.look.width, png.as_deref(), Some(&asks), move |result, seen| serde_json::from_str(seen).is_ok_and(|seen| (room || fine(&seen)) && keep(result, &seen)))?;
            let seen: Value = serde_json::from_str(&seen).map_err(|e| format!("The page could not be read: {e}"))?;
            if room || fine(&seen) { return Ok((result, html, seen)); }
            room = true;
        }
    }
}

/// The result, the page, and what Words says of it.
type Drawn = (String, String, Value);

/// How wide a piece the page puts notes beside at most, and how wide a picture it makes for that.
const WIDE: u32 = 1000;
const WIDEST: u32 = 1240;

fn data(result: &str) -> Result<Value, Failure> { serde_json::from_str(result).map_err(|e| format!("The page's result could not be read: {e}").into()) }

/// A check stands out before anything is read: a tint of its own round it, a question mark, and its line in the same colour.
const CHECKS: &str = r#"<style>
  :root { --check: #b45309; --check-tint: #fff4e0; --check-edge: #f3d3a2; --check-paper: #fff; }
  :root[data-dark] { --check: #fbbf24; --check-tint: rgba(251, 191, 36, .14); --check-edge: rgba(251, 191, 36, .42); --check-paper: #1c1500; }
  .note-box[data-check] { z-index: 0; }
  .plain-list .note-box[data-check] { position: relative; }
  .note-box[data-check]::before { content: ""; position: absolute; z-index: -1; inset: -6px -7px -6px -8px; border-radius: min(8px, var(--radius)); background: var(--check-tint); box-shadow: inset 0 0 0 1px var(--check-edge); }
  .note-box[data-check] .note-title::before { content: "?"; display: inline-block; width: 16px; height: 16px; margin-right: 6px; border-radius: 50%; background: var(--check); color: var(--check-paper); font: 700 11.5px/16px var(--sans); text-align: center; vertical-align: top; margin-top: 1.5px; }
  .leaders path[data-check] { stroke: var(--check); }
  .leaders circle[data-check] { fill: var(--check); }
</style>
"#;

/// Callouts whose values run on past their own edge, into the next: here those wrap.
const ROOM: &str = r#"<style>
  .note-box.callout .note-rows .note-row, .note-box.callout .note-rows .note-row > .prop { min-width: 0; max-width: 100%; flex-shrink: 1; white-space: normal; }
  .note-box.callout .note-rows .note-row > .note-pair { flex: 0 1 auto; }
</style>
"#;

/// One element that two notes are about has each of its values in one of them: where its letter was named, or else the first.
/// The engine's own notes name single changes. These name whole groups, so what is said takes the
/// values of its groups and nothing else, and every other group stays exactly as it was measured.
const NOTES: &str = r#"<script>
{ const own = DiffAnything.notes, words = ["title", "say", "ask", "properties", "values", "check", "hide"], silent = (item) => item.closeUp !== undefined && !words.some((key) => item[key] !== undefined);
const once = (out, lettered, result) => {
  const by = new Map(result.changes.map((change) => [change.n, change])), taken = new Set(), notes = out.filter((note) => note.written);
  const cells = (note, row) => note.changes.filter((n) => row.text || row.before === undefined || (by.get(n).details || []).some((one) => one.property === row.property && one.before === row.before && one.after === row.after)).map((n) => [n, row.text ? "Text" : row.property, row.before, row.after].join("|"));
  for (const first of [true, false]) notes.forEach((note, at) => {
    if (Boolean(lettered[at]) !== first) return;
    note.rows = note.rows.filter((row) => { const own = cells(note, row), left = own.filter((cell) => !taken.has(cell)); own.forEach((cell) => taken.add(cell)); return left.length || !own.length; });
  });
};
// Two notes about things that changed alike: the values are in the first that has words of its own to go with them.
const alike = (notes) => { const seen = new Set(); for (const note of notes) note.rows = note.rows.filter((row) => { if (row.text) return true; const key = JSON.stringify([row.property || note.title, row.side, row.before, row.after]), again = seen.has(key); seen.add(key); return !again || !(note.title || note.say); }); };
DiffAnything.notes = (result, written, options) => {
  const known = new Set(result.changes.map((change) => change.n)), items = written ? written.notes || [] : [];
  if (!items.every((item) => item.groups)) {
    const out = own(result, written, options), said = items.filter((item) => !silent(item) && (item.changes || []).some((n) => known.has(Number(n))));
    out.filter((note) => note.written).forEach((note, at) => { if (said[at] && said[at].check) note.check = true; });
    if (written.once) { once(out, said.map((item) => written.once.includes(items.indexOf(item))), result); alike(out.filter((note) => note.written)); }
    return out;
  }
  const measured = result.notes, taken = new Set(), out = [];
  for (const item of items) {
    // Only a choice of close-up, in no words: the group keeps the annotation it was measured to have.
    if (silent(item)) { for (const at of item.groups) measured[at].closeUp = item.closeUp; continue; }
    const groups = item.groups.map((at) => measured[at]), rows = [], titles = new Set(groups.map((group) => group.title)), kinds = new Set(groups.map((group) => group.kind));
    // Said about twice, its values are given once.
    for (const at of item.groups) if (!taken.has(at)) for (const row of measured[at].rows) {
      const named = row.property || (groups.length === 1 && item.title === undefined) ? row : { ...row, property: measured[at].title };
      if (!rows.some((other) => JSON.stringify(other) === JSON.stringify(named))) rows.push(named);
    }
    for (const at of item.groups) taken.add(at);
    if (item.hide) continue;
    const say = [item.say, item.ask].filter(Boolean).join(" ");
    out.push({ ...(groups.length === 1 && item.title === undefined ? groups[0] : {}),
      kind: kinds.size === 1 ? groups[0].kind : "changed",
      title: item.title !== undefined ? String(item.title) : titles.size === 1 ? groups[0].title : "",
      ...(say ? { say } : {}), ...(item.values === false && rows.length ? { unshown: rows.length } : {}), rows: item.values === false ? [] : rows,
      changes: item.changes, written: true, ...(item.check ? { check: true } : {}), ...(item.closeUp !== undefined ? { closeUp: item.closeUp } : {}) });
  }
  if (written.once) alike(out);
  return out.concat(written.rest === "hide" ? [] : measured.filter((group, at) => !taken.has(at)));
}; }
</script>
"#;

/// A slot is a <script> element, so the one thing that must not appear in it is a closing script tag.
fn slot(out: &mut String, html: &str) {
    let low = html.to_ascii_lowercase();
    let mut from = 0;
    for (at, _) in low.match_indices("</script") { out.push_str(&html[from..at]); out.push_str("<\\/"); from = at + 2; }
    out.push_str(&html[from..]);
    out.push('\n');
}

/// Where what is needed to draw it again is kept: beside the picture.
fn beside(picture: &Path) -> PathBuf { picture.with_extension("state.json") }

/// Whether what goes beside a picture would be written over something of somebody else's.
fn free(picture: &Path) -> Result<(), Failure> {
    let own = beside(picture);
    if own.exists() && !std::fs::read_to_string(&own).is_ok_and(|t| serde_json::from_str::<Value>(&t).is_ok_and(|v| v[MARK].is_string())) {
        return Err(wrong(format!("{} is something else, and would be written over. Choose another --out.", own.display())));
    }
    // A small copy that this program made has the saved state beside it.
    let small = shot::small_name(picture);
    if !own.exists() && small.exists() && shot::SMALL.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(wrong(format!("{} is something else, and would be written over. Choose another --out.", small.display())));
    }
    Ok(())
}

/// A picture somebody copied to another name: what it was drawn from is beside the one it is a copy of.
fn copied(picture: &Path) -> Option<PathBuf> {
    let own = std::fs::read(picture).ok()?;
    std::fs::read_dir(picture.parent()?).ok()?.flatten().map(|one| one.path()).find(|state| {
        let other = state.to_str().and_then(|name| name.strip_suffix(".state.json")).map(|name| PathBuf::from(format!("{name}.png")));
        other.is_some_and(|other| std::fs::metadata(&other).is_ok_and(|file| file.len() == own.len() as u64) && std::fs::read(&other).is_ok_and(|bytes| bytes == own))
    })
}

fn keep(picture: &Path, state: &Value) -> Result<(), Failure> {
    std::fs::write(beside(picture), format!("{state}\n")).map_err(|e| format!("{} could not be saved: {e}", beside(picture).display()).into())
}

fn heard(notes: &str) -> Result<String, Failure> {
    if notes != "-" { return std::fs::read_to_string(notes).map_err(|e| wrong(if Path::new(notes).is_file() { format!("{notes} could not be read: {e}") } else { format!("No such file: {notes}") })); }
    if std::io::stdin().is_terminal() { return Ok(String::new()); }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| wrong(format!("Your words could not be read: {e}")))?;
    Ok(text)
}

fn write(page: Option<&Path>, html: &str) -> Result<(), Failure> {
    let Some(page) = page else { return Ok(()) };
    std::fs::write(page, html).map_err(|e| format!("{} could not be saved: {e}", page.display()).into())
}

fn is_picture(file: &Path) -> bool {
    file.extension().is_some_and(|e| ["png", "jpg", "jpeg", "webp", "gif", "avif", "bmp"].contains(&e.to_string_lossy().to_ascii_lowercase().as_str()))
}

fn options(look: &cli::Look) -> Value {
    json!({ "width": look.width, "labels": [look.labels.0, look.labels.1], "fit": look.fit, "layout": look.layout, "bands": look.bands, "closeUps": look.close_ups, "theme": look.theme, "scale": look.scale })
}

fn look_from(options: &Value) -> cli::Look {
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    cli::Look {
        width: options["width"].as_u64().unwrap_or(640) as u32, labels: (text(&options["labels"][0]), text(&options["labels"][1])), fit: options["fit"].as_u64().map(|n| n as u32),
        layout: text(&options["layout"]), bands: options["bands"] == true, close_ups: text(&options["closeUps"]), theme: options["theme"].as_str().map(PathBuf::from), scale: options["scale"].as_str().map(String::from),
    }
}

/// Draws it with somebody's words, saves them, and says what the picture says now.
fn annotate(pair: &Pair, state: &mut Value, text: &str, picture: &Path, page: Option<&Path>, json: bool, again: bool) -> Result<String, Failure> {
    let said = words::read(text, state, json, again)?;
    let (result, seen) = if state["pictures"] == true { ("{}".into(), pictures::draw(pair, state, &said, picture, page)?) } else {
        let (result, html, seen) = pair.draw(&said["notes"], Some(picture), Some(&state["look"]["groups"]), json)?;
        write(page, &html)?;
        (result, seen)
    };
    // What it says is told against what it said before.
    let told = if json { with_places(&result, Some(picture), page) } else { words::say("drawn", &[state, &said, &seen, &json!(picture), &json!(shot::small_name(picture))])? };
    state["said"] = said["said"].clone();
    keep(picture, state)?;
    Ok(told)
}

fn run(args: &[String]) -> Result<String, Failure> {
    // What each says goes on a line of its own, as after the scripts of the same name.
    let line = |out: Result<String, String>| out.map(|o| o + "\n").map_err(wrong);
    let help = args.iter().any(|a| a == "--help" || a == "-h");
    match args.first().map(String::as_str) {
        // A compare page that is made already has its picture taken. Any other page is built first.
        Some("page") if !help => match pages::compare_page(&args[1..]) {
            Some(mut own) => { own.insert(0, "render".into()); return run(&own); }
            None => return line(pages::page_command(&args[1..])),
        },
        Some("start") if !help => return line(pages::start_command(&args[1..])),
        Some("read-pictures") if !help => return line(pages::read_command(&args[1..])),
        Some("probe") => return line(probe(&args[1..])),
        _ => {}
    }
    match cli::read(args)? {
        cli::Ask::Help(text) => Ok(text.into()),
        cli::Ask::Render { page, png } => {
            let html = std::fs::read_to_string(&page).map_err(|e| wrong(format!("{} could not be read: {e}", page.display())))?;
            beside::note(folder(&page), &html);
            Ok(with_places(&draw(&html, png.as_deref())?, png.as_deref(), Some(&page)))
        }
        cli::Ask::Compare { before, after, mut look, wide, picture, named, page, notes, json } => {
            shot::SMALL.store(!json, std::sync::atomic::Ordering::Relaxed);
            let pictures = match (is_picture(&before), is_picture(&after)) {
                (true, true) => true,
                (false, false) => false,
                _ => return Err(wrong("One of these is a picture and the other is a page. Give two of a kind.")),
            };
            free(&picture)?;
            let text = notes.map(|from| heard(&from)).transpose()?;
            let mut state = json!({ MARK: env!("CARGO_PKG_VERSION"), "before": before, "after": after });
            if pictures {
                let (pair, seen) = pictures::open(&before, &after, &look, &mut state)?;
                if let Some(text) = text { return annotate(&pair, &mut state, &text, &picture, page.as_deref(), json, false); }
                pictures::draw(&pair, &state, &Value::Null, &picture, page.as_deref())?;
                keep(&picture, &state)?;
                return if json { Ok(format!("{:#}\n", state["list"])) } else { words::say("found", &[&state["data"], &seen, &json!(picture), &json!(shot::small_name(&picture)), &json!(named)]) };
            }
            let mut pair = Pair::open(&before, &after, &look)?;
            // The scripts draw at 640 when no width is given, and their data is the same here.
            if !wide && !json && let Some(own) = words::width(&pair.after) { look.width = own.max(120); pair.look.width = look.width; }
            // Letters and numbers are read against what was measured, so that is known before the notes are.
            let (result, html, seen) = pair.draw(&Value::Null, text.is_none().then_some(&picture), None, json || text.is_some())?;
            for (key, value) in [("inputs", json!(pair.print())), ("options", options(&look)), ("data", data(&result)?), ("look", seen)] { state[key] = value; }
            if let Some(text) = text { return annotate(&pair, &mut state, &text, &picture, page.as_deref(), json, false); }
            write(page.as_deref(), &html)?;
            keep(&picture, &state)?;
            if json { return Ok(with_places(&result, Some(&picture), page.as_deref())); }
            words::say("found", &[&state["data"], &state["look"], &json!(picture), &json!(shot::small_name(&picture)), &json!(named)])
        }
        cli::Ask::Annotate { picture, out, page, notes, json, set } => {
            shot::SMALL.store(!json, std::sync::atomic::Ordering::Relaxed);
            // Named by its small copy, the picture itself is meant.
            let full = picture.to_str().and_then(|name| name.strip_suffix(".small.png")).map(|name| PathBuf::from(format!("{name}.png"))).filter(|full| !beside(&picture).exists() && beside(full).exists());
            let picture = full.unwrap_or(picture);
            let from = beside(&picture); let from = if from.exists() { from } else { copied(&picture).unwrap_or(from) };
            let mut state: Value = std::fs::read_to_string(from).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(|s: &Value| s[MARK].is_string())
                .ok_or_else(|| wrong(format!("{} was not drawn by diff-anything. First run:\n  diff-anything before.html after.html --out {}", picture.display(), picture.display())))?;
            let mut look = look_from(&state["options"]);
            let drawn = look.width; cli::dress(&mut look, &set)?;
            if look.width != drawn { return Err(wrong(format!("This was measured {drawn} wide. For another width run step 1 again, and annotate that:\n  diff-anything {} {} --width {} --out {}", state["before"].as_str().unwrap_or(""), state["after"].as_str().unwrap_or(""), look.width, picture.display()))); }
            let files = ["before", "after"].map(|side| PathBuf::from(state[side].as_str().unwrap_or("")));
            // Under another name: the one it was drawn from stays as it is.
            let picture = match out {
                Some(out) if out.file_stem().is_some_and(|name| name == "THE-FILE-YOU-WERE-ASKED-FOR") => return Err(wrong("THE-FILE-YOU-WERE-ASKED-FOR.png stands for a name. Put the name of the file you were asked for there, or leave --out off.")),
                Some(out) if files.contains(&out) => return Err(wrong("That would write over one of the two files. Choose another --out.")),
                Some(out) => { free(&out)?; out }
                None => picture,
            };
            let text = heard(notes.as_deref().unwrap_or("-"))?;
            let pair = if state["pictures"] == true { pictures::pair(&files[0], &files[1], &look)? } else { Pair::open(&files[0], &files[1], &look)? };
            if state["inputs"] != pair.print() {
                return Err(wrong(format!("The files have changed since this was drawn, so the letters may mean something else now. Draw it again:\n  diff-anything {} {} --width {} --out {}", files[0].display(), files[1].display(), look.width, picture.display())));
            }
            state["options"] = options(&look);
            annotate(&pair, &mut state, &text, &picture, page.as_deref(), json, !set.is_empty())
        }
    }
}

fn main() {
    // A fault in here is not something wrong with the input.
    std::panic::set_hook(Box::new(|fault| { eprintln!("diff-anything stopped on a fault of its own: {fault}"); std::process::exit(2) }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Deep pages are walked by recursion, in the layout and in the script.
    let work = std::thread::Builder::new().stack_size(256 << 20).spawn(move || run(&args)).expect("a thread").join().expect("an answer");
    times::say();
    match work {
        Ok(out) => { use std::io::Write; let _ = std::io::stdout().write_all(out.as_bytes()); }
        Err(failure) => { eprintln!("{}", failure.says); std::process::exit(failure.code) }
    }
}

#[cfg(test)]
mod tests {
    /// The page is the skill's own and can change: then what is put into it has to follow.
    #[test]
    fn what_is_put_in_the_page_has_its_place() {
        for (own, _) in super::marked::MARKED { assert!(super::TEMPLATE.contains(own), "{own}"); }
        assert!(include_str!("../../skills/diff-anything/kit.js").contains(super::pictures::MARKED.0));
        for (own, _) in super::pictures::LINES { assert!(include_str!("../../skills/diff-anything/kit.js").contains(own), "{own}"); }
        for line in ["</head>", "<script>"] { assert_eq!(super::TEMPLATE.lines().filter(|l| *l == line).count(), 1, "{line}"); }
    }

    /// Where the page scores its pairs otherwise, rank.js leaves it alone, and long pages are slow again.
    #[test]
    fn the_lines_that_are_scored_here_are_in_the_page() {
        let runtime = rquickjs::Runtime::new().unwrap();
        rquickjs::Context::full(&runtime).unwrap().with(|c| {
            c.globals().set("page", super::TEMPLATE).unwrap();
            c.eval::<(), _>("globalThis.$ = { boxesNear: {} }").unwrap();
            c.eval::<(), _>(include_str!("rank.js")).unwrap();
            let put = "((text) => ['$all = G$rank(left', '$all ? G$two($all, $at, unmatchedC', '$back ? G$two', 'G$near(painted(', 'G$inside(record.id', 'G$twin(own, alike', 'G$byId(recorded', 'G$byId(reference', 'G$kept(cell.parentElement', 'G$matched(reference', 'G$writing(authored', 'G$kept(own, \\'words\\'', 'G$kept(own, \\'alike\\', ', 'G$kept(element, \\'inside', 'G$over(leaves'].every((one) => text.includes(one)))($quick(page))";
            assert!(c.eval::<bool, _>(put).unwrap());
        });
    }
}
