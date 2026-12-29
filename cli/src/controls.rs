//! Form controls, and the few other elements that a browser draws by itself: a closed dropdown with its choice and its
//! arrow, ticks, bars, the words in an empty field, the line round a fieldset. What they measure and say is put on the
//! page in CSS, as in `fit.rs`; how they look is put there only for the picture, so that nobody who asks sees it.
//! It goes by Chrome on Linux and Windows. Chrome on a Mac draws some of them another way, which is not copied here.

use crate::dom::{DENSITY, Pages, html_name, text_of, value_of};
use crate::fit::{Fix, Work};
use blitz_dom::{BaseDocument, Node, NodeId, node::SpecialElementData};
use kurbo::Affine;
use std::collections::HashMap;

/// What a browser's own style sheet says about them.
pub const DEFAULTS: &str = "\
button,input[type=button],input[type=submit],input[type=reset]{border:2px outset rgb(0,0,0);border-radius:0;color:rgb(0,0,0);background-color:rgb(239,239,239)}\
input,input[type=date],input[type=time],input[type=datetime-local],input[type=month],input[type=week]{border:2px inset rgb(118,118,118)}\
textarea{display:inline-block;border:1px solid rgb(118,118,118);padding:2px;font-size:13.3333px;font-family:monospace;white-space:pre-wrap;overflow-wrap:break-word}\
input[type=date],input[type=time],input[type=datetime-local],input[type=month],input[type=week]{font-family:monospace;padding:0 0 0 1px}\
\
input[type=checkbox],input[type=radio],input[type=range],input[type=file],input[type=image]{border:0;background-color:transparent}input[type=radio]{border-radius:50%}\
input[type=range]{background-color:rgb(255,255,255);color:rgb(157,150,142);padding:0}\
input[type=file]{padding:0;white-space:pre}input[type=search]{box-sizing:border-box}\
input[type=color]{box-sizing:border-box;width:50px;height:27px;padding:1px 2px;border:1px solid rgb(0,0,0);background-color:rgb(239,239,239)}\
select{overflow-x:clip;overflow-y:clip;display:inline-block;box-sizing:border-box;align-items:center;white-space:pre;border:1px solid rgb(118,118,118);border-radius:0;color:rgb(0,0,0);background-color:rgb(239,239,239)}\
select:is([multiple],[size]:not([size=\"0\"],[size=\"1\"])){align-items:flow-start;white-space:nowrap;border-radius:2px;background-color:rgb(255,255,255);vertical-align:text-bottom;overflow-x:hidden;overflow-y:hidden}\
select:is([multiple],[size]:not([size=\"0\"],[size=\"1\"])) :is(option,optgroup){display:block}\
option{padding:0 2px 1px;min-height:1.2em;white-space:nowrap}optgroup{display:none;font-weight:bold}optgroup>option{font-weight:normal;padding-left:20px}\
option[hidden],datalist{display:none!important}\
progress,meter{display:inline-block;box-sizing:border-box;width:10em;height:1em;vertical-align:-0.2em}meter{width:5em}\
mark{background-color:rgb(255,255,0);color:rgb(0,0,0)}q::before{content:\"\u{201c}\"}q::after{content:\"\u{201d}\"}q q::before{content:\"\u{2018}\"}q q::after{content:\"\u{2019}\"}\
ol[type=a s]{list-style-type:lower-alpha}ol[type=A s]{list-style-type:upper-alpha}ol[type=i s]{list-style-type:lower-roman}ol[type=I s]{list-style-type:upper-roman}\
table[border]:not([border=\"0\"]){border:1px outset rgb(128,128,128)}table[border]:not([border=\"0\"])>*>tr>:is(td,th){border:1px inset rgb(128,128,128)}fieldset{border-color:rgb(239,239,239)}legend{width:fit-content}\
button,input,select,textarea,progress,meter{appearance:auto}input[type=file],input[type=image],input[type=hidden]{appearance:none}input{overflow-x:clip;overflow-y:clip}\
:is(input,textarea):is(:disabled,fieldset[disabled] *){color:rgb(84,84,84);background-color:rgba(239,239,239,0.3);border-color:rgba(118,118,118,0.3)}\
input:is([type=checkbox],[type=radio],[type=range],[type=file]):is(:disabled,fieldset[disabled] *){background-color:transparent}\
input[type=color]:disabled,:is(button,input[type=button],input[type=submit],input[type=reset]):is(:disabled,fieldset[disabled] *){color:rgba(16,16,16,0.3);background-color:rgba(239,239,239,0.3);border-color:rgba(118,118,118,0.3)}\
select:is(:disabled,fieldset[disabled] *){color:rgb(128,128,128);border-color:rgba(118,118,118,0.3)}option[disabled]{color:rgb(128,128,128)}\
select:is([multiple],[size]:not([size=\"1\"])) :is(option,optgroup){line-height:normal}";

/// The parts of a control that a page can style by name, and the short names they go by here.
const PARTS: [(&str, &str); 14] = [
    ("placeholder", "words"), ("-webkit-input-placeholder", "words"), ("-webkit-progress-bar", "bar"), ("-webkit-progress-value", "value"),
    ("-webkit-meter-bar", "bar"), ("-webkit-meter-optimum-value", "value"), ("-webkit-slider-runnable-track", "bar"), ("-webkit-slider-thumb", "value"),
    ("-webkit-details-marker", "marker"), ("marker", "marker"), ("file-selector-button", "button"), ("-webkit-file-upload-button", "button"),
    ("-webkit-calendar-picker-indicator", "icon"), ("first-letter", "letter"),
];

/// The properties that the engine does not read.
const NAMES: [&str; 17] = ["-webkit-line-clamp", "-webkit-box-orient", "accent-color", "field-sizing", "resize", "break-inside", "break-after", "break-before", "page-break-inside", "page-break-after", "page-break-before", "-webkit-column-break-inside", "column-rule", "column-rule-width", "column-rule-style", "column-rule-color", "column-fill"];

/// What the engine does not read of a page's style sheets, said over again in properties of our own: `accent-color`,
/// `field-sizing`, `resize`, `-webkit-line-clamp`, and everything said about a part of a control. Which rule wins is then for the engine to work out.
fn echo(css: &str, names: &mut Vec<String>) -> String {
    let (mut out, mut at) = (String::new(), 0);
    while let Some(end) = until(css, at, &['{', ';']) {
        let (head, more) = (css[at..end].trim(), css[end..].starts_with('{'));
        if !more {
            if head.starts_with("@layer") { out.push_str(&format!("{head};")); }
            at = end + 1;
            continue;
        }
        let close = until(css, end + 1, &['}']).unwrap_or(css.len());
        let body = &css[end + 1..close];
        at = (close + 1).min(css.len());
        if head.starts_with('@') {
            if ["@media", "@supports", "@layer", "@container"].iter().any(|own| head.starts_with(own)) {
                let inside = echo(body, names);
                if !inside.is_empty() { out.push_str(&format!("{head}{{{inside}}}")); }
            }
            continue;
        }
        // A name that a browser does not know undoes the whole rule.
        if head.contains("::-moz-") || head.contains("::-ms-") { continue; }
        let said: Vec<(&str, &str)> = split(body, ';').into_iter().filter_map(|one| one.split_once(':')).map(|(name, value)| (name.trim(), value.trim())).filter(|(name, _)| !name.contains(['{', '&', ' '])).collect();
        for one in split(head, ',') {
            // The one of them that can be written with a single colon.
            let one = one.trim().strip_suffix(":first-letter").map_or(one.trim().to_string(), |own| format!("{}::first-letter", own.trim_end_matches(':')));
            let one = one.as_str();
            let part = one.rsplit_once("::").and_then(|(base, name)| PARTS.iter().find(|(own, _)| *own == name).map(|(_, short)| (base.trim_end_matches(' '), *short, base.ends_with(' '))));
            let mut rule = String::new();
            for (name, value) in &said {
                let own = match (part, *name) {
                    (Some((_, short, _)), name) if !name.starts_with("--") => format!("{short}-{name}"),
                    (None, name) if NAMES.contains(&name) => name.to_string(),
                    _ => continue,
                };
                rule.push_str(&format!("--da-{own}:{value};"));
                if !names.contains(&own) { names.push(own); }
            }
            if !rule.is_empty() {
                let to = part.map_or(one.to_string(), |(base, _, apart)| if base.is_empty() { "*".into() } else if apart || base.ends_with(['>', '+', '~']) { format!("{base} *") } else { base.into() });
                out.push_str(&format!("{to}{{{rule}}}"));
            }
        }
    }
    out
}

/// Where the first of some characters is that is not in a string, a comment or brackets.
pub fn until(css: &str, from: usize, wanted: &[char]) -> Option<usize> {
    let (mut deep, mut quote, mut skip) = (0i32, None, 0);
    for (at, c) in css.get(from..)?.char_indices() {
        if at < skip { continue; }
        match (quote, c) {
            (_, '\\') => skip = at + 2,
            (Some(own), c) => if c == own { quote = None },
            (None, '"' | '\'') => quote = Some(c),
            (None, c) if deep == 0 && wanted.contains(&c) => return Some(from + at),
            (None, '(' | '{' | '[') => deep += 1,
            (None, ')' | '}' | ']') => deep -= 1,
            _ => {}
        }
    }
    None
}

pub fn split(css: &str, by: char) -> Vec<&str> {
    let (mut out, mut at) = (vec![], 0);
    while let Some(end) = until(css, at, &[by]) { out.push(&css[at..end]); at = end + by.len_utf8(); }
    out.push(&css[at..]);
    out
}

pub fn without_comments(css: &str) -> String {
    let (mut out, mut rest) = (String::new(), css);
    while let Some((before, after)) = rest.split_once("/*") { out.push_str(before); rest = after.split_once("*/").map_or("", |(_, r)| r); }
    out + rest
}

/// Reads the page's style sheets. Gives what to add to the engine's own, and which properties of ours are in it.
pub fn read(sheets: &[(NodeId, String)]) -> (String, Vec<String>) {
    let (mut out, mut names) = (String::new(), vec![]);
    for (_, css) in sheets {
        if NAMES.iter().chain(PARTS.iter().map(|(name, _)| name)).any(|name| css.contains(name)) { out.push_str(&echo(&without_comments(css), &mut names)); }
    }
    // The longer name says less than the shorter one: `border`, then `border-radius`.
    names.sort_by_key(|name| name.len());
    (out, names)
}

fn look(doc: &BaseDocument, id: NodeId, name: &str) -> String { value_of(doc, id, name) }
fn px(doc: &BaseDocument, id: NodeId, name: &str) -> f64 { look(doc, id, name).trim_end_matches("px").parse().unwrap_or(0.0) }
pub fn tag(node: &Node) -> &str { node.element_data().map_or("", |e| &e.name.local) }
fn attr<'a>(node: &'a Node, name: &str) -> Option<&'a str> { node.attrs()?.iter().find(|a| &*a.name.local == name).map(|a| &*a.value) }
fn number(node: &Node, name: &str) -> Option<f64> { attr(node, name).and_then(|v| v.trim().parse().ok()).filter(|v: &f64| v.is_finite()) }

/// The types an input can have, other than those for words. One of any other type is for words too.
const TYPES: [&str; 15] = ["hidden", "checkbox", "radio", "button", "submit", "reset", "file", "image", "range", "color", "date", "time", "month", "week", "datetime-local"];

/// What sort of control it is: the `type` of an input, or the name of the element.
fn kind(node: &Node) -> String {
    match tag(node) {
        "input" => match attr(node, "type").unwrap_or("text").to_ascii_lowercase() { t if matches!(t.as_str(), "password" | "email" | "number" | "search" | "tel" | "url" | "") => "text".into(), t if TYPES.contains(&t.as_str()) => t, _ => "text".into() },
        "select" if attr(node, "multiple").is_some() || number(node, "size").is_some_and(|n| n > 1.0) => "list".into(),
        name => name.into(),
    }
}

/// What one field does to others as the page is read: of radio buttons that go together only the last can be on, and
/// what is in a group of fields that is off is off too, but for what is in its legend.
pub fn group(doc: &mut BaseDocument) {
    let all = crate::dom::find(doc, None, "input, fieldset[disabled]", usize::MAX);
    let mut on: HashMap<(Option<NodeId>, String), NodeId> = HashMap::new();
    let mut off = vec![];
    for id in all {
        let Some(node) = doc.get_node(id) else { continue };
        if tag(node) == "fieldset" {
            let legend = node.children.iter().copied().find(|c| doc.get_node(*c).is_some_and(|n| tag(n) == "legend"));
            let mut stack: Vec<NodeId> = node.children.iter().copied().filter(|c| Some(*c) != legend).collect();
            while let Some(id) = stack.pop() {
                let Some(node) = doc.get_node_mut(id) else { continue };
                stack.extend(node.children.iter().copied());
                if node.element_data().is_some_and(|e| e.can_be_disabled() && !matches!(&*e.name.local, "option" | "optgroup")) { node.disable(); }
            }
        } else if kind(node) == "radio" && attr(node, "checked").is_some() && let Some(name) = attr(node, "name").filter(|n| !n.is_empty()) {
            let name = name.to_string();
            let mut form = node.parent;
            while let Some(up) = form && doc.get_node(up).is_some_and(|n| tag(n) != "form") { form = doc.get_node(up).and_then(|n| n.parent); }
            off.extend(on.insert((form, name), id));
        }
    }
    for id in off { doc.mutate().clear_attribute(id, html_name("checked")); }
}

/// What a style attribute or a style sheet says of a property that the engine does not know.
pub fn ours(doc: &BaseDocument, id: NodeId, name: &str) -> String {
    let own = doc.get_node(id).and_then(|n| attr(n, "style")).into_iter().flat_map(|s| split(s, ';')).filter_map(|one| one.split_once(':')).filter(|(n, _)| n.trim() == name).last();
    own.map(|(_, v)| v.trim().to_string()).unwrap_or_else(|| look(doc, id, &format!("--da-{name}")).trim().to_string())
}

/// Everything the page says about a part of a control, as CSS.
pub fn part(doc: &BaseDocument, id: NodeId, short: &str, names: &[String]) -> String {
    names.iter().filter_map(|own| own.strip_prefix(short)?.strip_prefix('-').map(|name| (own, name))).filter_map(|(own, name)| {
        let value = look(doc, id, &format!("--da-{own}"));
        let value = value.trim().trim_end_matches("!important").trim();
        (!value.is_empty() && !matches!(name, "appearance" | "-webkit-appearance")).then(|| format!("{name}:{value};"))
    }).collect()
}

fn controls(doc: &BaseDocument, work: &Work) -> Vec<NodeId> {
    crate::fit::elements(doc, &work.within).into_iter().filter(|id| doc.get_node(*id).is_some_and(|n| matches!(tag(n), "input" | "select" | "textarea" | "progress" | "fieldset" | "details" | "summary" | "ol" | "option" | "optgroup"))).collect()
}

/// Words as a string in CSS.
fn text(words: &str) -> String { format!("\"{}\"", words.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\a ")) }

fn says(doc: &BaseDocument, option: NodeId) -> String {
    let own = doc.get_node(option).and_then(|n| attr(n, "label")).filter(|l| !l.is_empty()).map(str::to_string);
    own.unwrap_or_else(|| text_of(doc, option).split_whitespace().collect::<Vec<_>>().join(" "))
}

fn options(doc: &BaseDocument, select: NodeId) -> Vec<NodeId> {
    let (mut out, mut stack) = (vec![], vec![select]);
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else { continue };
        if tag(node) == "option" { out.push(id) } else { stack.extend(node.children.iter().rev()) }
    }
    out
}

/// A date or a time as a browser in English writes it, or where each part of it goes.
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

fn moment(kind: &str, value: &str) -> String {
    let part = |from: usize, to: usize| value.get(from..to).filter(|p| p.chars().all(|c| c.is_ascii_digit()));
    let day = |v: Option<(&str, &str, &str)>| v.map_or("mm/dd/yyyy".into(), |(y, m, d)| format!("{m}/{d}/{y}"));
    let hour = |h: Option<&str>, m: Option<&str>| match (h.and_then(|h| h.parse::<u32>().ok()), m) { (Some(h), Some(m)) => format!("{:02}:{m} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }), _ => "--:-- --".into() };
    let date = || match (part(0, 4), part(5, 7), part(8, 10)) { (Some(y), Some(m), Some(d)) => Some((y, m, d)), _ => None };
    match kind {
        "date" => day(date()),
        "time" => hour(part(0, 2), part(3, 5)),
        "datetime-local" => format!("{}, {}", day(date()), hour(part(11, 13), part(14, 16))),
        "month" => match (part(0, 4), part(5, 7).and_then(|m| MONTHS.get(m.parse::<usize>().ok()?.checked_sub(1)?))) { (Some(y), Some(m)) => format!("{m} {y}"), _ => "--------- ----".into() },
        _ => match (part(0, 4), part(6, 8)) { (Some(y), Some(w)) => format!("Week {w}, {y}"), _ => "Week --, ----".into() },
    }
}

/// How wide the words of a date or a time are, and how much further apart its letters stand than in plain words.
/// Each part has room for the widest it can say, and a pixel on each side.
fn moment_wide(doc: &BaseDocument, id: NodeId, kind: &str, shown: &str) -> (f64, f64) {
    let digits: Vec<String> = (0..10).map(|n| n.to_string()).collect();
    let mut all: Vec<&str> = vec![shown, "mm", "dd", "yyyy", "--", "----", "AM", "PM", "/", ", ", ":", "\u{202f}", " ", "Week ", "---------"];
    all.extend(MONTHS);
    all.extend(digits.iter().map(|d| d.as_str()));
    let wide = doc.text_widths(id, &all);
    let of = |what: &str| all[1..].iter().position(|t| *t == what).map_or(0.0, |at| wide[at + 1] as f64);
    let digit = digits.iter().map(|d| of(d)).fold(0.0, f64::max);
    let day = || of("mm").max(2.0 * digit) + of("dd").max(2.0 * digit) + of("yyyy").max(4.0 * digit) + 2.0 * of("/");
    let two = of("--").max(2.0 * digit);
    let hour = || 2.0 * two + of(":") + of("\u{202f}") + of("AM").max(of("PM")).max(of("--"));
    let year = of("----").max(4.0 * digit);
    let (words, parts) = match kind {
        "date" => (day(), 3.0),
        "time" => (hour(), 3.0),
        "datetime-local" => (day() + of(", ") + hour(), 6.0),
        "month" => (MONTHS.iter().map(|m| of(m)).fold(of("---------"), f64::max) + of(" ") + year, 2.0),
        _ => (of("Week ") + two + of(", ") + year, 2.0),
    };
    let (dots, size) = (DENSITY as f64, px(doc, id, "font-size"));
    let apart = ((words - wide[0] as f64) / dots + 2.0 * parts) / shown.chars().count().max(1) as f64;
    let whole = |dots_wide: f64| (dots_wide - 0.01).ceil() / dots;
    // After the words come two noughts of room and the sign, or a clock.
    let all = if kind == "time" { whole(words + 20.0 * dots) + 1.05 * size } else { whole(words + 2.0 * of("0") + (2.0 * parts + 4.0) * dots) + size };
    (all, if kind == "month" { 2.0 * parts / shown.chars().count().max(1) as f64 } else { apart })
}

/// How wide the field is by itself: so many letters of its typeface, and in one line room for a wide one at the end.
fn letters(doc: &BaseDocument, id: NodeId, count: f64, line: bool) -> f64 {
    let Some((one, most)) = crate::dom::wide(doc, id) else { return 0.0 };
    (one * count + if line { most - one } else { 0.0 } - 0.01).ceil() / DENSITY as f64
}

/// For a field for numbers, how many signs the longest it takes can have, where it says what the least and the most are.
fn digits(node: &Node) -> Option<Option<f64>> {
    if !attr(node, "type").is_some_and(|t| t.eq_ignore_ascii_case("number")) { return None }
    let long = |own: &str| {
        let own = own.trim();
        let value = own.parse::<f64>().ok().filter(|v| v.is_finite())?;
        // As it is, without the noughts that say nothing.
        let own = format!("{}", value.abs());
        let (whole, part) = own.split_once('.').unwrap_or((&own, ""));
        Some((whole.len() + usize::from(value < 0.0), part.len()))
    };
    let step = attr(node, "step").unwrap_or("1");
    if step.eq_ignore_ascii_case("any") { return Some(None) }
    Some((|| {
        let all = [long(attr(node, "min")?)?, long(attr(node, "max")?)?, long(step).unwrap_or((1, 0))];
        let (whole, part) = (all.iter().map(|a| a.0).max()?, all.iter().map(|a| a.1).max()?);
        Some((whole + part + usize::from(part > 0)) as f64)
    })())
}

/// The room between the edge of a box and what is in it, where its width counts that in.
fn edges(doc: &BaseDocument, id: NodeId, ways: [&str; 2]) -> f64 {
    if look(doc, id, "box-sizing") != "border-box" { return 0.0; }
    ways.iter().map(|w| px(doc, id, &format!("padding-{w}")) + px(doc, id, &format!("border-{w}-width"))).sum()
}

/// Whether what a box is in makes it as wide as itself.
fn filled(doc: &BaseDocument, node: &Node) -> bool {
    let Some(up) = node.parent else { return false };
    if matches!(look(doc, node.id, "position").as_str(), "absolute" | "fixed") { return false; }
    let (display, across) = (look(doc, up, "display"), |own: &str, all: &str| { let own = look(doc, node.id, own); let own = if own == "auto" { look(doc, up, all) } else { own }; matches!(own.as_str(), "normal" | "stretch" | "legacy" | "") });
    (display.ends_with("flex") && look(doc, up, "flex-direction").starts_with("column") && across("align-self", "align-items")) || (display.ends_with("grid") && across("justify-self", "justify-items"))
}

/// Whether it is as tall as the row it is in.
fn stretched(doc: &BaseDocument, node: &Node) -> bool {
    let Some(up) = node.parent else { return false };
    let (display, own) = (look(doc, up, "display"), look(doc, node.id, "align-self"));
    let own = if own == "auto" { look(doc, up, "align-items") } else { own };
    !matches!(look(doc, node.id, "position").as_str(), "absolute" | "fixed") && matches!(own.as_str(), "normal" | "stretch" | "")
        && (display.ends_with("grid") || display.ends_with("flex") && look(doc, up, "flex-direction").starts_with("row"))
}

/// The mark in front of a `<summary>`, in the colour of its words.
fn triangle(doc: &BaseDocument, id: NodeId, open: bool) -> String {
    let shape = if open { "M0 7h42L21 43z" } else { "M0 0L36 21L0 42z" };
    format!("background:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='55' height='43' viewBox='0 0 55 43'%3E%3Cpath d='{shape}' fill='{}'/%3E%3C/svg%3E\") left center/0.859em 0.672em no-repeat;", look(doc, id, "color"))
}

/// The number of an item, in the letters or numerals its style asks for.
fn counted(at: i64, style: &str) -> Option<String> {
    let roman = |mut n: i64| {
        let mut out = String::new();
        for (worth, own) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] { while n >= worth { out += own; n -= worth; } }
        out
    };
    let letters = |mut n: i64, first: u32, count: i64| { let mut out = String::new(); while n > 0 { n -= 1; out.insert(0, char::from_u32(first + (n % count) as u32).unwrap_or('?')); n /= count; } out };
    Some(match style {
        "decimal" => at.to_string(),
        "decimal-leading-zero" => format!("{at:02}"),
        "lower-roman" | "upper-roman" | "lower-alpha" | "upper-alpha" | "lower-latin" | "upper-latin" if at < 1 => at.to_string(),
        "lower-roman" => roman(at),
        "upper-roman" => roman(at).to_uppercase(),
        "lower-alpha" | "lower-latin" => letters(at, 'a' as u32, 26),
        "upper-alpha" | "upper-latin" => letters(at, 'A' as u32, 26),
        _ => return None,
    })
}

/// Puts in what a control says and how big it is.
pub fn fill(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for id in controls(doc, work) {
        let Some(node) = doc.get_node(id) else { continue };
        let Some(style) = node.primary_styles() else { continue };
        if look(doc, id, "display") == "none" && tag(node) != "option" { continue; }
        let (auto, tall) = (format!("{:?}", style.slow_clone_width()) == "Auto", format!("{:?}", style.slow_clone_height()) == "Auto");
        let mut fix = Fix::default();
        let keep = |fix: &mut Fix, names: &[&str]| for name in names { fix.said.entry(name.to_string()).or_insert_with(|| look(doc, id, name)); };
        let row = |doc: &BaseDocument, fix: &mut Fix| {
            keep(fix, &["display", "align-items", "justify-content", "gap"]);
            fix.own.push_str(if look(doc, id, "display").starts_with("inline") { "display:inline-flex;" } else { "display:flex;" });
            fix.own.push_str("gap:0px;");
        };
        let snug = ours(doc, id, "field-sizing") == "content";
        // How wide it would be by itself, for what it is in to go by where its own width is a part of that. The engine
        // reads it from a property that means nothing here: see vendor/blitz-dom.
        let alone = |fix: &mut Fix, wide: f64| { keep(fix, &["column-width", "columns"]); fix.own.push_str(&format!("column-width:{wide}px;")); };
        // Nor does a row that is too narrow make it any narrower, unlike a field for words.
        let unshrunk = |fix: &mut Fix, wide: f64| if node.parent.is_some_and(|up| look(doc, up, "display").ends_with("flex")) && look(doc, id, "min-width") == "auto" && look(doc, id, "max-width") == "none" {
            keep(fix, &["min-width"]);
            fix.own.push_str(&format!("min-width:{}px;", wide + edges(doc, id, ["left", "right"])));
        };
        match kind(node).as_str() {
            "text" => {
                // The engine takes a line without a height for 16 pixels.
                if look(doc, id, "line-height") == "normal" && let Some(line) = crate::fit::line(doc, id) { keep(&mut fix, &["line-height"]); fix.own = format!("line-height:{line}px;"); }
                let wide = match digits(node) {
                    // And the two arrows.
                    Some(Some(count)) => letters(doc, id, count, true) + 15.0,
                    Some(None) => letters(doc, id, 20.0, true),
                    None => letters(doc, id, number(node, "size").filter(|n| *n > 0.0).unwrap_or(20.0), true),
                };
                alone(&mut fix, wide);
                if !auto { out.insert(id, fix); continue; }
                if snug {
                    if let Some(own) = node.element_data().and_then(|e| e.text_input_data()).and_then(|t| t.editor.try_layout()) { fix.own += &format!("width:{}px;", own.full_width() as f64 / DENSITY as f64 + edges(doc, id, ["left", "right"])); }
                } else if !filled(doc, node) { fix.own += &format!("width:{}px;", wide + edges(doc, id, ["left", "right"])); }
            }
            "textarea" => {
                let line = look(doc, id, "line-height").trim_end_matches("px").parse::<f64>().ok();
                if line.is_none() && !snug && let Some(line) = crate::fit::line(doc, id) { keep(&mut fix, &["line-height"]); fix.own = format!("line-height:{line}px;"); }
                if snug && auto {
                    if let Some(own) = node.element_data().and_then(|e| e.text_input_data()).and_then(|t| t.editor.try_layout()) { fix.own += &format!("width:{}px;", (own.full_width() as f64 + 0.5) / DENSITY as f64 + edges(doc, id, ["left", "right"])); }
                }
                let wide = letters(doc, id, number(node, "cols").filter(|n| *n > 0.0).unwrap_or(20.0), false) + 15.0;
                alone(&mut fix, wide);
                if !snug && auto && !filled(doc, node) { fix.own += &format!("width:{}px;", wide + edges(doc, id, ["left", "right"])); }
                if tall && let Some(line) = line.or_else(|| crate::fit::line(doc, id)) {
                    let rows = if snug { text_of(doc, id).trim_end_matches('\n').split('\n').count() as f64 } else { number(node, "rows").filter(|n| *n > 0.0).unwrap_or(2.0) };
                    if stretched(doc, node) { keep(&mut fix, &["min-height"]); fix.own.push_str("min-"); }
                    fix.own.push_str(&format!("height:{}px;", rows * line + edges(doc, id, ["top", "bottom"])));
                }
            }
            "select" => {
                let all = options(doc, id);
                let on = all.iter().rposition(|o| doc.get_node(*o).is_some_and(|n| attr(n, "selected").is_some())).or(all.iter().position(|o| doc.get_node(*o).is_some_and(|n| attr(n, "disabled").is_none()))).unwrap_or(0);
                let mut words: Vec<String> = all.iter().map(|o| says(doc, *o)).collect();
                if on < words.len() { let own = words.remove(on); words.insert(0, own); }
                // In a group they are set in, by four spaces.
                if !snug { words.extend(all.iter().filter(|o| doc.get_node(**o).and_then(|n| n.parent).and_then(|up| doc.get_node(up)).is_some_and(|n| tag(n) == "optgroup")).map(|o| format!("    {}", says(doc, *o)))); }
                if snug { words.truncate(1); }
                let native = look(doc, id, "appearance") != "none";
                row(doc, &mut fix);
                // All the choices are in it, one below the other, so that it is as wide as the widest. Only the first shows.
                fix.own.push_str("align-items:center;");
                keep(&mut fix, &["overflow-x", "overflow-y", "overflow"]);
                fix.before = format!("content:{};display:block;box-sizing:content-box;position:static;flex:1 1 auto;min-width:0px;overflow-x:hidden;overflow-y:hidden;white-space:pre;text-align:inherit;", text(&(if words.is_empty() { "\u{200b}".into() } else { words.join("\n") })));
                if native { fix.before.push_str("padding:1px 16px 1px 4px;"); }
            }
            "list" => {
                let rows = number(node, "size").filter(|n| *n > 0.0).unwrap_or(4.0);
                let natural = crate::dom::natural(doc, id).unwrap_or((px(doc, id, "font-size") * 1.15 * 2.0).round() / 2.0);
                // A choice has a line, a dot under it, and at least this much for its letters.
                let row = options(doc, id).first().map_or(natural, |one| { let least = px(doc, *one, "font-size") * 1.2; if look(doc, *one, "box-sizing") == "border-box" { (natural + 1.0).max(least) } else { natural.max(least) + 1.0 } });
                if tall { fix.own = format!("height:{}px;", rows * row + edges(doc, id, ["top", "bottom"])); }
                if auto && !filled(doc, node) && look(doc, id, "display") == "block" { fix.own.push_str("width:fit-content;"); }
            }
            "option" | "optgroup" if look(doc, id, "display") == "none" => { fix.said.insert("display".into(), "block".into()); fix.own = "display:none;".into(); }
            "option" if attr(node, "selected").is_some() => {
                fix.own = "background-color:rgb(206,206,206);".into();
                // Its letters are not in the colour of the list, but in one that it says itself.
                if look(doc, id, "color") == "rgb(0, 0, 0)" || node.parent.is_some_and(|up| look(doc, up, "color") == look(doc, id, "color")) { fix.own.push_str("color:rgb(16,16,16);"); }
            }
            "optgroup" => fix.before = format!("content:{};display:block;padding:0 2px 1px;", text(attr(node, "label").unwrap_or(""))),
            own @ ("submit" | "reset") if attr(node, "value").is_none() => fix.before = format!("content:\"{}\";", if own == "submit" { "Submit" } else { "Reset" }),
            own @ ("date" | "time" | "datetime-local" | "month" | "week") => {
                row(doc, &mut fix);
                fix.own.push_str("align-items:center;justify-content:space-between;");
                let shown = moment(own, attr(node, "value").unwrap_or(""));
                let (wide, apart) = moment_wide(doc, id, own, &shown);
                if auto && !filled(doc, node) { fix.own += &format!("width:{}px;", wide + edges(doc, id, ["left", "right"])); }
                if auto { unshrunk(&mut fix, wide); }
                if tall && own == "time" { fix.own += &format!("min-height:{}px;", 1.05 * px(doc, id, "font-size") + 6.0 + edges(doc, id, ["top", "bottom"])); keep(&mut fix, &["min-height"]); }
                fix.before = format!("content:{};display:block;white-space:pre;padding:1px 0px 1px 1px;letter-spacing:{apart}px;", text(&shown));
                const DAY: &str = "M20 3h-1V1h-2v2H7V1H5v2H4c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm0 18H4V8h16v13z";
                const HOUR: &str = "M11.99 2C6.47 2 2 6.48 2 12s4.47 10 9.99 10C17.52 22 22 17.52 22 12S17.52 2 11.99 2zM12 20c-4.42 0-8-3.58-8-8s3.58-8 8-8 8 3.58 8 8-3.58 8-8 8zM12.5 7H11v6l5.25 3.15.75-1.23-4.5-2.67z";
                fix.after = format!("content:\"\";display:block;flex:none;width:{0}em;height:{0}em;margin:0px 2px 0px 0px;background:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='24' height='24' viewBox='0 0 24 24'%3E%3Cpath d='{1}'/%3E%3C/svg%3E\") center/contain no-repeat;{2}", if own == "time" { 1.2 } else { 0.95 }, if own == "time" { HOUR } else { DAY }, part(doc, id, "icon", &work.names));
            }
            // Nothing outside it goes into it: margins do not meet across its edge, and floats stay in.
            "fieldset" if look(doc, id, "display") == "block" => { fix.own = "display:flow-root;".into(); keep(&mut fix, &["display"]); }
            "file" => {
                row(doc, &mut fix);
                fix.own.push_str("align-items:baseline;");
                let wide = (34.0 * doc.text_widths(id, &["0"])[0] as f64 - 0.01).ceil() / DENSITY as f64;
                if auto && !filled(doc, node) { fix.own += &format!("width:{}px;", wide + edges(doc, id, ["left", "right"])); }
                if auto { unshrunk(&mut fix, wide); }
                let off = off(doc, id);
                let ink = if off { ("rgba(16,16,16,0.3)", "rgba(118,118,118,0.3)") } else { ("rgb(0,0,0)", "rgb(118,118,118)") };
                fix.before = format!("content:\"{}\";display:block;flex:none;white-space:pre;font-family:Arial;font-weight:400;font-style:normal;line-height:normal;letter-spacing:normal;color:{};border:1px solid {};border-radius:2px;background-color:rgb(239,239,239);padding:2px 7px;margin:0px 4px 0px 0px;{}", if attr(node, "multiple").is_some() { "Choose Files" } else { "Choose File" }, ink.0, ink.1, part(doc, id, "button", &work.names));
                fix.after = "content:\"No file chosen\";display:block;white-space:pre;".into();
            }
            // A bar or a slider that the page draws itself.
            // Where the page takes away the size it has by itself, that comes from how it is drawn.
            own @ ("checkbox" | "radio" | "range") if look(doc, id, "appearance") != "none" => {
                let (wide, high) = if own == "range" { (129.0, 16.0) } else { (13.0, 13.0) };
                let more = |ways| if own == "range" { edges(doc, id, ways) } else { 0.0 };
                let (wide, high) = (format!("{}px", wide + more(["left", "right"])), format!("{}px", high + more(["top", "bottom"])));
                // These are drawn by the browser, with no edge of the page's own.
                if own != "range" { fix.own.push_str("padding:0px;border-width:0px;border-style:none;"); }
                // It fills the row it is in all the same, and is then drawn in the middle.
                if auto { if filled(doc, node) { keep(&mut fix, &["min-width"]); fix.own += &format!("min-width:{wide};"); } else { keep(&mut fix, &["min-width"]); fix.own += &format!("width:{wide};min-width:{wide};"); } }
                if tall { if stretched(doc, node) { keep(&mut fix, &["min-height"]); fix.own += &format!("min-height:{high};"); } else { fix.own += &format!("height:{high};"); } }
            }
            own @ ("progress" | "range") if look(doc, id, "appearance") == "none" => {
                let (bar, value) = (part(doc, id, "bar", &work.names), part(doc, id, "value", &work.names));
                let at = share(node, own);
                keep(&mut fix, &["position", "overflow-x", "overflow-y", "overflow"]);
                if look(doc, id, "position") == "static" { fix.own.push_str("position:relative;"); }
                if own == "progress" {
                    fix.before = format!("content:\"\";display:block;position:absolute;left:0px;top:0px;width:100%;height:100%;box-sizing:border-box;{}", if bar.is_empty() { "background-color:rgb(128,128,128);" } else { &bar });
                    if at >= 0.0 { fix.after = format!("content:\"\";display:block;position:absolute;left:0px;top:0px;width:{}%;height:100%;box-sizing:border-box;{}", at * 100.0, if value.is_empty() { "background-color:rgb(0,128,0);" } else { &value }); }
                } else {
                    if !bar.is_empty() { fix.before = format!("content:\"\";display:block;position:absolute;left:0px;right:0px;top:0px;bottom:0px;margin-top:auto;margin-bottom:auto;box-sizing:border-box;{bar}"); }
                    let said = |name: &str| look(doc, id, &format!("--da-value-{name}")).trim().to_string();
                    let (wide, high) = (said("width"), said("height"));
                    let wide = if wide.is_empty() { "0px".into() } else { wide };
                    fix.after = format!("content:\"\";display:block;position:absolute;top:0px;bottom:0px;{}left:calc((100% - {wide}) * {at});margin:auto 0px;{}", if high.is_empty() { "height:100%;" } else { "" }, part(doc, id, "value", &work.names.iter().filter(|n| !n.starts_with("value-margin")).cloned().collect::<Vec<_>>()));
                }
            }
            "details" if !node.children.iter().any(|c| doc.get_node(*c).is_some_and(|n| tag(n) == "summary")) => {
                let open = attr(node, "open").is_some();
                fix.before = format!("content:\"Details\";display:block;padding-left:0.859em;{}", triangle(doc, id, open));
            }
            "summary" => {
                let said = |name: &str| look(doc, id, &format!("--da-marker-{name}")).trim().trim_end_matches("!important").trim().to_string();
                if said("display") == "none" || matches!(said("content").as_str(), "\"\"" | "''" | "none") { fix.own = "list-style-type:none;".into(); keep(&mut fix, &["list-style-type", "list-style"]); }
                else if look(doc, id, "display") == "list-item" && look(doc, id, "list-style-type").starts_with("disclosure") && look(doc, id, "list-style-position") == "inside" && node.before().is_none() {
                    // The engine has a letter for it that is too small.
                    let open = look(doc, id, "list-style-type") == "disclosure-open";
                    fix.own = "list-style-type:none;".into();
                    keep(&mut fix, &["list-style-type", "list-style"]);
                    fix.before = format!("content:\"\";display:inline-block;width:0.859em;height:0.66em;{}", triangle(doc, id, open));
                }
            }
            "ol" => {
                let items: Vec<NodeId> = node.children.iter().copied().filter(|c| doc.get_node(*c).is_some_and(|n| tag(n) == "li")).collect();
                let back = attr(node, "reversed").is_some();
                let mut at = number(node, "start").map_or(if back { items.len() as i64 } else { 1 }, |n| n as i64);
                for item in items {
                    let Some(own) = doc.get_node(item) else { continue };
                    if let Some(said) = number(own, "value") { at = said as i64; }
                    let style = look(doc, item, "list-style-type");
                    if (back || at < 1 || node.children.iter().any(|c| doc.get_node(*c).is_some_and(|n| attr(n, "value").is_some())) || !matches!(style.as_str(), "decimal" | "lower-alpha" | "upper-alpha")) && let Some(own) = counted(at, &style) {
                        let mut fix = Fix { own: format!("list-style-type:\"{own}. \";"), ..Default::default() };
                        for name in ["list-style-type", "list-style"] { fix.said.insert(name.into(), look(doc, item, name)); }
                        out.insert(item, fix);
                    }
                    at += if back { -1 } else { 1 };
                }
                continue;
            }
            _ => continue,
        }
        if !(fix.own.is_empty() && fix.before.is_empty() && fix.after.is_empty()) { out.insert(id, fix); }
    }
    out
}

/// What can only be told once that is laid out: how tall the letters of a dropdown are, and the first line of a fieldset.
pub fn settle(doc: &BaseDocument, work: &mut Work, _: &HashMap<NodeId, Fix>) -> HashMap<NodeId, Fix> {
    let mut out = HashMap::new();
    for id in controls(doc, work) {
        let Some(node) = doc.get_node(id) else { continue };
        match kind(node).as_str() {
            "select" => {
                // As wide as its widest choice, in whole dots.
                let own = node.before().and_then(|b| doc.get_node(b)?.element_data()?.inline_layout_data.as_ref()).map_or(0.0, |t| t.layout.lines().map(|l| l.metrics().advance as f64).fold(0.0, f64::max));
                let snug = (own - 0.01).ceil() / DENSITY as f64;
                let Some((over, under)) = node.before().and_then(|b| crate::dom::typeface(doc, b)) else { continue };
                // One that the page draws itself has the line that the page asks for.
                let own = look(doc, id, "line-height").trim_end_matches("px").parse::<f64>().ok().filter(|_| look(doc, id, "appearance") == "none");
                let line = own.unwrap_or((over + under) / DENSITY as f64);
                out.insert(id, Fix { before: format!("line-height:{line}px;height:{line}px;width:{snug}px;"), ..Default::default() });
            }
            "fieldset" => {
                // The legend sits on the line. What follows starts below it.
                let Some(legend) = node.children.iter().copied().find(|c| doc.get_node(*c).is_some_and(|n| tag(n) == "legend")).filter(|l| look(doc, *l, "display") != "none" && look(doc, *l, "float") == "none" && !matches!(look(doc, *l, "position").as_str(), "absolute" | "fixed")) else { continue };
                let tall = doc.get_node(legend).map_or(0.0, |n| n.unrounded_layout().size.height as f64);
                let (line, room) = (px(doc, id, "border-top-width"), px(doc, id, "padding-top"));
                let more = (tall - line).max(0.0) + room;
                let mut fix = Fix { own: format!("padding-top:{more}px;"), ..Default::default() };
                for name in ["padding-top", "padding"] { fix.said.insert(name.into(), look(doc, id, name)); }
                out.insert(id, fix);
                let mut fix = Fix { own: format!("position:relative;top:-{}px;margin-top:0px;margin-bottom:-{tall}px;", more + line - (line - tall).max(0.0) / 2.0), ..Default::default() };
                for name in ["position", "top", "margin-top", "margin-bottom", "margin"] { fix.said.insert(name.into(), look(doc, legend, name)); }
                out.insert(legend, fix);
            }
            _ => {}
        }
    }
    out
}

/// Whether a control can't be used, by itself or by the fieldset it is in.
fn off(doc: &BaseDocument, id: NodeId) -> bool {
    let has = |id: NodeId| doc.get_node(id).is_some_and(|n| attr(n, "disabled").is_some());
    let mut at = doc.get_node(id).and_then(|n| n.parent);
    while let Some(up) = at { let Some(node) = doc.get_node(up) else { break }; if tag(node) == "fieldset" && has(up) { return true; } at = node.parent; }
    has(id)
}

/// How far along a bar or a slider is, or less than nothing where it doesn't say.
fn share(node: &Node, kind: &str) -> f64 {
    let (low, high) = if kind == "progress" { (0.0, number(node, "max").filter(|n| *n > 0.0).unwrap_or(1.0)) } else { (number(node, "min").unwrap_or(0.0), number(node, "max").unwrap_or(if kind == "range" { 100.0 } else { 1.0 })) };
    let value = match (number(node, "value"), kind) { (Some(own), _) => own, (None, "range") => (low + high) / 2.0, (None, "progress") => return -1.0, _ => 0.0 };
    if high > low { ((value - low) / (high - low)).clamp(0.0, 1.0) } else { 0.0 }
}

/// Which third of a meter its value is in, by how good that is.
fn grade(node: &Node) -> &'static str {
    let (min, max) = (number(node, "min").unwrap_or(0.0), number(node, "max").unwrap_or(1.0));
    let low = number(node, "low").unwrap_or(min).clamp(min, max.max(min));
    let high = number(node, "high").unwrap_or(max).clamp(low, max.max(low));
    let (best, value) = (number(node, "optimum").unwrap_or((min + max) / 2.0), number(node, "value").unwrap_or(0.0).clamp(min, max.max(min)));
    let third = |v: f64| if v < low { 0i32 } else if v > high { 2 } else { 1 };
    match (third(best), third(value)) { (a, b) if a == b => "#107c10", (1, _) | (_, 1) => "#ffb900", _ => "#d83b01" }
}

/// A drawing laid over an element, from the corner of its border.
struct Laid { tree: usvg::Tree, left: f64, top: f64 }
impl blitz_dom::Widget for Laid {
    fn paint(&mut self, _: &mut dyn anyrender::RenderContext, _: &blitz_dom::node::ComputedStyles, _: u32, _: u32, _: f64) -> anyrender::Scene {
        let mut scene = anyrender::Scene::new();
        anyrender_svg::render_svg_tree(&mut scene, &self.tree, Affine::scale(DENSITY as f64) * Affine::translate((-self.left, -self.top)));
        scene
    }
}

/// How a browser draws a control, `w` by `h`.
fn drawn(doc: &BaseDocument, node: &Node, w: f64, h: f64, some: bool) -> Option<String> {
    let id = node.id;
    let (off, own) = (off(doc, id), kind(node));
    let accent = Some(ours(doc, id, "accent-color")).filter(|c| !c.is_empty() && c != "auto" && !c.contains("var(")).unwrap_or("#0075ff".into());
    let line = if off { "stroke=\"#767676\" stroke-opacity=\".3\"" } else { "stroke=\"#767676\"" };
    let accent = if off { "#d1d1d1".into() } else { accent };
    let empty = if off { "#f8f8f8" } else { "#fff" };
    // Along a bar, the edge is seen through.
    let bar = |high: f64, inside: &str| {
        let (y, r) = ((h - high) / 2.0, high / 2.0);
        let (fill, edge) = if off { ("#fafafa", ".25") } else { ("#efefef", ".5") };
        format!("<clipPath id=\"c\"><rect y=\"{y}\" width=\"{w}\" height=\"{high}\" rx=\"{r}\"/></clipPath><rect y=\"{y}\" width=\"{w}\" height=\"{high}\" rx=\"{r}\" fill=\"{fill}\"/><g clip-path=\"url(#c)\">{inside}</g><rect x=\".5\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"#767676\" stroke-opacity=\"{edge}\"/>", y + 0.5, w - 1.0, high - 1.0, r - 0.5)
    };
    let native = look(doc, id, "appearance") != "none";
    Some(match own.as_str() {
        "checkbox" if native => {
            let on = node.element_data().and_then(|e| e.checkbox_input_checked()).unwrap_or(false);
            let s = w.min(h);
            let (x, y) = ((w - s) / 2.0, (h - s) / 2.0);
            let tick = if off { "#eee" } else { "#fff" };
            if some { format!("<rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"2\" fill=\"{accent}\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{tick}\"/>", x + s * 0.2, y + s * 0.42, s * 0.6, s * 0.16, s * 0.04) }
            else if on { format!("<rect x=\"{x}\" y=\"{y}\" width=\"{s}\" height=\"{s}\" rx=\"2\" fill=\"{accent}\"/><path d=\"M{} {}l{} {}L{} {}\" fill=\"none\" stroke=\"{tick}\" stroke-width=\"{}\"/>", x + s * 0.2, y + s * 0.5, s * 0.2, s * 0.2, x + s * 0.8, y + s * 0.2, s * 0.16) }
            else { format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"1.5\" fill=\"{empty}\" {line}/>", x + 0.5, y + 0.5, s - 1.0, s - 1.0) }
        }
        "radio" if native => {
            let on = node.element_data().and_then(|e| e.checkbox_input_checked()).unwrap_or(false);
            let (s, x, y) = (w.min(h), w / 2.0, h / 2.0);
            if on { format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" fill=\"{empty}\" stroke=\"{accent}\"/><circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" fill=\"{accent}\"/>", s / 2.0 - 0.5, s * 0.3) }
            else { format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" fill=\"{empty}\" {line}/>", s / 2.0 - 0.5) }
        }
        // Drawn by its own style and nothing else, where the engine would draw a tick.
        "checkbox" | "radio" => String::new(),
        "range" if native => {
            let at = 8.0 + (w - 16.0) * share(node, "range");
            let ink = if off { "#cbcbcb" } else { &accent };
            bar(8.0, &format!("<rect width=\"{at}\" height=\"{h}\" fill=\"{ink}\"/>")) + &format!("<circle cx=\"{at}\" cy=\"{}\" r=\"8\" fill=\"{ink}\"/>", h / 2.0)
        }
        "progress" if native => {
            let at = share(node, "progress");
            let (x, wide) = if at < 0.0 { (0.078 * w, 0.2 * w) } else { (0.0, w * at) };
            bar(h / 2.0, &format!("<rect x=\"{x}\" y=\"{}\" width=\"{wide}\" height=\"{}\" rx=\"{}\" fill=\"{accent}\"/>", h / 4.0, h / 2.0, if at < 0.0 { h / 4.0 } else { 0.0 }))
        }
        "meter" if native => {
            let (y, high) = (h / 4.0, h / 2.0);
            format!("<clipPath id=\"c\"><rect x=\"1\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"/></clipPath><rect x=\".5\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"#efefef\" stroke=\"#cbcbcb\"/><rect width=\"{}\" height=\"{h}\" fill=\"{}\" clip-path=\"url(#c)\"/>", y + 1.0, w - 2.0, high - 2.0, high / 2.0 - 1.0, y + 0.5, w - 1.0, high - 1.0, high / 2.0 - 0.5, 1.0 + (w - 2.0) * share(node, "meter"), grade(node))
        }
        "color" => {
            let edge = |side: &str, more: f64| px(doc, id, &format!("padding-{side}")) + px(doc, id, &format!("border-{side}-width")) + more;
            let (left, top) = (edge("left", 2.0), edge("top", 4.0));
            format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"#777\"/>", left + 0.5, top + 0.5, (w - left - edge("right", 3.0)).max(0.0), (h - top - edge("bottom", 5.0)).max(0.0), attr(node, "value").filter(|v| v.starts_with('#') && v.len() == 7 && v[1..].chars().all(|c| c.is_ascii_hexdigit())).unwrap_or("#000000"))
        }
        "select" if native => {
            let (x, y) = (w - 8.5, h / 2.0);
            format!("<path d=\"M{} {}l4 4l4 -4\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.1\"/>", x - 4.0, y - 2.0, look(doc, id, "color"))
        }
        "fieldset" => {
            let legend = node.children.iter().find_map(|c| doc.get_node(*c).filter(|n| tag(n) == "legend" && n.has_boxes()))?;
            let (own, at) = (legend.unrounded_layout(), (crate::dom::rect_of(doc, id)?, crate::dom::rect_of(doc, legend.id)?));
            let side = |s: &str| (px(doc, id, &format!("border-{s}-width")), look(doc, id, &format!("border-{s}-style")), look(doc, id, &format!("border-{s}-color")));
            let (wide, style, colour) = side("top");
            // One line all round is what there nearly always is.
            if wide == 0.0 || ["right", "bottom", "left"].iter().any(|s| side(s) != side("top")) { return None; }
            let down = ((own.size.height as f64 - wide) / 2.0).max(0.0);
            let (from, to) = (at.1.x - at.0.x, at.1.x - at.0.x + own.size.width as f64);
            let round = px(doc, id, "border-top-left-radius").min(w / 2.0).min((h - down) / 2.0);
            let ring = |inset: f64, thick: f64, colour: &str| format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{thick}\"{}/>", inset + thick / 2.0, down + inset + thick / 2.0, w - 2.0 * inset - thick, h - down - 2.0 * inset - thick, (round - inset - thick / 2.0).max(0.0),
                match style.as_str() { "dashed" => format!(" stroke-dasharray=\"{} {}\"", wide * 2.0, wide), "dotted" => format!(" stroke-dasharray=\"0 {}\" stroke-linecap=\"round\"", wide * 2.0), _ => String::new() });
            let half = wide / 2.0;
            let dark = dim(&colour);
            let lines = match style.as_str() {
                // Two lines beside each other, each light on two sides and dark on the others.
                "groove" | "ridge" => {
                    let (a, b) = if style == "groove" { (&dark, &colour) } else { (&colour, &dark) };
                    let corner = |inset: f64, colours: (&str, &str)| { let (l, t, r, b, q) = (inset + half / 2.0, down + inset + half / 2.0, w - inset - half / 2.0, h - inset - half / 2.0, half / 2.0); format!("<path d=\"M{l} {}V{t}H{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{half}\"/><path d=\"M{r} {}V{b}H{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{half}\"/>", b - q, r - q, colours.0, t - q, l - q, colours.1) };
                    corner(0.0, (a, b)) + &corner(half, (b, a))
                }
                "double" => ring(0.0, wide / 3.0, &colour) + &ring(wide * 2.0 / 3.0, wide / 3.0, &colour),
                "none" | "hidden" => return None,
                _ => ring(0.0, wide, &colour),
            };
            let under = look(doc, id, "background-color");
            format!("<rect x=\"0\" y=\"{down}\" width=\"{w}\" height=\"{}\" rx=\"{round}\" fill=\"{under}\"/><clipPath id=\"c\"><path clip-rule=\"evenodd\" d=\"M0 0H{w}V{h}H0ZM{from} 0V{}H{to}V0Z\"/></clipPath><g clip-path=\"url(#c)\">{lines}</g>", h - down, own.size.height)
        }
        _ => return None,
    })
}

/// The dark side of a line that looks carved.
fn dim(colour: &str) -> String {
    let part: Vec<f64> = colour.split(['(', ')', ',']).filter_map(|p| p.trim().parse().ok()).collect();
    if part.len() < 3 { return colour.into(); }
    let [r, g, b] = [0, 1, 2].map(|at| (part[at] * 0.644).round());
    format!("rgba({r},{g},{b},{})", part.get(3).unwrap_or(&1.0))
}

/// Dresses the controls for the picture. Everything is where it will be, and nobody asks after this.
pub fn dress(pages: &mut Pages, count: usize) {
    for page in 0..=count {
        let names = pages.named(page);
        let some: Vec<NodeId> = pages.some.iter().filter(|(at, _)| *at == page).map(|(_, id)| *id).collect();
        pages.with(page, |doc| {
            let mut styles = vec![];
            let mut laid = vec![];
            let mut hints = vec![];
            for id in crate::fit::elements(doc, &None) {
                let Some(node) = doc.get_node(id).filter(|n| n.has_boxes() && matches!(tag(n), "input" | "button" | "select" | "textarea" | "progress" | "meter" | "fieldset" | "hr")) else { continue };
                let own = kind(node);
                let (size, off) = (node.unrounded_layout().size, off(doc, id));
                let mut css = String::new();
                if own == "hr" {
                    if look(doc, id, "border-top-style") == "inset" && look(doc, id, "border-top-color") == "rgb(128, 128, 128)" { styles.push((id, format!("{};border-style:solid!important;border-color:#9a9a9a #eee #eee #9a9a9a!important;", attr(node, "style").unwrap_or_default()))); }
                    continue;
                }
                let button = matches!(own.as_str(), "button" | "submit" | "reset");
                let border = (look(doc, id, "border-top-width"), look(doc, id, "border-top-style"), look(doc, id, "border-top-color"));
                let all = |what: &str| ["right", "bottom", "left"].iter().all(|s| look(doc, id, &format!("border-{s}-{what}")) == look(doc, id, &format!("border-top-{what}")));
                let under = look(doc, id, "background-color");
                let edge = if off { "rgba(118, 118, 118, 0.3)" } else if button || own == "color" { "rgb(0, 0, 0)" } else { "rgb(118, 118, 118)" };
                let back = if own == "select" || (button || own == "color") && !off { "rgb(239, 239, 239)" } else if off && own != "list" { "rgba(239, 239, 239, 0.3)" } else { "rgb(255, 255, 255)" };
                // The page has said nothing about its edge or its colour, so it looks as the browser likes it.
                if !matches!(own.as_str(), "checkbox" | "radio" | "range" | "progress" | "meter" | "file" | "image" | "fieldset") && look(doc, id, "appearance") != "none" && border.1 != "none" && border.2 == edge && under == back && look(doc, id, "background-image") == "none"
                    && look(doc, id, "border-top-left-radius") == if own == "list" { "2px" } else { "0px" } && all("width") && all("style") && all("color") && border.0 == if button || border.1 == "inset" { "2px" } else { "1px" } && border.1 == if button { "outset" } else if matches!(own.as_str(), "textarea" | "select" | "list" | "color") { "solid" } else { "inset" }
                {
                    css.push_str(&format!("border:1px solid rgba(118,118,118,{})!important;border-radius:2px!important;", if off { 0.3 } else { 1.0 }));
                    if border.0 == "2px" { for side in ["top", "right", "bottom", "left"] { css.push_str(&format!("padding-{side}:{}px!important;", px(doc, id, &format!("padding-{side}")) + 1.0)); } }
                    // Out of use, it is drawn over what is already there.
                    if off && own != "select" { css.push_str(if button || own == "color" { "background-color:#eee!important;" } else { "background-color:#f8f8f8!important;" }); }
                    if own == "select" { css.push_str(if off { "background-color:rgba(239,239,239,0.3)!important;" } else { "background-color:#fff!important;" }); }
                }
                else if button && border.1 == "outset" && border.2 == "rgb(0, 0, 0)" && all("color") { css.push_str("border-style:solid!important;border-color:#a8a8a8 #545454 #545454 #a8a8a8!important;"); }
                // The corner to pull it by. A widget would take the place of the words.
                if own == "textarea" && ours(doc, id, "resize") != "none" && look(doc, id, "background-image") == "none" {
// Two strokes across the corner, at so many dots from it. The engine draws no pattern as small as the corner itself.
                    let across = (size.width as f64 + size.height as f64 - ["top", "right", "bottom", "left"].iter().map(|side| px(doc, id, &format!("border-{side}-width"))).sum::<f64>()) / 2f64.sqrt();
                    let at = |from: f64| format!("{}%", 100.0 - 100.0 * from / across);
                    let stroke = |from: f64| format!("transparent {0},#666 {0},#666 {1},transparent {1}", at(from + 0.35), at(from - 0.35));
                    css.push_str(&format!("background:linear-gradient(135deg,{},{}) padding-box!important;", stroke(7.8), stroke(5.3)));
                    css.push_str(&format!("background-color:{}!important;", if css.contains("#f8f8f8") { "#f8f8f8" } else { &under }));
                }
                if own == "select" && off { css.push_str(&format!("opacity:{}!important;", look(doc, id, "opacity").parse::<f64>().unwrap_or(1.0) * 0.7)); }
                // What an empty field asks for.
                if let Some(hint) = attr(node, "placeholder").filter(|h| !h.is_empty() && matches!(own.as_str(), "text" | "textarea"))
                    && node.element_data().and_then(|e| e.text_input_data()).is_some_and(|t| t.editor.raw_text().is_empty())
                {
                    hints.push((id, hint.to_string(), own == "textarea"));
                    css.push_str("color:#757575;");
                    css.push_str(&part(doc, id, "words", &names).split_terminator(';').filter(|one| ["color:", "font-size:", "font-style:", "font-weight:", "letter-spacing:", "font-family:", "text-align:"].iter().any(|own| one.starts_with(own))).map(|one| format!("{one}!important;")).collect::<String>());
                    let faint = look(doc, id, "--da-words-opacity");
                    if let Ok(faint) = faint.trim().parse::<f64>() && faint < 1.0 { css.push_str(&format!("color:color-mix(in srgb, {} {}%, transparent)!important;", Some(ours(doc, id, "words-color")).filter(|c| !c.is_empty()).unwrap_or("#757575".into()), faint * 100.0)); }
                }
                if let Some(svg) = drawn(doc, node, size.width as f64, size.height as f64, own == "checkbox" && some.contains(&id)) {
                    if own == "fieldset" { css.push_str("border-color:transparent!important;background-color:transparent!important;"); }
                    let inset = |side: &str| px(doc, id, &format!("padding-{side}")) + px(doc, id, &format!("border-{side}-width"));
                    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" overflow=\"visible\">{svg}</svg>", (size.width as f64).max(1.0), (size.height as f64).max(1.0));
                    if let Ok(tree) = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default()) { laid.push((id, Laid { tree, left: inset("left"), top: inset("top") })); }
                }
                if !css.is_empty() { styles.push((id, format!("{};{css}", attr(node, "style").unwrap_or_default()))); }
            }
            for (id, css) in styles { doc.mutate().set_attribute(id, html_name("style"), &css); }
            for (id, hint, many) in hints {
                doc.mutate().set_attribute(id, html_name("da-hint"), "");
                if let Some(own) = doc.get_node_mut(id).and_then(|n| n.element_data_mut()) { own.special_data = SpecialElementData::None; }
                if many { let words = doc.mutate().create_text_node(&hint); doc.mutate().append_children(id, &[words]); } else { doc.mutate().set_attribute(id, html_name("value"), &hint); }
            }
            laid
        }).into_iter().flatten().for_each(|(id, own)| pages.laid.push((page, id, Box::new(own))));
    }
}
