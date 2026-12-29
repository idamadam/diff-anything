mod cli;
mod dom;
mod inline;
mod notes;
mod say;
mod script;

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request};

/// Why nothing was drawn: 1 when the input is wrong, 2 when it could not run.
#[derive(Debug)]
pub struct Failure { pub code: i32, pub says: String }
pub fn wrong(says: impl Into<String>) -> Failure { Failure { code: 1, says: says.into() } }
impl From<String> for Failure { fn from(says: String) -> Self { Failure { code: 2, says } } }

const TEMPLATE: &str = include_str!("../../skills/diff-anything/compare-template.html");
/// Names a file as this program's own, so it never writes over somebody else's.
const MARK: &str = "diff-anything";

/// What a page may load: what is written in it, and nothing else. Local files are put in before it gets here.
struct Inside;
impl NetProvider for Inside {
    fn fetch(&self, _page: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url.to_string();
        let read = data_url::DataUrl::process(&url).ok().and_then(|d| d.decode_to_vec().ok());
        match read {
            Some((bytes, _)) => handler.bytes(url, Bytes::from(bytes)),
            None => handler.error(url, "not loaded".into()),
        }
    }
}

fn save(path: &Path, (width, height, pixels): (u32, u32, Vec<u8>)) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("The picture could not be saved to {}: {e}", path.display()))?;
    let mut out = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    out.set_color(png::ColorType::Rgba);
    out.set_depth(png::BitDepth::Eight);
    out.set_compression(png::Compression::Fast);
    out.write_header().and_then(|mut w| w.write_image_data(&pixels)).map_err(|e| e.to_string())
}

/// What screenshot.sh does with a page that is already made: its result, and its picture.
fn draw(html: &str, png: Option<&Path>) -> Result<String, String> {
    let at = |mark: &str| html.split_once(mark).map(|(_, rest)| rest);
    let width: u32 = at("id=\"diff-anything-settings\"").and_then(|r| r.split_once("\"width\":")).and_then(|(_, r)| r.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(640);
    let pages = dom::Pages::new(html, std::sync::Arc::new(Inside), width * 2 + 268 + 120, 900);
    let page = script::Page::open(pages)?;
    let read = |name: &str| page.ask(&format!("document.documentElement.getAttribute('data-diff-anything{name}')"));
    let result = page.ask("(document.getElementById('diff-anything-result') || {}).textContent || null")?.unwrap_or_default();
    match read("")?.as_deref() {
        Some("ready") => {}
        Some("failed") => return Err(format!("The page could not compare: {result}")),
        Some("empty") => return Err("The page's two slots are still empty: put the before and the after HTML in them first.".into()),
        _ => return Err("The page did not finish comparing.".into()),
    }
    if let Some(missing) = read("-missing")? {
        return Err(format!("The notes file names changes that are not in this comparison: {missing}. Read the numbers from a --json run of these same two files."));
    }
    if let Some(path) = png {
        let size = read("-page")?.unwrap_or_default();
        let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("The page did not say how big it is.")?;
        let picture = page.pages.borrow_mut().picture(w, h);
        save(path, picture)?;
    }
    Ok(result)
}

/// The result as the page wrote it, with where the picture and the page went.
fn with_places(result: &str, picture: Option<&Path>, page: Option<&Path>) -> String {
    let mut out = result.trim_end().strip_suffix('}').unwrap_or(result).to_string();
    let mut add = |key: &str, value: String| out += &format!("  ,\"{key}\": {}\n", Value::from(value));
    if let Some(picture) = picture { add("picture", picture.display().to_string()); }
    add("engine", "blitz".into());
    if let Some(page) = page { add("pageFile", page.display().to_string()); }
    out + "}\n"
}

/// The two inputs as the page takes them, and the options that go with them.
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
        Ok(Pair { before: read(before)?, after: read(after)?, look: look.clone(), theme })
    }

    /// Tells the same inputs from changed ones. FNV-1a, so that it is the same in every build.
    fn print(&self) -> String {
        let hash = self.before.bytes().chain([0]).chain(self.after.bytes()).fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        format!("{hash:016x}")
    }

    /// The compare page, as compare.sh makes it.
    fn page(&self, notes: &Value) -> String {
        let look = &self.look;
        let by_group = notes::by_group(notes);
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
                // The page's own script comes next, with the engine loaded before it.
                "<script>" if by_group => { out += BY_GROUP; out += "<script>\n"; }
                _ => { out += line; out.push('\n'); }
            }
        }
        out
    }

    /// What the page measures, before anything is said about it.
    fn measure(&self) -> Result<Value, Failure> { data(&draw(&self.page(&Value::Null), None)?) }
}

fn data(result: &str) -> Result<Value, Failure> { serde_json::from_str(result).map_err(|e| format!("The page's result could not be read: {e}").into()) }

/// The engine's own notes name single changes. These name whole groups, so what is said takes the
/// values of its groups and nothing else, and every other group stays exactly as it was measured.
const BY_GROUP: &str = r#"<script>
DiffAnything.notes = (result, written) => {
  const measured = result.notes, taken = new Set(), out = [];
  for (const item of written.notes) {
    const groups = item.groups.map((at) => measured[at]);
    if (item.closeUp !== undefined && !["title", "say", "ask", "values", "hide"].some((key) => item[key] !== undefined)) {
      result.closeUps = (result.closeUps || []).concat({ changes: item.changes, show: item.closeUp });
      continue;
    }
    for (const at of item.groups) taken.add(at);
    if (item.hide) continue;
    const rows = [], titles = new Set(groups.map((group) => group.title)), kinds = new Set(groups.map((group) => group.kind));
    for (const group of groups) for (const row of group.rows) {
      const named = row.property ? row : { ...row, property: group.title };
      if (!rows.some((other) => JSON.stringify(other) === JSON.stringify(named))) rows.push(named);
    }
    const say = [item.say, item.ask].filter(Boolean).join(" ");
    out.push({ ...(groups.length === 1 && item.title === undefined ? groups[0] : {}),
      kind: kinds.size === 1 ? groups[0].kind : "changed",
      title: item.title !== undefined ? String(item.title) : titles.size === 1 ? groups[0].title : "",
      ...(say ? { say } : {}), ...(item.values === false && rows.length ? { unshown: rows.length } : {}),
      rows: item.values === false ? [] : groups.length === 1 && item.title === undefined ? groups[0].rows : rows,
      changes: item.changes, written: true, ...(item.closeUp !== undefined ? { closeUp: item.closeUp } : {}) });
  }
  return out.concat(written.rest === "hide" ? [] : measured.filter((group, at) => !taken.has(at)));
};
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
fn beside(picture: &Path) -> PathBuf { picture.with_extension("json") }

fn keep(picture: &Path, state: &Value) -> Result<(), Failure> {
    std::fs::write(beside(picture), format!("{state:#}\n")).map_err(|e| format!("{} could not be saved: {e}", beside(picture).display()).into())
}

fn words(notes: &str) -> Result<String, Failure> {
    if notes != "-" { return std::fs::read_to_string(notes).map_err(|e| wrong(if Path::new(notes).is_file() { format!("{notes} could not be read: {e}") } else { format!("No such file: {notes}") })); }
    if std::io::stdin().is_terminal() { return Err(wrong("Your words come from stdin or --notes file, and there are none. See diff-anything --help")); }
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| wrong(format!("Your words could not be read: {e}")))?;
    Ok(text)
}

/// Pictures instead of pages: photos, screenshots. Another part supplies this.
fn pictures(_before: &Path, _after: &Path, _look: &cli::Look, _picture: &Path, _json: bool) -> Result<String, Failure> {
    Err("Comparing two pictures is not built yet. Two HTML files work.".to_string().into())
}

fn is_picture(file: &Path) -> bool {
    file.extension().is_some_and(|e| ["png", "jpg", "jpeg", "webp", "gif", "avif", "bmp"].contains(&e.to_string_lossy().to_ascii_lowercase().as_str()))
}

fn run(args: &[String]) -> Result<String, Failure> {
    match cli::read(args)? {
        cli::Ask::Help => Ok(cli::HELP.into()),
        cli::Ask::Render { page, png } => {
            let html = std::fs::read_to_string(&page).map_err(|e| wrong(format!("{} could not be read: {e}", page.display())))?;
            Ok(with_places(&draw(&html, png.as_deref())?, png.as_deref(), Some(&page)))
        }
        cli::Ask::Compare { before, after, look, picture, page, notes, json } => {
            match (is_picture(&before), is_picture(&after)) {
                (true, true) => return pictures(&before, &after, &look, &picture, json),
                (false, false) => {}
                _ => return Err(wrong("One of these is a picture and the other is a page. Give two of a kind.")),
            }
            if beside(&picture).exists() && !std::fs::read_to_string(beside(&picture)).is_ok_and(|t| serde_json::from_str::<Value>(&t).is_ok_and(|v| v[MARK].is_string())) {
                return Err(wrong(format!("{} is something else, and would be written over. Choose another --out.", beside(&picture).display())));
            }
            let pair = Pair::open(&before, &after, &look)?;
            // Letters and numbers are read against what was measured, so that is known before the notes are.
            let said = match notes {
                Some(from) => { let text = words(&from)?; let measured = pair.measure()?; Some((notes::read(&text, &measured).map_err(wrong)?, measured)) }
                None => None,
            };
            let html = pair.page(said.as_ref().map_or(&Value::Null, |s| &s.0));
            if let Some(page) = &page { std::fs::write(page, &html).map_err(|e| format!("{} could not be saved: {e}", page.display()))?; }
            let result = draw(&html, Some(&picture))?;
            let shown = data(&result)?;
            let (notes, measured) = said.unwrap_or_else(|| (Value::Null, shown.clone()));
            let state = json!({ MARK: env!("CARGO_PKG_VERSION"), "before": before, "after": after, "inputs": pair.print(),
                "options": { "width": look.width, "labels": [look.labels.0, look.labels.1], "fit": look.fit, "layout": look.layout, "bands": look.bands, "closeUps": look.close_ups, "theme": look.theme },
                "notes": notes, "data": measured });
            keep(&picture, &state)?;
            Ok(if json { with_places(&result, Some(&picture), page.as_deref()) }
                else if notes.is_null() { say::found(&shown, &picture.display().to_string()) }
                else { say::drawn(&shown, &measured, &notes, &picture.display().to_string()) })
        }
        cli::Ask::Annotate { picture, notes, json } => {
            let file = beside(&picture);
            let mut state: Value = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(|s: &Value| s[MARK].is_string())
                .ok_or_else(|| wrong(format!("There is no {} from an earlier run, so there is nothing to add words to. Draw it first:\ndiff-anything before.html after.html --out {}", file.display(), picture.display())))?;
            let text = |v: &Value| v.as_str().unwrap_or("").to_string();
            let options = &state["options"];
            let look = cli::Look {
                width: options["width"].as_u64().unwrap_or(640) as u32,
                labels: (text(&options["labels"][0]), text(&options["labels"][1])),
                fit: options["fit"].as_u64().map(|n| n as u32),
                layout: text(&options["layout"]), bands: options["bands"] == true, close_ups: text(&options["closeUps"]),
                theme: options["theme"].as_str().map(PathBuf::from),
            };
            let (before, after) = (text(&state["before"]), text(&state["after"]));
            let said = notes::read(&words(notes.as_deref().unwrap_or("-"))?, &state["data"]).map_err(wrong)?;
            let pair = Pair::open(Path::new(&before), Path::new(&after), &look)?;
            if state["inputs"] != pair.print() {
                return Err(wrong(format!("The files have changed since this was drawn, so the letters may mean something else now. Draw it again:\ndiff-anything {before} {after} --width {} --out {}", look.width, picture.display())));
            }
            let result = draw(&pair.page(&said), Some(&picture))?;
            state["notes"] = said;
            keep(&picture, &state)?;
            Ok(if json { with_places(&result, Some(&picture), None) } else { say::drawn(&data(&result)?, &state["data"], &state["notes"], &picture.display().to_string()) })
        }
    }
}

fn main() {
    // A fault in here is not something wrong with the input.
    std::panic::set_hook(Box::new(|fault| { eprintln!("diff-anything stopped on a fault of its own: {fault}"); std::process::exit(2) }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Deep pages are walked by recursion, in the layout and in the script.
    let work = std::thread::Builder::new().stack_size(256 << 20).spawn(move || run(&args)).expect("a thread").join().expect("an answer");
    match work {
        Ok(out) => { use std::io::Write; let _ = std::io::stdout().write_all(out.as_bytes()); }
        Err(failure) => { eprintln!("{}", failure.says); std::process::exit(failure.code) }
    }
}
