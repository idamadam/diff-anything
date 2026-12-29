//! The short list that is printed: one line for each difference, named by a letter.
use serde_json::Value;

use crate::notes::letter;

const LONG: usize = 60;

fn text<'a>(value: &'a Value, key: &str) -> &'a str { value[key].as_str().unwrap_or("") }
fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] { value[key].as_array().map(Vec::as_slice).unwrap_or(&[]) }
fn holds(group: &Value, n: &Value) -> bool { list(group, "changes").contains(n) }

fn lower(words: &str) -> String {
    let mut all = words.chars();
    all.next().map_or(String::new(), |c| c.to_lowercase().chain(all).collect())
}

/// Every rgb() in a value as hex.
pub fn colours(value: &str) -> String {
    let (mut out, mut rest) = (String::new(), value);
    while let Some(at) = rest.find("rgb") {
        let Some((inside, after)) = rest[at..].split_once('(').and_then(|(_, r)| r.split_once(')')) else { break };
        let parts: Vec<f64> = inside.split([',', ' ', '/']).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
        out.push_str(&rest[..at]);
        match parts[..] {
            [r, g, b] => out += &format!("#{:02x}{:02x}{:02x}", r as u8, g as u8, b as u8),
            [r, g, b, a] => out += &format!("#{:02x}{:02x}{:02x}{:02x}", r as u8, g as u8, b as u8, (a * 255.0).round() as u8),
            _ => out += &rest[at..rest.len() - after.len()],
        }
        rest = after;
    }
    out + rest
}

/// Words cut at a word, so that they say which one it is.
fn short(words: &str, most: usize) -> String {
    let all: Vec<&str> = words.trim_end_matches('…').split_whitespace().collect();
    let mut out = String::new();
    for word in &all {
        if !out.is_empty() && out.chars().count() + 1 + word.chars().count() > most { return out.trim_end_matches([',', '.', ';', ':']).to_string() + "..."; }
        if !out.is_empty() { out.push(' '); }
        out.push_str(word);
    }
    if out.chars().count() > most { out = out.chars().take(most - 3).collect::<String>() + "..."; } else if words.ends_with('…') { out += "..."; }
    out
}

/// Two versions of some words, each cut down to what changed when they are long.
fn around(before: &str, after: &str) -> (String, String) {
    let (a, b): (Vec<&str>, Vec<&str>) = (before.split_whitespace().collect(), after.split_whitespace().collect());
    if before.chars().count().max(after.chars().count()) <= LONG { return (a.join(" "), b.join(" ")); }
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    let cut = |all: &[&str]| {
        let (from, to) = (start.saturating_sub(3), (all.len() - end + 2).min(all.len()));
        let middle = all[from..to].join(" ");
        let said = short(&middle, LONG);
        let whole = said == middle;
        format!("{}{said}{}", if from > 0 { "..." } else { "" }, if whole && to < all.len() { "..." } else { "" })
    };
    (cut(&a), cut(&b))
}

fn words(before: &str, after: &str) -> String {
    match around(before, after) {
        (a, b) if a.is_empty() => format!("added \"{b}\""),
        (a, b) if b.is_empty() => format!("removed \"{a}\""),
        (a, b) => format!("\"{a}\" -> \"{b}\""),
    }
}

/// One measured value, with its unit on both sides.
fn row(row: &Value, group: &Value, data: &Value) -> String {
    let name = lower(text(row, "property")).replace("color", "colour");
    if name == "copy rewritten" {
        let change = list(data, "changes").iter().find(|c| holds(group, &c["n"]));
        return change.map_or(name, |c| format!("rewritten, {}", words(text(&c["before"], "text"), text(&c["after"], "text"))));
    }
    if row["before"].is_null() && row["after"].is_null() { return name; }
    let (before, after) = (text(row, "before"), text(row, "after"));
    if row["text"] == true { return words(before, after); }
    let side = |value: &str, other: &str, gradient: &str| {
        let stops: Vec<&str> = list(&row[gradient], "stops").iter().filter_map(Value::as_str).collect();
        if !stops.is_empty() { return format!("gradient {}", stops.join(" to ")); }
        let unit = other.rsplit(' ').next().unwrap_or("").trim_start_matches(|c: char| c.is_ascii_digit() || "+-.".contains(c));
        let bare = !value.is_empty() && value.chars().all(|c| c.is_ascii_digit() || " +-.".contains(c));
        if value.is_empty() { "none".into() }
        else if bare && other.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c)) { value.split(' ').map(|v| format!("{v}{unit}")).collect::<Vec<_>>().join(" ") }
        else { colours(value) }
    };
    let values = format!("{} -> {}", side(before, after, "beforeGradient"), side(after, before, "afterGradient"));
    [name.as_str(), text(row, "side"), &values].iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

fn rows(group: &Value, data: &Value) -> String {
    list(group, "rows").iter().map(|r| row(r, group, data)).collect::<Vec<_>>().join("; ")
}

/// Which thing it is: its name, how many, and the words on it.
fn name(group: &Value, data: &Value) -> String {
    let count = group["count"].as_u64().filter(|n| *n > 1).map(|n| format!(" x{n}")).unwrap_or_default();
    let title = text(group, "title");
    if group["everywhere"] == true {
        let on = text(group, "on").replace('×', "x");
        return format!("{title}, on {on}{}", if on.contains(" x") || on.contains(',') { "" } else { &count });
    }
    let kind = text(group, "kind");
    let members: Vec<&Value> = list(data, "changes").iter().filter(|c| holds(group, &c["n"])).collect();
    let mut quotes: Vec<String> = vec![];
    if !text(group, "quote").is_empty() && count.is_empty() { quotes.push(short(text(group, "quote"), LONG)); }
    else if !count.is_empty() || kind != "changed" {
        for change in &members {
            let one = if change["after"].is_object() { &change["after"] } else { &change["before"] };
            let said = short(text(one, "text"), if count.is_empty() { LONG } else { 32 });
            if !said.is_empty() && !quotes.contains(&said) { quotes.push(said); }
        }
    }
    // The new words are on the line already.
    if list(group, "rows").iter().any(|r| r["text"] == true && text(r, "after").starts_with(quotes.first().map_or("\0", |q| q.trim_end_matches("...")))) { quotes.clear(); }
    let more = quotes.len().saturating_sub(3);
    let mut quoted = quotes.iter().take(3).map(|q| format!("\"{q}\"")).collect::<Vec<_>>().join(", ");
    if more > 0 { quoted += &format!(" and {more} more"); }
    if !count.is_empty() && !quoted.is_empty() { quoted = format!("({quoted})"); }
    let what = if title.is_empty() && (quoted.is_empty() || !count.is_empty()) { "Text" } else { title };
    let inside = match text(group, "inside") { "" => String::new(), i => format!("in {i}") };
    let whole = [format!("{what}{count}"), quoted, inside].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    match kind { "added" => format!("Added: {whole}"), "removed" => format!("Removed: {whole}"), _ => whole }
}

fn line(group: &Value, data: &Value) -> String {
    match rows(group, data) { r if r.is_empty() => name(group, data), r => format!("{}: {r}", name(group, data)) }
}

/// What to look at twice, each with the group it is about, if it is about one.
fn warnings(groups: &[Value], data: &Value) -> Vec<(Option<usize>, String)> {
    let mut out: Vec<(Option<usize>, String, usize)> = vec![];
    let home = |n: &Value, fits: &dyn Fn(&Value) -> bool| {
        let near = |g: &&Value| holds(g, n);
        groups.iter().position(|g| near(&g) && list(g, "rows").iter().any(fits))
            .or_else(|| groups.iter().position(|g| near(&g) && g["everywhere"] != true)).or_else(|| groups.iter().position(|g| near(&g)))
    };
    let mut add = |at: Option<usize>, says: String| match out.iter_mut().find(|o| o.0 == at && o.1 == says) { Some(o) => o.2 += 1, None => out.push((at, says, 1)) };
    // Many that are harder to read are said once, by the worst of them.
    let mut faint: Vec<(Option<usize>, &Value, usize)> = vec![];
    for item in list(data, "check") {
        let (why, from, to) = (text(item, "why"), text(item, "from"), text(item, "to"));
        let fact = why.starts_with("A fact");
        let at = home(&item["n"], &|r| if fact { r["text"] == true || text(r, "property").starts_with("Copy") } else { r["color"] == true });
        let shown = at.is_some_and(|g| { let line = line(&groups[g], data); let start = |t: &str| t.chars().take(24).collect::<String>(); line.contains(&start(from)) && line.contains(&start(to)) });
        if fact { add(at, if shown { "a fact changed".into() } else { format!("a fact changed: {}", words(from, to)) }); continue; }
        let least = |i: &Value| text(i, "to").parse::<f64>().unwrap_or(0.0);
        match faint.iter_mut().find(|f| f.0 == at && text(f.1, "why") == why) {
            Some(f) => { f.2 += 1; if least(item) < least(f.1) { f.1 = item; } }
            None => faint.push((at, item, 1)),
        }
    }
    for (at, item, many) in faint {
        let why = lower(text(item, "why")).replace(" against what is behind it", "");
        let which = if many > 1 { format!(" on {many}, worst \"{}\"", short(text(item, "what"), 32)) } else if at.is_some_and(|g| groups[g]["count"].is_null()) { String::new() } else { format!(" on \"{}\"", short(text(item, "what"), 32)) };
        add(at, format!("{why}{which}: {} -> {}", text(item, "from"), text(item, "to")));
    }
    for item in list(data, "broke") {
        let at = home(&item["change"], &|r| ["Font size", "Weight", "Copy", "Padding", "Width"].contains(&text(r, "property")));
        let what = if at.is_some_and(|g| groups[g]["count"].is_null()) { String::new() } else { short(text(item, "what"), LONG) };
        let says = lower(text(item, "says")).replace('→', "->");
        add(at, if what.is_empty() { says } else { format!("\"{what}\": {says}") });
    }
    out.into_iter().map(|(at, says, n)| (at, if n > 1 { format!("{says} (x{n})") } else { says })).collect()
}

fn listed(lines: &[(String, String)], groups: &[Value], data: &Value) -> String {
    let wide = lines.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let warned = warnings(groups, data);
    let mut out = String::new();
    for (i, (key, line)) in lines.iter().enumerate() {
        out += &format!("{key:wide$}  {line}\n");
        for (_, says) in warned.iter().filter(|(at, _)| *at == Some(i)) { out += &format!("{:wide$}  ! {says}\n", ""); }
    }
    for (_, says) in warned.iter().filter(|(at, _)| at.is_none()) { out += &format!("! {says}\n"); }
    out
}

fn quoted(path: &str) -> String {
    if path.chars().all(|c| c.is_alphanumeric() || "/._-+@%,~".contains(c)) { path.into() } else { format!("'{}'", path.replace('\'', "'\\''")) }
}

/// What was found, and how to say what it means.
pub fn found(data: &Value, picture: &str) -> String {
    let groups = list(data, "notes");
    let pushed = data["consequences"].as_u64().unwrap_or(0);
    let large = if data["truncated"] == true { "The page is too large: some elements were not compared.\n" } else { "" };
    if groups.is_empty() && pushed == 0 { return format!("No visible difference.\n{large}"); }
    let lines: Vec<_> = groups.iter().enumerate().map(|(i, g)| (letter(i), line(g, data))).collect();
    let mut out = format!("{} difference{}. Picture: {picture}\n{}", groups.len(), if groups.len() == 1 { "" } else { "s" }, listed(&lines, groups, data));
    if pushed > 0 { out += &format!("Not listed: {pushed} thing{} that only moved because of these.\n", if pushed == 1 { "" } else { "s" }); }
    out += large;
    if !groups.is_empty() {
        out += &format!("\nNow say what they mean, and the picture is redrawn with your words:\ndiff-anything annotate {} <<'END'\n# one line for the whole change\na: title | what it means, or what to check\n", quoted(picture));
        if groups.len() > 2 { out += "b c: one title for differences that are one decision | why\n"; }
        out += "END\n";
    }
    out
}

/// What is on the picture now that something has been said. `measured` is from before, and has the letters.
pub fn drawn(data: &Value, measured: &Value, notes: &Value, picture: &str) -> String {
    let groups = list(data, "notes");
    let shown: Vec<&Value> = list(notes, "notes").iter().filter(|n| n["hide"] != true && ["title", "say", "ask", "properties", "values"].iter().any(|k| !n[*k].is_null()) && !list(n, "changes").is_empty()).collect();
    let mut written = shown.iter();
    let lines: Vec<_> = groups.iter().map(|group| {
        if group["written"] == true {
            let key = written.next().map(|n| list(n, "groups").iter().filter_map(|g| g.as_u64().map(|g| letter(g as usize))).collect::<Vec<_>>().join(" ")).filter(|k| !k.is_empty());
            let said: Vec<String> = [if text(group, "title").is_empty() { String::new() } else { name(&with_title(group), data) }, text(group, "say").into()].into_iter().filter(|p| !p.is_empty()).collect();
            let values = match rows(group, data) { r if r.is_empty() => r, r => format!(" ({r})") };
            return (key.unwrap_or_else(|| "-".into()), format!("{}{values}", said.join(": ")));
        }
        let from = list(measured, "notes").iter().position(|m| m["title"] == group["title"] && m["kind"] == group["kind"] && m["everywhere"] == group["everywhere"]
            && list(group, "changes").iter().all(|n| holds(m, n)) && list(group, "rows").iter().all(|r| list(m, "rows").contains(r)));
        (from.map_or("-".into(), letter), line(group, data))
    }).collect();
    let mut out = format!("Picture: {picture}\n");
    if !text(notes, "headline").is_empty() { out += &format!("# {}\n", text(notes, "headline")); }
    if !text(notes, "summary").is_empty() { out += &format!("# {}\n", text(notes, "summary")); }
    out += &listed(&lines, groups, data);
    for lost in list(data, "closeUpsNotShown") {
        let which: Vec<String> = list(lost, "changes").iter().map(Value::to_string).collect();
        out += &format!("! no close-up of change {}: {}\n", which.join(", "), text(lost, "why"));
    }
    out
}

/// A written title stands alone: the kind of change and the words on it are not said twice.
fn with_title(group: &Value) -> Value {
    let mut out = group.clone();
    out["kind"] = "changed".into();
    if let Some(all) = out.as_object_mut() { all.remove("quote"); all.remove("inside"); all.insert("changes".into(), Value::Array(vec![])); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn said(group: Value) -> String { line(&group, &json!({ "changes": [] })) }

    #[test]
    fn values_read_alike_on_both_sides() {
        assert_eq!(said(json!({ "kind": "changed", "title": "Form", "rows": [{ "property": "Gap", "before": "16", "after": "18px" }, { "property": "Padding", "side": "left", "before": "7px 12px", "after": "0" }] })), "Form: gap 16px -> 18px; padding left 7px 12px -> 0px");
        assert_eq!(said(json!({ "kind": "changed", "title": "Card", "rows": [{ "property": "Border color", "before": "rgb(1, 2, 255) rgba(0, 0, 0, 0.5)", "after": "", "color": true }] })), "Card: border colour #0102ff #00000080 -> none");
        assert_eq!(said(json!({ "kind": "added", "title": "Button", "quote": "Go", "rows": [] })), "Added: Button \"Go\"");
    }

    #[test]
    fn long_words_are_cut_around_what_changed() {
        let (a, b) = around("We will send a confirmation link to this address within one hour of signing up", "We will send a confirmation link to this address within two days of signing up");
        assert_eq!((a.as_str(), b.as_str()), ("...this address within one hour of signing...", "...this address within two days of signing..."));
    }
}
