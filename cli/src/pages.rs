//! Pages somebody lays out from the parts, a page to start from, and reading two screenshots: page.sh, start.sh and
//! read-pictures.sh of ../skills/diff-anything/scripts, with the same options, files and answers.
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{inline, shot};

const KIT: &str = include_str!("../../skills/diff-anything/kit.js");
const READER: &str = include_str!("../../skills/diff-anything/read-pictures.js");
/// What somebody types to draw a page again.
const AGAIN: &str = "diff-anything page";

/// A look of the project's own: the nearest diff-theme.json, none, or this one.
#[derive(Clone, Default)]
pub enum Theme { #[default] Nearest, None, File(String) }

#[derive(Default)]
pub struct PageOptions { pub out: Option<String>, pub png: Option<String>, pub json: bool, pub theme: Theme, pub start: bool }

pub struct StartOptions { pub out: String, pub png: Option<String>, pub width: u32, pub scale: Option<String>, pub broke: bool, pub force: bool }
impl Default for StartOptions {
    fn default() -> Self { Self { out: "page.html".into(), png: None, width: 400, scale: None, broke: false, force: false } }
}

fn text(path: &Path) -> Result<String, String> {
    std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| format!("{}: {e}", path.display()))
}
fn put(path: &str, what: &str) -> Result<(), String> { std::fs::write(path, what).map_err(|e| format!("{path}: {e}")) }
fn folder_of(path: &str) -> PathBuf { inline::whole(path.as_ref()).parent().map(Path::to_path_buf).unwrap_or_else(|| "/".into()) }
fn kind_of(name: &str) -> Option<&'static str> {
    Some(match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "webp" => "image/webp", "gif" => "image/gif", "svg" => "image/svg+xml", _ => return None,
    })
}
/// The name without its ending, as a picture and not as a drawing.
fn is_picture(name: &str) -> bool { kind_of(name).is_some_and(|k| k != "image/svg+xml") }
fn picture(path: &Path, kind: &str) -> Result<String, String> {
    Ok(format!("data:{kind};base64,{}", inline::base64(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)))
}
/// HTML with its files in it, and what it links to that is not there said on the way.
fn filled(path: &Path) -> Result<String, String> {
    let (html, missing) = inline::inline(path).map_err(|e| format!("{}: {e}", path.display()))?;
    for link in missing { eprintln!("Not found, so not shown: {link}"); }
    Ok(html)
}
/// A script's end inside a script is not its end.
fn quiet_scripts(html: &str) -> String {
    let (low, mut out, mut at) = (html.to_ascii_lowercase(), String::with_capacity(html.len()), 0);
    for (end, _) in low.match_indices("</script>") { out.push_str(&html[at..end]); out.push_str("<\\/"); at = end + 2; }
    out + &html[at..]
}

fn theme(given: &Theme) -> Result<Option<String>, String> {
    let found = match given {
        Theme::None => return Ok(None),
        Theme::File(name) if Path::new(name).is_file() => name.into(),
        Theme::File(name) => return Err(format!("No such file: {name}")),
        Theme::Nearest => {
            let here = inline::whole(".".as_ref());
            let mut found = None;
            for at in here.ancestors() {
                let file = at.join("diff-theme.json");
                if file.is_file() { found = Some(file); }
                if found.is_some() || at.join(".git").exists() { break; }
            }
            match found { Some(file) => file, None => return Ok(None) }
        }
    };
    Ok(Some(text(&found)?.replace("</", "<\\/")))
}

/// What an attribute on the last version of a line is, as page.sh looks for it.
fn named<'a>(line: &'a str, attribute: &str) -> Option<&'a str> {
    let tag = &line[line.rfind("<diff-version")?..];
    let from = tag.find(attribute).filter(|at| !tag[..*at].contains('>'))? + attribute.len();
    tag[from..].split('"').next()
}

/// The page with its versions, its look and the kit in it.
fn build(page: &str, options: &PageOptions) -> Result<String, String> {
    if !Path::new(page).is_file() { return Err(format!("No such file: {page}")); }
    let (own, folder, theme) = (text(page.as_ref())?, folder_of(page), theme(&options.theme)?);
    if own.lines().any(|line| line.matches("<diff-version").count() > 1) { return Err("Write each <diff-version> on a line of its own.".into()); }
    for (attribute, what) in [(" src=\"", "named in a"), (" changes=\"", "the changes of a")] {
        for file in own.lines().filter_map(|line| named(line, attribute)).filter(|f| !f.is_empty()) {
            if !folder.join(file).is_file() { return Err(format!("No such file: {file}, {what} <diff-version> in {page}")); }
        }
    }
    let mut out = String::from("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n<script type=\"application/json\" id=\"diff-anything-settings\">\n{\n\"width\": 700");
    if options.start { out += ",\n\"start\": true"; }
    out += "\n}\n</script>\n";
    if let Some(theme) = theme { out += &format!("<script type=\"application/json\" id=\"diff-anything-theme\">\n{theme}</script>\n"); }
    out += "</head><body>\n";
    for line in filled(page.as_ref())?.lines() {
        let at = line.find("<diff-version").filter(|at| line[*at..].contains(" src=\""));
        let Some(at) = at else { out += line; out.push('\n'); continue };
        let after = |mark: &str| line.split_once(mark).and_then(|(_, rest)| rest.split('"').next());
        let file = after(" src=\"").unwrap_or_default();
        let tag = line[at + 13..].split('>').next().unwrap_or_default();
        out += &format!("{}<diff-version{tag}><script type=\"text/plain\">\n", &line[..at]);
        // A picture is put in whole. Anything else is HTML.
        out += &match kind_of(file) {
            Some(kind) => format!("<img src=\"{}\">", picture(&folder.join(file), kind)?),
            None => quiet_scripts(&filled(&folder.join(file))?),
        };
        out += "\n</script>\n";
        if let Some(list) = after(" changes=\"") {
            out += &format!("<script type=\"application/json\" data-changes>\n{}</script>\n", text(&folder.join(list))?.replace("</", "<\\/"));
        }
        out += "</diff-version>\n";
    }
    out += "<script type=\"application/json\" id=\"diff-anything-result\"></script>\n<script>\n";
    out += KIT;
    Ok(out + "</script>\n</body></html>\n")
}

/// Builds a page you laid out yourself from the diff-... parts, and takes its picture: page.sh.
pub fn page(page: &str, options: &PageOptions) -> Result<String, String> {
    let out = options.out.clone().unwrap_or_else(|| format!("{}.built.html", page.strip_suffix(".html").unwrap_or(page)));
    if out == page { return Err("--out must not be the page itself.".into()); }
    let html = build(page, options)?;
    put(&out, &html)?;
    if !options.json && options.png.is_none() { return Ok(out); }
    let png = options.png.as_deref();
    Ok(shot::told(&shot::shot(&html, 700, png)?, &out, png))
}

/// What changed between two pictures of the same thing, as the list a version's `changes` takes: read-pictures.sh.
pub fn read_pictures(before: &str, after: &str, scale: Option<&str>) -> Result<String, String> {
    if let Some(scale) = scale && !["1", "2", "3", "4"].contains(&scale) { return Err("--scale is 1, 2, 3 or 4.".into()); }
    let mut both = vec![];
    for file in [before, after] {
        if !Path::new(file).is_file() { return Err(format!("No such file: {file}")); }
        let kind = kind_of(file).filter(|_| is_picture(file)).ok_or_else(|| format!("{file} is not a picture this can read: png, jpg, webp or gif."))?;
        both.push(picture(file.as_ref(), kind)?);
    }
    let html = format!(
        "<!doctype html><html lang=\"en\" data-scale=\"{}\"><head><meta charset=\"utf-8\"></head><body>\n<img id=\"before\" alt=\"\" src=\"{}\">\n<img id=\"after\" alt=\"\" src=\"{}\">\n<script type=\"application/json\" id=\"diff-anything-result\"></script>\n<script>\n{READER}</script></body></html>\n",
        scale.unwrap_or_default(), both[0], both[1]
    );
    drop(both);
    let found = shot::shot(&html, 640, None).map_err(|e| {
        let e = e.trim_start_matches("The page could not compare:").trim();
        e.strip_prefix('{').and_then(|e| e.trim().strip_prefix("\"error\": \"")).and_then(|e| e.trim_end_matches('}').trim_end().strip_suffix('"')).unwrap_or(e).to_string()
    })?;
    Ok(format!("{}\n}}\n", found.trim_end().strip_suffix('}').unwrap_or(&found)))
}

/// Both sides of every pair, one after the other. Two folders are every file with the same name in both.
fn pairs(given: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut out = vec![];
    for two in given.chunks(2) {
        let (before, after) = (two[0].clone(), two[1].clone());
        match (Path::new(&before).is_dir(), Path::new(&after).is_dir()) {
            (true, true) => {
                let mut names: Vec<String> = std::fs::read_dir(&before).map_err(|e| format!("{before}: {e}"))?.filter_map(|f| f.ok()?.file_name().into_string().ok()).filter(|n| !n.starts_with('.')).collect();
                names.sort();
                for name in names {
                    let low = name.to_ascii_lowercase();
                    if !low.ends_with(".html") && !low.ends_with(".htm") && kind_of(&low).is_none() { continue; }
                    let other = format!("{after}/{name}");
                    if Path::new(&other).is_file() { out.push((format!("{before}/{name}"), other)); } else { eprintln!("Only in {before}, left out: {name}"); }
                }
            }
            (false, false) => out.push((before, after)),
            _ => return Err(format!("One of these is a folder and the other is not: {before}, {after}")),
        }
    }
    if out.is_empty() { return Err("No file is in both folders under the same name.".into()); }
    Ok(out)
}

/// Writes a page to start from: both sides of every pair, marked, with a callout at each change: start.sh.
pub fn start(files: &[String], options: &StartOptions) -> Result<String, String> {
    let out = &options.out;
    if files.len() < 2 || files.len() % 2 != 0 { return Err(START.into()); }
    let mut given = vec![];
    for file in files {
        if !Path::new(file).exists() { return Err(format!("No such file: {file}")); }
        given.push(if file.starts_with('/') { file.clone() } else { format!("{}/{file}", inline::whole(".".as_ref()).display()) });
    }
    // Somebody may have edited the last one.
    if Path::new(out).exists() && !options.force { return Err(format!("{out} is there already. To draw it again: {AGAIN} {out}. To start over, add --force or another --out.")); }
    let pairs = pairs(&given)?;

    // A path the page can use: from beside it where that is possible.
    let folder = folder_of(out);
    let near = |path: &str| path.strip_prefix(&format!("{}/", folder.display())).unwrap_or(path).to_string();
    let safe = |words: &str| words.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
    let show = if options.broke { " show=\"broke\"" } else { "" };
    let small = options.width <= 480;
    let drawn = if small { options.width.min(330) } else { 700 };
    let body = if small { drawn * 2 + 510 } else { 1190 };

    let (mut versions, mut sections, mut unnamed) = (String::new(), String::new(), vec![]);
    for (at, (before, after)) in pairs.iter().enumerate() {
        let id = if pairs.len() == 1 { String::new() } else { format!("-{}", at + 1) };
        let name = after.rsplit('/').next().unwrap_or(after);
        let name = safe(name.rsplit_once('.').map_or(name, |n| n.0));
        let (mut list, mut size) = (String::new(), format!(" width=\"{}\"", options.width));
        if is_picture(after) {
            size.clear();
            let changes = format!("{}/changes{id}.json", folder.display());
            if !Path::new(&changes).exists() || options.force { put(&changes, &read_pictures(before, after, options.scale.as_deref())?)?; }
            list = format!(" changes=\"changes{id}.json\"");
            unnamed.push(changes);
        }
        versions += &format!("<diff-version id=\"was{id}\" src=\"{}\"{size}></diff-version>\n<diff-version id=\"now{id}\" from=\"was{id}\" src=\"{}\"{size}{list}></diff-version>\n", safe(&near(before)), safe(&near(after)));
        sections += "<section>\n";
        if pairs.len() > 1 { sections += &format!("  <h2>{name}</h2>\n"); }
        sections += &if small {
            format!("  <diff-view of=\"was{id}\" width=\"{drawn}\"></diff-view>\n  <diff-view of=\"now{id}\" id=\"view{id}\" width=\"{drawn}\"></diff-view>\n  <diff-callouts on=\"view{id}\"{show}>\n  </diff-callouts>\n")
        } else {
            format!("  <h3>After</h3>\n  <diff-view of=\"now{id}\" id=\"view{id}\" width=\"{drawn}\"></diff-view>\n  <diff-callouts on=\"view{id}\"{show}>\n  </diff-callouts>\n  <h3>Before</h3>\n  <diff-view of=\"was{id}\" width=\"{drawn}\"></diff-view>\n")
        };
        sections += "</section>\n";
    }
    let columns = if small { format!("{drawn}px {drawn}px 330px") } else { format!("{drawn}px 330px") };
    let heads = if small { "<p class=\"heads\"><span>Before</span><span>After</span></p>\n" } else { "" };
    let name = out.rsplit('/').next().unwrap_or(out);
    put(out, &format!(r##"<!--
  A page to start from. The marks and the lines are measured: keep them. Make the rest say what matters to the
  person who gets it.
  - Say what a change means: put its line from `callouts` in the data inside <diff-callouts>, with your own
    name and words. It takes the place of the measured one.
        <diff-callout about=".price" name="You pay less">From your first bill in March.</diff-callout>
  - Leave out what does not matter to them: except=".footer, .icon" on <diff-callouts>, or show="written" for only
    yours.
  - Give it a heading, and the colours and the type of the thing itself.
  Then draw it again: {AGAIN} {name} --png picture.png
-->
{versions}<style>
body {{ width: {body}px; box-sizing: border-box; padding: 36px 40px; background: #fff; color: #1b1d22; font: 400 15px/22px system-ui, sans-serif }}
section, .heads {{ display: grid; grid-template-columns: {columns}; column-gap: 24px; row-gap: 12px; align-items: start; margin: 0 0 36px }}  .heads {{ margin: 0 0 10px; color: #656d77 }}
section > diff-callouts {{ margin-left: 24px }}  h2, h3 {{ grid-column: 1 / -1; margin: 0; font-size: 17px; line-height: 24px }}  h3 {{ font-size: 15px; font-weight: 400; color: #656d77 }}
</style>
{heads}{sections}"##))?;

    eprintln!("{out}");
    if !unnamed.is_empty() {
        eprintln!("Name the changes in {}, looking at the pictures: each has a hint. Drop what does not matter. Then draw it: {AGAIN} {out} --png picture.png", unnamed.join(" "));
        let lists: Result<Vec<String>, String> = unnamed.iter().map(|list| text(list.as_ref())).collect();
        return Ok(lists?.concat().trim_end_matches('\n').into());
    }
    page(out, &PageOptions { json: options.png.is_none(), png: options.png.clone(), start: true, ..Default::default() })
}

/// The two versions, their words and what changed on them, as a page of the parts. For two pictures.
pub fn board(files: [&Path; 2], list: &Value, words: &Words, theme_file: Option<&Path>) -> Result<String, String> {
    let folder = std::env::temp_dir().join(format!("diff-anything-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let made = (|| {
        let safe = |words: &str| words.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
        let mut names = vec![];
        for (file, side) in files.iter().zip(["before", "after"]) {
            let name = format!("{side}.{}", file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default());
            std::fs::copy(file, folder.join(&name)).map_err(|e| format!("{}: {e}", file.display()))?;
            names.push(name);
        }
        put(&folder.join("changes.json").to_string_lossy(), &list.to_string())?;
        let view = |id: &str, side: usize, width: u32| format!("<figure><figcaption>{}</figcaption><diff-view of=\"{id}\" id=\"view-{id}\" width=\"{width}\"></diff-view></figure>", safe(words.labels[side]));
        let notes = "<diff-callouts on=\"view-now\"></diff-callouts>";
        let (columns, body) = if words.stack { (format!("{}px 330px", words.width), view("now", 1, words.width) + notes + &view("was", 0, words.width)) }
            else { (format!("{0}px {0}px 330px", words.width), view("was", 0, words.width) + &view("now", 1, words.width) + notes) };
        let wide = words.width * if words.stack { 1 } else { 2 } + 330 + 48 + if words.stack { 0 } else { 24 } + 64;
        let head = [(words.headline, "h1"), (words.summary, "p")].map(|(text, tag)| if text.is_empty() { String::new() } else { format!("<{tag}>{}</{tag}>\n", safe(text)) }).concat();
        let page = folder.join("page.html");
        put(&page.to_string_lossy(), &format!("<diff-version id=\"was\" src=\"{}\"></diff-version>\n<diff-version id=\"now\" from=\"was\" src=\"{}\" changes=\"changes.json\"></diff-version>\n<style>\nbody {{ box-sizing: border-box; width: {wide}px; margin: 0; padding: 32px; background: var(--paper); color: var(--ink); font: 400 12.5px/19px var(--sans) }}\nheader {{ max-width: 760px; margin: 0 0 26px }} h1 {{ margin: 0; font: var(--title, 600 21px/27px var(--sans)); letter-spacing: -.014em }} header p {{ margin: 6px 0 0; font-size: 14px; line-height: 21px; color: var(--ink-2) }}\nmain {{ display: grid; grid-template-columns: {columns}; gap: 24px; align-items: start }} figure {{ margin: 0 }} figcaption {{ margin: 0 0 10px; font-weight: 500; font-size: 12px; line-height: 16px; color: var(--ink-3) }} diff-callouts {{ margin: 26px 0 0 24px }}\n</style>\n{}<main>{body}</main>\n", names[0], names[1], if head.is_empty() { head } else { format!("<header>{head}</header>\n") }))?;
        let theme = theme_file.map_or(Theme::None, |file| Theme::File(file.to_string_lossy().into_owned()));
        build(&page.to_string_lossy(), &PageOptions { theme, ..Default::default() })
    })();
    let _ = std::fs::remove_dir_all(&folder);
    made
}
/// A page of the parts that this program wrote itself.
pub fn from_text(page: &str, theme_file: Option<&Path>) -> Result<String, String> {
    let folder = std::env::temp_dir().join(format!("diff-anything-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let file = folder.join("page.html").to_string_lossy().into_owned();
    let theme = theme_file.map_or(Theme::None, |file| Theme::File(file.to_string_lossy().into_owned()));
    let made = put(&file, page).and_then(|_| build(&file, &PageOptions { theme, ..Default::default() }));
    let _ = std::fs::remove_dir_all(&folder);
    made
}
/// What stands round two pictures, and how wide each is drawn.
pub struct Words<'a> { pub headline: &'a str, pub summary: &'a str, pub labels: [&'a str; 2], pub width: u32, pub stack: bool }

/// The options for `render`, where what `page` was given is a compare page that is already made.
pub fn compare_page(args: &[String]) -> Option<Vec<String>> {
    let (mut left, mut rest) = (vec![], args.iter());
    while let Some(arg) = rest.next() {
        match arg.as_str() { "--json" => {} "--theme" => { rest.next(); } _ => left.push(arg.clone()) }
    }
    let file = left.iter().enumerate().find(|(at, a)| !a.starts_with("--") && (*at == 0 || !["--png", "--out"].contains(&left[at - 1].as_str())))?.1;
    let html = std::fs::read(file).ok()?;
    let has = |mark: &str| html.windows(mark.len()).any(|w| w == mark.as_bytes());
    (has("id=\"diff-anything-settings\"") && has("id=\"diff-anything-before\"")).then_some(left)
}

const PAGE: &str = "Usage: diff-anything page <page.html> [--out built.html] [--png picture.png] [--json] [--theme diff-theme.json|none]";
const START: &str = "Usage: diff-anything start <before> <after> [<before> <after> ...] [--out page.html] [--png page.png] [--width 400] [--scale 2] [--broke]";

/// The same words as after page.sh.
pub fn page_command(args: &[String]) -> Result<String, String> {
    let (mut options, mut file, mut args) = (PageOptions::default(), None, args.iter());
    while let Some(arg) = args.next() {
        let mut value = || args.next().cloned().ok_or(PAGE.to_string());
        match arg.as_str() {
            "--out" => options.out = Some(value()?),
            "--png" => options.png = Some(value()?),
            "--theme" => options.theme = match value()? { t if t == "none" => Theme::None, t if t.is_empty() => Theme::Nearest, t => Theme::File(t) },
            "--json" => options.json = true,
            other if other.starts_with("--") => return Err(format!("Unknown option {other}.")),
            _ if file.is_some() => return Err(PAGE.into()),
            _ => file = Some(arg),
        }
    }
    page(file.ok_or(PAGE)?, &options)
}

/// The same words as after start.sh.
pub fn start_command(args: &[String]) -> Result<String, String> {
    let (mut options, mut files, mut args) = (StartOptions::default(), vec![], args.iter());
    while let Some(arg) = args.next() {
        let mut value = || args.next().cloned().ok_or(START.to_string());
        match arg.as_str() {
            "--out" => options.out = value()?,
            "--png" => options.png = Some(value()?),
            "--width" => { let given = value()?; options.width = given.parse().ok().filter(|_| given.bytes().all(|b| b.is_ascii_digit())).ok_or(format!("--width takes a whole number of pixels, not \"{given}\"."))?; }
            "--scale" => options.scale = Some(value()?),
            "--broke" => options.broke = true,
            "--force" => options.force = true,
            other if other.starts_with("--") => return Err(format!("Unknown option {other}.")),
            _ => files.push(arg.clone()),
        }
    }
    start(&files, &options)
}

/// The same words as after read-pictures.sh.
pub fn read_command(args: &[String]) -> Result<String, String> {
    const USAGE: &str = "Usage: diff-anything read-pictures <before.png> <after.png> [--out changes.json] [--scale 2]";
    let (mut out, mut scale, mut files, mut args) = (None, None, vec![], args.iter());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(args.next().ok_or(USAGE)?),
            "--scale" => scale = Some(args.next().ok_or(USAGE)?.as_str()),
            other if other.starts_with("--") => return Err(format!("Unknown option {other}.")),
            _ => files.push(arg),
        }
    }
    let [before, after] = files[..] else { return Err(USAGE.into()) };
    let found = read_pictures(before, after, scale)?;
    match out { Some(out) => put(out, &found).map(|_| out.clone()), None => Ok(found.trim_end_matches('\n').into()) }
}
