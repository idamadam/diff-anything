//! Several ideas for one thing in one picture: today once, each idea beside it, and a note joined to each place. What an
//! idea no longer has is found here, so that it can be asked about. The page is made of the parts in kit.js.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{Failure, cli, dom, inline, pages, script, shot, words, wrong};

const READS: &str = include_str!("ideas.js");
/// Up to here a piece is a phone's screen: everything stands in one row. Wider ones stand two by two.
const PHONE: u32 = 560;
/// How much of a long phone's page is shown at least.
const SCREEN: f64 = 844.0;
/// What gets read on a picture.
const TITLE: usize = 8;
const SAY: usize = 20;
const NOTES: usize = 3;

/// One thing said about a place on an idea.
#[derive(Debug, Clone, PartialEq)]
struct Note { on: On, title: String, say: String, ask: bool, line: usize }
#[derive(Debug, Clone, PartialEq)]
enum On { Words(String), Selector(String) }
#[derive(Debug, Clone, Default, PartialEq)]
struct Idea { name: String, line: String, notes: Vec<Note> }
#[derive(Debug, Default, PartialEq)]
struct Said { headline: String, summary: String, ideas: Vec<Option<Idea>> }

fn halves(text: &str) -> (String, String) {
    let (a, b) = text.split_once('|').unwrap_or((text, ""));
    (a.trim().into(), b.trim().into())
}

/// `"words"?: title | sentence`, or the same with a selector.
fn note(text: &str, line: usize) -> Option<Note> {
    let (early, text) = match text.strip_prefix('?') { Some(rest) => (true, rest.trim_start()), None => (false, text) };
    let (on, rest) = if text.starts_with(['"', '“']) {
        // The words can have quotes in them: they end at the first quote that a colon or a question mark comes after.
        let (at, end) = text.char_indices().skip(1).filter(|(_, c)| ['"', '”'].contains(c)).find_map(|(at, c)| {
            let rest = text[at + c.len_utf8()..].trim_start();
            (rest.starts_with(':') || rest.strip_prefix('?').is_some_and(|r| r.trim_start().starts_with(':'))).then_some((at, at + c.len_utf8()))
        })?;
        let words = text[text.chars().next()?.len_utf8()..at].trim();
        (On::Words(words.into()), text[end..].trim_start())
    } else {
        let at = text.find(": ").filter(|at| *at > 0)?;
        let (own, asks) = match text[..at].trim_end().strip_suffix('?') { Some(own) => (own, true), None => (&text[..at], false) };
        // A sentence with a colon in it is no selector.
        if !own.starts_with(['.', '#', '[']) && !own.chars().next().is_some_and(|c| c.is_ascii_lowercase()) || own.split_whitespace().count() > 6 { return None; }
        (On::Selector(own.trim().into()), &text[if asks { at - 1 } else { at }..])
    };
    let (asked, rest) = match rest.strip_prefix('?') { Some(rest) => (true, rest.trim_start()), None => (false, rest) };
    let (title, say) = halves(rest.strip_prefix(':')?);
    if title.is_empty() || matches!(&on, On::Words(w) if w.is_empty()) { return None; }
    let ask = early || asked || title.ends_with('?');
    Some(Note { on, title, say, ask, line })
}

fn parse(text: &str, count: usize) -> Result<Said, Failure> {
    let mut said = Said { ideas: vec![None; count + 1], ..Default::default() };
    let mut at: Option<usize> = None;
    for (n, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let whole = raw.trim().replace("**", "").replace('`', "");
        let line = whole.trim_start_matches(['-', '*', '•']).trim();
        if line.is_empty() || whole.starts_with("```") && line.is_empty() || line == "END" { continue; }
        // `#sheet: ` is a selector; a headline has a space after its mark.
        if let Some(rest) = line.strip_prefix('#').filter(|r| r.starts_with([' ', '#'])) {
            let (a, b) = halves(rest.trim_start_matches('#'));
            if said.headline.is_empty() { (said.headline, said.summary) = (a, b); } else { said.summary = format!("{} {a}", said.summary).trim().into(); }
            continue;
        }
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        let today = line.get(..6).is_some_and(|w| w.eq_ignore_ascii_case("today:"));
        if today || digits > 0 && line[digits..].trim_start().starts_with([':', '.', ')']) {
            let which = if today { 0 } else { line[..digits].parse().unwrap_or(usize::MAX) };
            if which > count { return Err(wrong(format!("line {}: there is no idea {}. They go from 1 to {count}, and 0 is today.", n + 1, &line[..digits]))); }
            let rest = if today { &line[6..] } else { &line[digits..].trim_start()[1..] };
            let (name, line) = halves(rest);
            said.ideas[which] = Some(Idea { name: if today && line.is_empty() && !rest.contains('|') { "Today".into() } else { name.clone() }, line: if today && line.is_empty() { name } else { line }, notes: vec![] });
            at = Some(which);
            continue;
        }
        let Some(note) = note(line, n + 1) else {
            return Err(wrong(format!("line {}: \"{line}\" could not be read. A note starts with words from the picture, in quotes:\n  \"words on the idea\": short title | one sentence", n + 1)));
        };
        match at {
            Some(0) => return Err(wrong(format!("line {}: today's version has no notes, so that the ideas stand out. Put it under the idea it matters to.", n + 1))),
            Some(which) => if let Some(idea) = &mut said.ideas[which] { idea.notes.push(note) },
            None => return Err(wrong(format!("line {}: say first which idea this is about, on a line above it:\n  1: the idea in a few words | what the person gets from it", n + 1))),
        }
    }
    Ok(said)
}

fn kept(idea: &Idea) -> Value {
    json!({ "name": idea.name, "line": idea.line, "notes": idea.notes.iter().map(|n| { let (kind, on) = match &n.on { On::Words(w) => ("words", w), On::Selector(s) => ("selector", s) }; json!({ kind: on, "title": n.title, "say": n.say, "ask": n.ask }) }).collect::<Vec<_>>() })
}
fn text(value: &Value) -> String { value.as_str().unwrap_or_default().into() }
fn from_kept(value: &Value) -> Option<Idea> {
    let notes = value["notes"].as_array()?.iter().map(|n| Note { on: if n["words"].is_string() { On::Words(text(&n["words"])) } else { On::Selector(text(&n["selector"])) }, title: text(&n["title"]), say: text(&n["say"]), ask: n["ask"] == true, line: 0 }).collect();
    Some(Idea { name: text(&value["name"]), line: text(&value["line"]), notes })
}

struct Files { html: Vec<String>, width: u32 }

fn open(files: &[PathBuf], width: u32) -> Result<Files, Failure> {
    let mut html = vec![];
    for file in files {
        let (own, missing) = inline::inline(file).map_err(|e| wrong(format!("{} could not be read: {e}", file.display())))?;
        for link in missing { eprintln!("Not found, so not shown: {link}"); }
        if own.trim().is_empty() { return Err(wrong(format!("{} is empty.", file.display()))); }
        html.push(own);
    }
    Ok(Files { html, width })
}

impl Files {
    fn ask(&self, at: usize, what: &str) -> Result<Value, Failure> {
        let page = script::Page::open(dom::Pages::new(&self.html[at], std::sync::Arc::new(shot::Inside), self.width, 900))?;
        let answer = page.ask(&format!("{READS}\nJSON.stringify(Ideas.{what})"))?.unwrap_or_default();
        serde_json::from_str(&answer).map_err(|e| format!("What is on the page could not be read: {e}").into())
    }

    fn tall(&self) -> Result<f64, Failure> {
        let page = script::Page::open(dom::Pages::new(&self.html[0], std::sync::Arc::new(shot::Inside), self.width, 900))?;
        Ok(page.ask("String(document.documentElement.scrollHeight)")?.and_then(|t| t.parse().ok()).unwrap_or(0.0))
    }

    /// What each idea lost, and where its notes point.
    fn read(&self, ideas: &[Option<Idea>]) -> Result<Vec<Value>, Failure> {
        let today = self.ask(0, "today()")?.to_string().replace('\u{2028}', " ").replace('\u{2029}', " ");
        (1..self.html.len()).map(|at| {
            let wants: Vec<Value> = ideas.get(at).and_then(Option::as_ref).map(|i| i.notes.iter().map(|n| match &n.on { On::Words(w) => json!({ "words": w }), On::Selector(s) => json!({ "selector": s }) }).collect()).unwrap_or_default();
            self.ask(at, &format!("idea({today}, {})", json!(wants)))
        }).collect()
    }
}

/// The words an idea lost, as a line: what could be pressed is told apart, since that is what people miss.
fn lost(read: &Value) -> Vec<String> {
    const MOST: usize = 12;
    let mut out = vec![];
    let gone = read["gone"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut said: Vec<String> = gone.iter().take(MOST).map(|g| {
        let words = text(&g["words"]);
        let short: String = words.chars().take(40).collect();
        format!("\"{short}{}\"{}", if short.len() < words.len() { "..." } else { "" }, if g["press"] == true { " (could be pressed)" } else { "" })
    }).collect();
    if gone.len() > MOST { said.push(format!("and {} more", gone.len() - MOST)); }
    if !said.is_empty() { out.push(format!("gone: {}", said.join(", "))); }
    let still: Vec<String> = read["still"].as_array().into_iter().flatten().take(6).map(|w| format!("\"{}\"", text(w))).collect();
    if !still.is_empty() { out.push(format!("still there, but no longer a link or a button: {}", still.join(", "))); }
    out
}

/// Reads them, and says what is needed to write the words.
pub fn start(files: &[PathBuf], look: &cli::Look, wide: bool, picture: &Path) -> Result<(Value, String), Failure> {
    let mut own = open(files, look.width)?;
    if !wide { own.width = words::width(&own.html[0]).unwrap_or(390).max(120); }
    let read = own.read(&[])?;
    let mut out = vec![format!("{} idea{}, {} wide. Not drawn yet: it needs your words.", read.len(), if read.len() == 1 { "" } else { "s" }, own.width), String::new()];
    for (at, one) in read.iter().enumerate() {
        let name = files[at + 1].file_name().unwrap_or_default().to_string_lossy();
        let lost = lost(one);
        out.push(format!("{}  {name}  {}", at + 1, if lost.is_empty() { "nothing of today's is gone".into() } else { lost.join("\n   ") }));
        if one["wide"].as_f64().is_some_and(|w| w > own.width as f64 + 1.0) { out.push(format!("   ! it is {} wide, so its right side is cut off at {}. Give the right --width, or fix it", one["wide"], own.width)); }
    }
    out.push(format!("
diff-anything annotate {} <<'END'
# HEADLINE: what gets in the way today, in one line | one short line: what the ideas do about it, and that figures are invented if they are
0: Today | what it does now, in 2 to 4 words
1: the idea in a few words | what the person gets from it
\"WORDS ON THE IDEA\": short title | one sentence
\"WORDS\"?: Would you miss ...? | what is gone, or what it could cost
2: ...
END
- They look, and hardly read. 1 to 3 notes an idea, titles of 2 to 6 words, sentences under 16. No praise.
- The words in quotes are where the line goes: words on that idea, or words that are gone from it.
- Say what a person can do now that they couldn't, and not what was added: the picture shows that.
- Ask (?) about the loss they would feel most, one in each idea that has one. The list above has words only. Think too of
  what a tap or a swipe did today, and what has to be true for the idea to work.
- The designs are done: change one only where writing this shows it is wrong.", words::shell(picture)));
    let mut options = crate::options(look);
    options["width"] = json!(own.width);
    Ok((json!({ crate::MARK: env!("CARGO_PKG_VERSION"), "ideas": files, "options": options }), out.join("\n") + "\n"))
}

/// Whether something is marked as new that is on today's version just as often.
fn astray(data: &Value, today: &Value, read: &[Value]) -> bool {
    let was = |key: &str| today.as_array().into_iter().flatten().filter(|one| one["key"] == key).count() as u64;
    let pairs = data["comparisons"].as_array().map(Vec::as_slice).unwrap_or_default();
    pairs.iter().zip(read).any(|(pair, one)| pair["changes"].as_array().into_iter().flatten().filter(|c| c["kind"] == "added").any(|c| {
        let mut new = format!(" {} ", text(&c["after"]["text"]).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase());
        // What stands inside words that are new, "Eating out" in "Cover $38 in Eating out", is not there by itself.
        let mut fresh: Vec<&String> = one["often"].as_object().into_iter().flatten().map(|(key, _)| key).filter(|key| was(key) == 0).collect();
        fresh.sort_by_key(|key| std::cmp::Reverse(key.len()));
        for key in fresh { new = new.replace(&format!(" {key} "), " | "); }
        one["often"].as_object().into_iter().flatten().any(|(key, now)| new.contains(&format!(" {key} ")) && now.as_u64().is_some_and(|now| was(key) >= now))
    }))
}

fn count(text: &str) -> usize { text.split_whitespace().count() }

/// Draws them with what was said, now and before.
pub fn annotate(state: &mut Value, look: &cli::Look, heard: &str, picture: &Path, page: Option<&Path>, json_out: bool) -> Result<String, Failure> {
    let files: Vec<PathBuf> = state["ideas"].as_array().into_iter().flatten().map(|f| PathBuf::from(text(f))).collect();
    if let Some(gone) = files.iter().find(|f| !f.is_file()) { return Err(wrong(format!("No such file: {}", gone.display()))); }
    let mut said = parse(heard, files.len() - 1)?;
    let new: Vec<bool> = said.ideas.iter().map(Option::is_some).collect();
    if said.headline.is_empty() { (said.headline, said.summary) = (text(&state["said"]["headline"]), text(&state["said"]["summary"])); }
    for (at, idea) in said.ideas.iter_mut().enumerate() { if idea.is_none() { *idea = from_kept(&state["said"]["ideas"][at]); } }
    if said.headline.is_empty() && said.ideas.iter().all(Option::is_none) { return Err(wrong("Nothing to draw. Send lines on stdin, such as\n  # what gets in the way today, in one line\n  1: the idea in a few words | what the person gets from it\n  \"words on the idea\": short title | one sentence")); }

    let own = open(&files, look.width)?;
    let read = own.read(&said.ideas)?;
    let mut bad = vec![];
    for (at, one) in read.iter().enumerate() {
        for (note, place) in said.ideas[at + 1].iter().flat_map(|i| &i.notes).zip(one["places"].as_array().into_iter().flatten()) {
            if !place.is_null() { continue; }
            let line = if note.line > 0 && new[at + 1] { format!("line {}: ", note.line) } else { String::new() };
            bad.push(match &note.on {
                On::Words(w) => format!("{line}\"{w}\" is not on idea {}, nor on today's version. Copy words as they are on the screen.", at + 1),
                On::Selector(s) => format!("{line}{s} matches nothing that can be seen on idea {}.", at + 1),
            });
        }
    }
    if !bad.is_empty() { return Err(wrong(bad.join("\n"))); }

    // A long list goes on below what matters, the same in each. Nothing that a note is about is cut.
    let phone = own.width <= PHONE;
    let lowest = read.iter().flat_map(|one| one["places"].as_array().into_iter().flatten()).map(|p| { let (top, ends) = (p["down"].as_f64().unwrap_or(0.0), p["ends"].as_f64().unwrap_or(0.0)); ends.min(top + 400.0) }).fold(0.0, f64::max);
    let most = (lowest + 60.0).max(if phone { SCREEN } else { own.width as f64 * 0.8 });
    let tallest = read.iter().filter_map(|one| one["tall"].as_f64()).fold(own.tall()?, f64::max);
    let cut = (tallest > most * 1.25).then_some(most);

    let png = picture.to_string_lossy();
    let draw = |marks: bool| -> Result<(String, String, Value), Failure> {
        let html = pages::from_text(&lay_out(&files, own.width, &said, &read, marks, cut), look.theme.as_deref())?;
        let result = shot::shot(&html, 700, Some(&png)).map_err(Failure::from)?;
        let data = serde_json::from_str(&result).map_err(|e| format!("The page's result could not be read: {e}"))?;
        Ok((html, result, data))
    };
    let (mut html, mut result, mut data) = draw(true)?;
    // In a redesign the diff can lose track, and mark as new what is only somewhere else. Then the notes say it alone.
    let today = own.ask(0, "today()")?;
    let marked = !astray(&data, &today, &read);
    if !marked { (html, result, data) = draw(false)?; }
    crate::write(page, &html)?;
    state["said"] = json!({ "headline": said.headline, "summary": said.summary, "ideas": said.ideas.iter().map(|i| i.as_ref().map_or(Value::Null, kept)).collect::<Vec<_>>() });
    crate::keep(picture, state)?;
    if json_out { return Ok(crate::with_places(&result, Some(picture), page)); }

    let mut fix: Vec<String> = data["problems"].as_array().into_iter().flatten().map(text).collect();
    if said.headline.is_empty() { fix.push("no headline yet: # what gets in the way today, in one line".into()); }
    for (at, one) in read.iter().enumerate() {
        let n = at + 1;
        let Some(idea) = said.ideas[n].as_ref().filter(|i| !i.name.is_empty()) else { fix.push(format!("{n}: has no name. {n}: the idea in a few words | what the person gets from it")); continue };
        if !new[n] { continue; }
        if idea.notes.is_empty() { fix.push(format!("{n}: has no notes, so they have to find what is different by themselves")); }
        if idea.notes.len() > NOTES { fix.push(format!("{n}: {} notes. Past {NOTES} it is a text to read: keep what they would decide on", idea.notes.len())); }
        for note in &idea.notes {
            if count(&note.title) > TITLE { fix.push(format!("{n}: \"{}\" is long for a title. 2 to 6 words", note.title)); }
            if count(&note.say) > SAY { fix.push(format!("{n}: {} words under \"{}\". Under 16 gets read", count(&note.say), note.title)); }
        }
        let lost = lost(one);
        if !lost.is_empty() && !idea.notes.iter().any(|n| n.ask) { fix.push(format!("{n}: asks nothing about what it loses ({}). Fine if nobody would miss it", lost.join("; "))); }
    }
    let mut out = vec![format!("Drawn: {}", picture.display())];
    if !marked { out.push("  (new words are not marked: so much moved that marks would be wrong. Your notes say what is new)".into()); }
    if let Some(cut) = cut { out.push(format!("  (long pages are cut at {} pixels, below the last thing you spoke about)", cut.round())); }
    if fix.is_empty() { out.push("Done. Checked: nothing overlaps, and every line goes to what it is about.".into()); }
    else { out.push("Worth fixing. Send only the ideas that change, each with all its lines, once:".into()); out.extend(fix.iter().map(|f| format!("  {f}"))); }
    out.push(format!("To look at it, open {}", shot::small_name(picture).display()));
    Ok(out.join("\n") + "\n")
}

/// The page: a heading and a line over each, today unmarked, and beside each idea its notes.
fn lay_out(files: &[PathBuf], width: u32, said: &Said, read: &[Value], marks: bool, cut: Option<f64>) -> String {
    let safe = |words: &str| words.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let phone = width <= PHONE;
    let view = if phone { (width as f64 * 0.78).round() as u32 } else { width.min(820) };
    let (notes, gap) = if phone { (222, 36) } else { (260, 40) };
    let cell = view + gap + notes;
    // Four to a row on a phone's screens, and two of anything wider.
    let across = if phone { 4 } else { 2 }.min(files.len());
    let columns: Vec<String> = (0..across).map(|at| format!("{}px", if at == 0 && files.len() <= across { view } else { cell })).collect();
    let total = columns.iter().map(|c| c.trim_end_matches("px").parse::<u32>().unwrap_or(0)).sum::<u32>() + 40 * (across as u32 - 1) + 64;

    let more = cut.map_or(String::new(), |c| format!(" height=\"{}\"", (c * view as f64 / width as f64).round())) + if marks { "" } else { " marks=\"none\"" };

    let mut out = String::new();
    for (at, file) in files.iter().enumerate() {
        out += &format!("<diff-version id=\"v{at}\" src=\"{}\" width=\"{width}\"{}></diff-version>\n", safe(&file.to_string_lossy()), if at == 0 { "" } else { " from=\"v0\"" });
    }
    out += &format!("<style>
body {{ box-sizing: border-box; width: {total}px; margin: 0; padding: 32px; background: var(--paper); color: var(--ink); font-family: var(--sans) }}
h1 {{ margin: 0 0 10px; font-size: 44px; line-height: 54px; font-weight: 650; letter-spacing: -.015em }}
.lead {{ margin: 0; font-size: 25px; line-height: 36px; color: var(--ink-2) }}
main {{ display: grid; grid-template-columns: {}; column-gap: 40px; margin-top: 40px }}  main ~ main {{ margin-top: 56px }}
h2 {{ margin: 0 0 4px; font-size: 27px; line-height: 34px; font-weight: 650 }}  .sub {{ margin: 0 0 20px; font-size: 21px; line-height: 28px; color: var(--ink-2) }}
.pair {{ display: flex; gap: {gap}px; align-items: flex-start }}  .pair > diff-callouts {{ display: block; width: {notes}px }}
diff-callout .note-title, diff-callout .note-say {{ font-size: 20px !important; line-height: 27px !important }}
diff-callout.ask .note-title {{ color: #a34700 !important }}  :root[data-dark] diff-callout.ask .note-title {{ color: #fbbf24 !important }}
</style>\n", columns.join(" "));
    if !said.headline.is_empty() { out += &format!("<h1>{}</h1>\n", safe(&said.headline)); }
    if !said.summary.is_empty() { out += &format!("<p class=\"lead\">{}</p>\n", safe(&said.summary)); }
    let all: Vec<usize> = (0..files.len()).collect();
    for row in all.chunks(across) {
        out += "<main>\n";
        // A last row can be short, so each says which column it is in.
        for (column, &at) in row.iter().enumerate().map(|(n, at)| (n + 1, at)) {
            let idea = said.ideas[at].as_ref();
            let name = idea.map(|i| i.name.as_str()).filter(|n| !n.is_empty());
            let title = if at == 0 { name.unwrap_or("Today").to_string() } else { name.map_or(format!("Idea {at}"), |n| format!("{at}. {n}")) };
            let line = idea.map(|i| i.line.as_str()).unwrap_or_default();
            out += &format!("<div style=\"grid-area: 1 / {column}\"><h2>{}</h2>{}</div>\n", safe(&title), if line.is_empty() { "<p class=\"sub\"></p>".into() } else { format!("<p class=\"sub\">{}</p>", safe(line)) });
        }
        for (column, &at) in row.iter().enumerate().map(|(n, at)| (n + 1, at)) {
            if at == 0 { out += &format!("<div style=\"grid-area: 2 / {column}\"><diff-view of=\"v0\" width=\"{view}\"{more}></diff-view></div>\n"); continue; }
            out += &format!("<div class=\"pair\" style=\"grid-area: 2 / {column}\"><diff-view of=\"v{at}\" id=\"p{at}\" width=\"{view}\"{more}></diff-view>");
            let notes: Vec<String> = said.ideas[at].iter().flat_map(|i| &i.notes).zip(read[at - 1]["places"].as_array().into_iter().flatten()).map(|(note, place)| {
                format!("<diff-callout about=\"{}\" name=\"{}\"{}>{}</diff-callout>", safe(&text(&place["path"])), safe(&note.title), if note.ask { " class=\"ask\"" } else { "" }, safe(&note.say))
            }).collect();
            if !notes.is_empty() { out += &format!("\n<diff-callouts on=\"p{at}\" show=\"written\">\n{}\n</diff-callouts>", notes.join("\n")); }
            out += "</div>\n";
        }
        out += "</main>\n";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_input() {
        let words = |w: &str| On::Words(w.into());
        for (line, on, title, say, ask) in [
            ("\"Cover it\": Fix it | Here.", words("Cover it"), "Fix it", "Here.", false), ("- “Cover it”?: Gone | Here.", words("Cover it"), "Gone", "Here.", true),
            ("?\"Cover it\": Gone", words("Cover it"), "Gone", "", true), ("\"Cover it\": Would you miss it?", words("Cover it"), "Would you miss it?", "", true),
            ("\"Say \"no\" now\" : T | S: more", words("Say \"no\" now"), "T", "S: more", false), ("li:nth-child(2) .row: T | S", On::Selector("li:nth-child(2) .row".into()), "T", "S", false),
            ("#sheet?: T | S", On::Selector("#sheet".into()), "T", "S", true),
        ] {
            let said = parse(&format!("# H | More\n1: Name | Line\n{line}"), 2).unwrap_or_else(|e| panic!("{line}: {}", e.says));
            assert_eq!((said.headline.as_str(), said.summary.as_str()), ("H", "More"));
            assert_eq!(said.ideas[1], Some(Idea { name: "Name".into(), line: "Line".into(), notes: vec![Note { on, title: title.into(), say: say.into(), ask, line: 3 }] }), "{line}");
        }
        assert_eq!(parse("today: Shows what is left", 1).unwrap().ideas[0].as_ref().unwrap().line, "Shows what is left");
    }

    #[test]
    fn what_is_wrong_and_where() {
        for (text, says) in [("3: x", "line 1: there is no idea 3. They go from 1 to 2"), ("\"a\": T", "say first which idea"), ("0: Today\n\"a\": T", "line 2: today's version has no notes"), ("1: x\nIt is good.", "line 2: \"It is good.\" could not be read")] {
            let error = parse(text, 2).unwrap_err();
            assert!(error.code == 1 && error.says.contains(says), "{text}: {}", error.says);
        }
    }

    #[test]
    fn what_was_said_is_kept_whole() {
        let idea = parse("1: A | B\n\"w\"?: T | S\n.s: U", 1).unwrap().ideas[1].clone().unwrap();
        let mut back = from_kept(&kept(&idea)).unwrap();
        for (note, own) in back.notes.iter_mut().zip(&idea.notes) { note.line = own.line; }
        assert_eq!(back, idea);
    }
}
