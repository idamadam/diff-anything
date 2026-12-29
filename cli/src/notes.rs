//! What the agent says about the differences: read here, and handed to the page as a notes file.
use serde_json::{Value, json};

/// a, b … z, aa, ab …
pub fn letter(at: usize) -> String {
    let last = (b'a' + (at % 26) as u8) as char;
    if at < 26 { last.into() } else { letter(at / 26 - 1) + &last.to_string() }
}

fn place(word: &str) -> usize {
    word.bytes().fold(0, |n, c| n * 26 + (c.to_ascii_lowercase() - b'a') as usize + 1) - 1
}

fn is_letter(word: &str) -> bool {
    (1..=2).contains(&word.len()) && word.bytes().all(|c| c.is_ascii_alphabetic())
}

/// "a to f", for a message.
pub fn letters(count: usize) -> String {
    match count { 0 => "none".into(), 1 => "a".into(), n => format!("a to {}", letter(n - 1)) }
}

#[derive(Debug, Default, PartialEq)]
pub struct Note { pub groups: Vec<usize>, pub title: String, pub say: String, pub hide: bool }

#[derive(Debug, Default, PartialEq)]
pub struct Said { pub headline: String, pub summary: String, pub notes: Vec<Note> }

/// The groups a line names, "a, b" or "[a]" or "**A**", or nothing if it names none.
fn named(text: &str) -> Option<Vec<&str>> {
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || ",+&*_`'\"[]().".contains(c)).filter(|w| !w.is_empty() && *w != "and").collect();
    (!words.is_empty() && words.iter().all(|w| is_letter(w) || w.bytes().all(|c| c.is_ascii_digit()))).then_some(words)
}

/// The short form: "# headline", "a b: title | sentence", "hide c", one to a line.
pub fn parse(text: &str, count: usize) -> Result<Said, String> {
    let mut said = Said::default();
    let mut seen: Vec<(usize, usize)> = vec![];
    for (at, raw) in text.lines().enumerate().map(|(i, l)| (i + 1, l.trim_start_matches('\u{feff}'))) {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("```") || line == "END" { continue; }
        if let Some(head) = line.strip_prefix('#') {
            let head = head.trim_matches(['#', ' ', '*']);
            let to = if said.headline.is_empty() { &mut said.headline } else { &mut said.summary };
            *to = format!("{to} {head}").trim().into();
            continue;
        }
        let line = line.trim_start_matches(['-', '•', '*', ' ']);
        let hidden = line.get(..4).filter(|w| w.eq_ignore_ascii_case("hide")).and_then(|_| named(line[4..].trim_matches([' ', ':'])));
        let hide = hidden.is_some();
        let split = line.split_once(':').and_then(|(key, body)| Some((named(key)?, body)));
        let (words, body) = match (hidden, split) {
            (Some(words), _) => (words, ""),
            (None, Some(split)) => split,
            // A sentence that runs on to the next line.
            (None, None) if raw.starts_with([' ', '\t']) && said.notes.last().is_some_and(|n| !n.hide) => {
                let last = said.notes.last_mut().unwrap();
                last.say = format!("{} {line}", last.say).trim().into();
                continue;
            }
            (None, None) => {
                let (first, rest) = line.split_once([' ', '|']).unwrap_or((line, ""));
                let (key, rest) = if named(first).is_some_and(|w| is_letter(w[0]) && place(w[0]) < count) { (first, rest.trim_matches([' ', '|'])) } else { ("a", line) };
                return Err(format!("line {at}: a line starts with a letter from the list and a colon. Letters here: {}. Write it like this:\n{key}: {}", letters(count), if rest.is_empty() { "title | what it means" } else { rest }));
            }
        };
        let mut groups = vec![];
        for word in words {
            if !is_letter(word) { return Err(format!("line {at}: \"{word}\" is a number, and this form takes letters. Letters here: {}.", letters(count))); }
            let group = place(word);
            if group >= count { return Err(format!("line {at}: there is no \"{}\". Letters here: {}.", word.to_lowercase(), letters(count))); }
            if groups.contains(&group) { continue; }
            if let Some((_, before)) = seen.iter().find(|(g, _)| *g == group) { return Err(format!("line {at}: \"{}\" is on line {before} already. Say it once: put both on one line.", word.to_lowercase())); }
            seen.push((group, at));
            groups.push(group);
        }
        let body = body.trim_start_matches("**").trim();
        let (title, say) = body.split_once('|').or_else(|| body.split_once('—')).unwrap_or(("", body));
        let clean = |t: &str| t.trim().trim_matches('*').trim().to_string();
        if !hide && clean(title).is_empty() && clean(say).is_empty() {
            let key: Vec<String> = groups.iter().map(|g| letter(*g)).collect();
            return Err(format!("line {at}: nothing is said here. Write it like this:\n{}: title | what it means", key.join(" ")));
        }
        said.notes.push(Note { groups, title: clean(title), say: clean(say), hide });
    }
    if said == Said::default() { return Err(format!("There are no notes here. Write a line for each difference you can say something about:\na: title | what it means\nLetters here: {}.", letters(count))); }
    Ok(said)
}

fn numbers(group: &Value) -> Vec<u64> {
    group["changes"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect()
}

/// The properties a group is about, by the names the page knows them by.
fn properties(group: &Value, data: &Value) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut add = |name: &str| if !out.iter().any(|o| o == name) { out.push(name.into()) };
    let title = group["title"].as_str().unwrap_or("");
    for row in group["rows"].as_array().into_iter().flatten() {
        match row["property"].as_str().unwrap_or("") {
            // One value in many places: the title says which property, or "Colour" for several.
            "" => for change in data["changes"].as_array().into_iter().flatten().filter(|c| c["n"].as_u64().is_some_and(|n| numbers(group).contains(&n))) {
                for detail in change["details"].as_array().into_iter().flatten() {
                    let name = detail["property"].as_str().unwrap_or("");
                    let same = |side: &str| crate::say::colours(detail[side].as_str().unwrap_or("")) == crate::say::colours(row[side].as_str().unwrap_or(""));
                    let called = title.strip_prefix(&name.replacen("color", "colour", 1)).is_some_and(|r| r.is_empty() || r.starts_with(' '));
                    if called || (title == "Colour" && same("before") && same("after")) { add(name); }
                }
            },
            name if name.starts_with("Copy") => add("Text"),
            name if name.starts_with("Moved") => add("Moved"),
            name if name.starts_with("Shadow") => add("Shadow"),
            name if name.starts_with("Text on it") => add("Text on it"),
            name => add(name),
        }
    }
    out
}

/// One entry of a notes file, about these groups and nothing else on the same elements.
fn about(groups: &[usize], data: &Value) -> (Vec<u64>, Option<Vec<String>>) {
    let all = data["notes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut changes: Vec<u64> = vec![];
    for n in groups.iter().flat_map(|g| numbers(&all[*g])) { if !changes.contains(&n) { changes.push(n); } }
    let alone = all.iter().enumerate().all(|(i, g)| groups.contains(&i) || !numbers(g).iter().any(|n| changes.contains(n)));
    let mut named: Vec<String> = vec![];
    for name in groups.iter().flat_map(|g| properties(&all[*g], data)) { if !named.contains(&name) { named.push(name); } }
    (changes, (!alone && !named.is_empty()).then_some(named))
}

/// The short form as a notes file. It names whole groups, so the page can keep every other one as it was.
fn full(said: Said, data: &Value) -> Value {
    let mut out = json!({});
    if !said.headline.is_empty() { out["headline"] = said.headline.into(); }
    if !said.summary.is_empty() { out["summary"] = said.summary.into(); }
    out["notes"] = said.notes.into_iter().map(|note| {
        let mut item = json!({ "changes": about(&note.groups, data).0, "groups": note.groups });
        if !note.title.is_empty() { item["title"] = note.title.into(); }
        if !note.say.is_empty() { item["say"] = note.say.into(); }
        if note.hide { item["hide"] = true.into(); }
        item
    }).collect();
    out
}

/// Whether every note names whole groups.
pub fn by_group(notes: &Value) -> bool {
    notes["notes"].as_array().is_some_and(|all| !all.is_empty() && all.iter().all(|n| n["groups"].is_array()))
}

/// A notes file as it always was, with letters allowed where it names changes.
fn file(text: &str, data: &Value) -> Result<Value, String> {
    let mut out: Value = serde_json::from_str(text).map_err(|e| format!("line {}: this is not valid JSON: {e}\nThe short form needs none:\na: title | what it means", e.line()))?;
    let count = data["notes"].as_array().map_or(0, Vec::len);
    let known: Vec<u64> = data["changes"].as_array().into_iter().flatten().filter_map(|c| c["n"].as_u64()).collect();
    let mut unknown: Vec<String> = vec![];
    for item in out["notes"].as_array_mut().into_iter().flatten() {
        let Some(given) = item.get("changes").cloned() else { continue };
        let given = match given { Value::Array(list) => list, one => vec![one] };
        let (mut changes, mut groups) = (vec![], vec![]);
        for one in &given {
            let word = one.as_str().map_or_else(|| one.to_string(), |s| s.trim().to_string());
            match word.parse::<u64>() {
                Ok(n) if known.contains(&n) => changes.push(n),
                _ if is_letter(&word) && place(&word) < count => groups.push(place(&word)),
                _ if is_letter(&word) => return Err(format!("There is no \"{word}\". Letters here: {}.", letters(count))),
                _ => if !unknown.contains(&word) { unknown.push(word) },
            }
        }
        if !groups.is_empty() {
            let more = about(&groups, data).0;
            if changes.is_empty() && item.get("properties").is_none() { item["groups"] = groups.into(); }
            for n in more { if !changes.contains(&n) { changes.push(n); } }
        }
        item["changes"] = changes.into();
    }
    if unknown.is_empty() {
        // Next to notes that name single changes, a group can only be said by its properties.
        if !by_group(&out) { for item in out["notes"].as_array_mut().into_iter().flatten() {
            if item["hide"] == true { return Err("\"hide\" goes with letters, in a file where every note uses letters.".into()); }
            let Some(groups) = item.as_object_mut().and_then(|i| i.remove("groups")) else { continue };
            let groups: Vec<usize> = groups.as_array().into_iter().flatten().filter_map(|g| g.as_u64().map(|g| g as usize)).collect();
            if let Some(names) = about(&groups, data).1 { item["properties"] = names.into(); }
        } }
        return Ok(out);
    }
    Err(format!("The notes file names changes that are not in this comparison: {}. {} Read the numbers from a --json run of these same two files.", unknown.join(", "),
        match (known.iter().min(), known.iter().max()) { (Some(a), Some(b)) => format!("Here they are {a} to {b}."), _ => "There are none here.".into() }))
}

/// Either form, as the notes the page takes. `data` is what was measured, before anything was said.
pub fn read(text: &str, data: &Value) -> Result<Value, String> {
    let bare: String = text.trim_start_matches('\u{feff}').lines().map(|l| if l.trim_start().starts_with("```") { "\n".into() } else { format!("{l}\n") }).collect();
    if bare.trim_start().starts_with('{') { return file(&bare, data); }
    parse(text, data["notes"].as_array().map_or(0, Vec::len)).map(|said| full(said, data))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(line: &str) -> Note { parse(line, 6).unwrap().notes.remove(0) }
    fn note(groups: &[usize], title: &str, say: &str) -> Note { Note { groups: groups.into(), title: title.into(), say: say.into(), hide: false } }

    #[test]
    fn letters_go_past_z() {
        for (at, name) in [(0, "a"), (25, "z"), (26, "aa"), (27, "ab"), (52, "ba")] { assert_eq!((letter(at).as_str(), place(name)), (name, at)); }
    }

    #[test]
    fn the_form_as_shown() {
        let said = parse("# Clearer form\na: Softer | They fade.\nb c: One step | Same scale.\nhide d\n", 6).unwrap();
        assert_eq!(said.headline, "Clearer form");
        assert_eq!(said.notes[..2], [note(&[0], "Softer", "They fade."), note(&[1, 2], "One step", "Same scale.")]);
        assert!(said.notes[2].hide && said.notes[2].groups == [3]);
    }

    #[test]
    fn loose_input() {
        for key in ["a, b:", "[a] [b]:", "A B:", "- a b:", "**a b**:", "**a, b:**", "a and b:", "* `a` `b`:", "a+b :"] {
            assert_eq!(one(&format!("{key} T | S")), note(&[0, 1], "T", "S"), "{key}");
        }
        assert_eq!(one("a: Only a sentence."), note(&[0], "", "Only a sentence."));
        assert_eq!(one("a: T — S: more"), note(&[0], "T", "S: more"));
        assert_eq!(one("a: **T** | S | more"), note(&[0], "T", "S | more"));
        assert_eq!(one("```\n\na: T | S\n  and on\n```"), note(&[0], "T", "S and on"));
        assert_eq!(one("Hide: a, b").groups, [0, 1]);
        assert_eq!(parse("# One\n# Two\na: x", 1).unwrap().summary, "Two");
    }

    #[test]
    fn what_is_wrong_and_where() {
        for (text, says) in [
            ("# x\n\nk: T | S", "line 3: there is no \"k\". Letters here: a to f."),
            ("a: T\na: U", "line 2: \"a\" is on line 1 already"),
            ("1: T", "line 1: \"1\" is a number"),
            ("b:", "b: title | what it means"),
            ("b Softer | fades", "\nb: Softer | fades"),
            ("Looks good to me", "\na: Looks good to me"),
            ("\n```\n```", "There are no notes here"),
        ] {
            let error = parse(text, 6).unwrap_err();
            assert!(error.contains(says), "{text}: {error}");
        }
    }

    fn measured() -> Value {
        json!({ "changes": [
            { "n": 1, "details": [{ "property": "Gap", "before": "8", "after": "9px" }, { "property": "Border color", "before": "rgb(0, 0, 0)", "after": "#ffffff" }] },
            { "n": 2, "details": [{ "property": "Border color", "before": "#000000", "after": "#ffffff" }] },
            { "n": 3, "details": [] }],
          "notes": [
            { "kind": "changed", "title": "Border colour", "everywhere": true, "rows": [{ "property": "", "before": "#000000", "after": "#ffffff" }], "changes": [1, 2] },
            { "kind": "changed", "title": "Form", "rows": [{ "property": "Gap", "before": "8", "after": "9px" }], "changes": [1] },
            { "kind": "added", "title": "Button", "rows": [], "changes": [3] }] })
    }

    #[test]
    fn a_group_takes_only_what_is_its_own() {
        let out = read("a: Softer\nc: New | Why", &measured()).unwrap();
        assert_eq!(out["notes"], json!([{ "changes": [1, 2], "groups": [0], "say": "Softer" }, { "changes": [3], "groups": [2], "title": "New", "say": "Why" }]));
        let mixed = read(r#"{"notes":[{"changes":["a"],"say":"S"},{"changes":[3],"say":"T"}]}"#, &measured()).unwrap();
        assert_eq!(mixed["notes"][0], json!({ "changes": [1, 2], "say": "S", "properties": ["Border color"] }));
    }

    #[test]
    fn a_notes_file_is_kept_as_it_is() {
        let text = r#"{"headline":"H","notes":[{"changes":[1,2],"say":"S","values":false,"closeUp":true}],"rest":"hide"}"#;
        assert_eq!(read(text, &measured()).unwrap(), serde_json::from_str::<Value>(text).unwrap());
        assert_eq!(read("```json\n{\"notes\":[{\"changes\":[\"b\"],\"say\":\"S\"}]}\n```", &measured()).unwrap()["notes"][0]["groups"], json!([1]));
        assert!(read(r#"{"notes":[{"changes":[9]}]}"#, &measured()).unwrap_err().contains("not in this comparison: 9. Here they are 1 to 3."));
        assert!(read("{\"notes\":\n[,]}", &measured()).unwrap_err().starts_with("line 2: this is not valid JSON"));
    }
}
