//! What is said to the agent and what it says back. The words themselves, and the reading of its lines, are in words.js:
//! it runs in the finished page to see what is there, and here by itself for everything else.
use rquickjs::{CatchResultExt, Context, Runtime};
use serde_json::{Value, json};

use crate::{Failure, wrong};

pub const WORDS: &str = include_str!("words.js");

/// What to ask a finished page: `asks` is an expression, and its answer comes back as JSON.
pub fn asking(asks: &str) -> String { format!("{WORDS}\nJSON.stringify({asks})") }

/// Runs one function of words.js. What is wrong with the input is thrown there as { stop: "..." }.
pub fn call(name: &str, args: &[&Value]) -> Result<Value, Failure> {
    let args: Vec<String> = args.iter().map(|a| a.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")).collect();
    let script = format!("{WORDS}\n(() => {{ try {{ return JSON.stringify({{ ok: Words.{name}({}) ?? null }}); }} catch (error) {{ if (error && error.stop) return JSON.stringify(error); throw error; }} }})()", args.join(", "));
    let runtime = Runtime::new().map_err(|e| e.to_string())?;
    runtime.set_max_stack_size(16 << 20);
    let context = Context::full(&runtime).map_err(|e| e.to_string())?;
    let out = context.with(|c| c.eval::<String, _>(script).catch(&c).map_err(|e| format!("words: {e}")))?;
    let mut out: Value = serde_json::from_str(&out).map_err(|e| format!("words: {e}"))?;
    if let Some(says) = out["stop"].as_str() { return Err(wrong(says)); }
    Ok(out["ok"].take())
}

/// The same, where the answer is something to print.
pub fn say(name: &str, args: &[&Value]) -> Result<String, Failure> { Ok(call(name, args)?.as_str().unwrap_or_default().into()) }

/// A file's name as a shell takes it.
pub fn shell(path: &std::path::Path) -> String { say("shell", &[&json!(path)]).unwrap_or_else(|_| path.display().to_string()) }

/// The width a page gives itself in its own style, if it does.
pub fn width(html: &str) -> Option<u32> { call("width", &[&json!(html)]).ok()?.as_u64().map(|w| w as u32) }

/// Reads what came in against what was measured. `today`: as the scripts take it, with nothing asked that nobody wrote.
pub fn read(text: &str, state: &Value, today: bool, again: bool) -> Result<Value, Failure> {
    let bare: String = text.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim_start().starts_with("```")).collect::<Vec<_>>().join("\n");
    let error = serde_json::from_str::<Value>(&bare).err().map(|e| e.to_string());
    call("read", &[&json!(text), state, &json!({ "today": today, "again": again, "wrong": error })])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six groups of one change each, and a seventh over the first two: a border colour next to a gap.
    fn state() -> Value {
        let change = |n: u64, property: &str, before: &str, after: &str| json!({ "n": n, "details": [{ "property": property, "before": before, "after": after }] });
        let group = |id: &str, n: &[u64], property: &str, before: &str, after: &str, warn: &[&str]| json!({ "id": id, "title": "Thing", "n": n, "warn": warn, "hint": [], "rows": [{ "property": property, "before": before, "after": after }],
            "pairs": n.iter().map(|n| (n.to_string(), json!([property]))).collect::<serde_json::Map<_, _>>() });
        let mut both = change(1, "Border color", "#000000", "#ffffff");
        both["details"].as_array_mut().unwrap().push(json!({ "property": "Gap", "before": "8", "after": "9px" }));
        json!({ "data": { "changes": [both, change(2, "Border color", "#000000", "#ffffff"), change(3, "Radius", "4", "8px"), change(4, "Text", "a", "b"), change(5, "Weight", "400", "500")] },
            "look": { "lines": ["a  Thing: gap 8px -> 9px"], "loose": [], "page": "Pay 120 now", "groups": [
                group("a", &[1, 2], "Border color", "#000000", "#ffffff", &["the edge is fainter: contrast on white 3.1 -> 1.2"]),
                group("b", &[1], "Gap", "8", "9px", &[]), group("c", &[3], "Radius", "4", "8px", &[]), group("d", &[4], "Text", "a", "b", &["facts changed: 3 -> 4"]), group("e", &[5], "Weight", "400", "500", &[])] } })
    }
    fn heard(text: &str) -> Value { read(text, &state(), false, false).unwrap_or_else(|e| panic!("{text}: {}", e.says)) }
    fn item(text: &str) -> Value { heard(text)["said"]["items"][0].clone() }

    #[test]
    fn letters_go_past_z() {
        for (at, name) in [(0, "a"), (25, "z"), (26, "aa"), (27, "ab"), (52, "ba")] { assert_eq!(call("letter", &[&json!(at)]).unwrap(), name); }
    }

    #[test]
    fn loose_input() {
        for key in ["a, b:", "[a, b]:", "A B:", "- a b:", "**a b**:", "**a, b:**", "a and b:", "* `a` `b`:", "a+b :", "a & b)", "a - b:"] {
            assert_eq!(item(&format!("{key} T | S"))["refs"], json!(["a", "b"]), "{key}");
        }
        for (text, title, say, check) in [
            ("a: T | S", "T", "S", false), ("a: T — S: more", "T", "S: more", false), ("a: **T** | S | more", "T", "S | more", false), ("a: Short words", "Short words", "", false),
            ("a: Only a sentence.", "", "Only a sentence.", false), ("a?: T | S?", "T", "S?", true), ("a ?: T | S", "T", "S. Was this intended?", true), ("a? T", "T", "Was this intended?", true),
            ("```\n\na: T | S\n  and on\nby 4. Then more\n```", "T", "S and on by 4. Then more", false),
        ] { let one = item(text); assert_eq!((one["title"].as_str(), one["say"].as_str(), one["check"].as_bool()), (Some(title), Some(say), Some(check)), "{text}"); }
        assert_eq!(item("a - c: x")["refs"], json!(["a", "b", "c"]));
        assert_eq!(item("4, 5: x")["refs"], json!([4, 5]));
        let said = heard("# One | Two\nHide: b, c\nhide d it only moved\nzoom e")["said"].clone();
        assert_eq!((&said["headline"], &said["summary"], &said["hide"], &said["zoom"]), (&json!("One"), &json!("Two"), &json!(["b", "c", "d"]), &json!(["e"])));
        assert_eq!(heard("# One\n# Two")["said"]["summary"], "Two");
    }

    #[test]
    fn what_is_wrong_and_where() {
        for (text, says) in [
            ("# x\n\nk: T | S", "line 3: there is no \"k\". The differences here are a to e."), ("99: T", "there is no \"99\""), ("a:", "line 1: \"a:\" says nothing. Write it as\n  a: short title | what it means"),
            ("Looks good to me", "names no difference. Start it with the letters it is about:\n  a: Looks good to me"), ("\n```\n```", "Nothing to draw."), ("{\"notes\":\n[,]}", "line 2"), (r#"{"notes":[{"changes":[9]}]}"#, "note 1: there is no \"9\""),
        ] { let error = read(text, &state(), false, false).unwrap_err(); assert!(error.code == 1 && error.says.contains(says), "{text}: {}", error.says); }
    }

    #[test]
    fn a_later_line_replaces_only_its_letters() {
        let mut now = state();
        now["said"] = heard("# H\nb c: Room | More.\na: Soft | Fades.\nhide d")["said"].clone();
        let next = read("b?: Gap | Meant?\nd: Words", &now, false, false).unwrap();
        assert_eq!(next["said"]["headline"], "H");
        let lines: Vec<String> = next["said"]["items"].as_array().unwrap().iter().map(|i| format!("{} {}", i["refs"], i["title"].as_str().unwrap())).collect();
        assert_eq!((lines.join("; ").replace('"', ""), next["said"]["hide"].clone()), ("[c] Room; [a] Soft; [b] Gap; [d] Words".into(), json!([])));
        assert_eq!(read("clear\nc: x", &now, false, false).unwrap()["said"]["items"].as_array().unwrap().len(), 1);
        assert_eq!(read("clear a", &now, false, false).unwrap()["auto"], json!(["a"]));
    }

    #[test]
    fn what_nobody_spoke_about_is_asked() {
        assert_eq!(heard("b: x")["auto"], json!(["a"]));
        assert_eq!(heard("b: x")["notes"]["notes"][1], json!({ "changes": [1, 2], "groups": [0], "title": "Thing", "say": "The edge is fainter: contrast on white 3.1 → 1.2. Was this intended?", "check": true }));
        for text in ["a: x", "hide a", "2: x", "1: x", r#"{"notes":[{"changes":["a"],"say":"x"}]}"#, r#"{"notes":[],"rest":"hide"}"#] { assert_eq!(heard(text)["auto"], json!([]), "{text}"); }
        assert_eq!(heard("zoom a")["auto"], json!(["a"]));
    }

    #[test]
    fn a_group_takes_only_what_is_its_own() {
        assert_eq!(heard("a: Soft\nhide b")["notes"]["notes"], json!([{ "changes": [1, 2], "groups": [0], "title": "Soft" }, { "changes": [1], "groups": [1], "hide": true }]));
        assert_eq!(heard("a: Soft\n3: New")["notes"]["notes"], json!([{ "changes": [1, 2], "properties": ["Border color"], "title": "Soft" }, { "changes": [3], "title": "New" }]));
    }

    #[test]
    fn a_notes_file_is_kept_as_it_is() {
        let text = r#"{"headline":"H","notes":[{"changes":[1,2],"title":"T","say":"S","properties":["Gap"],"values":false,"closeUp":2},{"changes":[3],"closeUp":true}],"rest":"hide"}"#;
        assert_eq!(read(text, &state(), true, false).unwrap()["notes"], serde_json::from_str::<Value>(text).unwrap());
        assert_eq!(heard(r#"{"notes":[{"changes":["a"],"say":"S","check":true}]}"#)["notes"]["notes"][0], json!({ "changes": [1, 2], "groups": [0], "say": "S", "check": true }));
    }

    /// What was said before is not told again, nor found fault with again. With nothing new, all of it is told.
    #[test]
    fn what_was_said_before_is_short() {
        let mut now = state();
        now["said"] = heard("# H\nb: Gap | Made to improve it\nc: Corner | Rounder")["said"].clone();
        let how = json!({ "clash": [], "words": "Made to improve it Rounder Softer The edge is fainter: contrast on white 3.1 → 1.2. Was this intended?" });
        let told = |text: &str| say("drawn", &[&now, &read(text, &now, false, false).unwrap(), &how, &json!("/x.png")]).unwrap();
        assert_eq!(told("c: Corner | Softer"), "Drawn: /x.png\n  (kept from before: the headline, b, a)\n  (values only: d e)\nDone. Checked: nothing overlaps and all your words are there in full.\n");
        let all = say("drawn", &[&now, &read("", &now, false, true).unwrap(), &how, &json!("/x.png")]).unwrap();
        assert!(all.contains("added by the tool: ? Thing") && all.contains("Done."), "{all}");
    }

    /// The notes that name letters are told apart: they keep the values where another note is about the same element.
    #[test]
    fn a_letter_keeps_its_values() {
        assert_eq!(heard("1: Number\nb: Letter")["notes"]["once"], json!([1]));
        assert!(read(r#"{"notes":[{"changes":[1]}]}"#, &state(), true, false).unwrap()["notes"]["once"].is_null());
    }

    #[test]
    fn what_is_worth_fixing() {
        for (text, says) in [
            ("a: Soft | To improve it", "\"To improve\" is a reason"), ("c: Corner | It is sharper", "says \"sharper\", but it was measured going the other way"), ("c: 77 now", "\"77\" is neither measured"), ("a: x | Is it fine?", "(a asks something, so it is drawn as a check)"),
            ("b: x", "a: you said nothing about its !"), ("a: x", "no headline yet"), ("# Pay 120 now\na?: Edge | Too faint?", "the headline leaves out what you ask in a?"), ("a: x | one two three four five six seven eight nine ten one two three four five six seven eight nine ten one two three four five", "25 words"),
        ] { let heard = heard(text); let out = say("drawn", &[&state(), &heard, &json!({ "clash": [], "words": "" }), &json!("/x.png")]).unwrap(); assert!(out.contains(says), "{text}: {out}"); }
        let heard = heard("# Pay 120 now, faint edge\na?: Edge | Too faint?\nc: Rounder by 4");
        let out = say("drawn", &[&state(), &heard, &json!({ "clash": [], "words": "Too faint?" }), &json!("/x.png")]).unwrap();
        assert_eq!(out, "Drawn: /x.png\n  (values only: b d e)\nDone. Checked: nothing overlaps and all your words are there in full.\n");
    }
}
