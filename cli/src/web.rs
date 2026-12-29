//! What a compared page links to on the web: style sheets, fonts and pictures, as Chrome loads them. Only links that stand
//! in the page as it was written, or in a style sheet it links to, are ever asked for. A script in it can't make up another,
//! so it has no way to send anything out.
use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::{Arc, LazyLock, Mutex, atomic::{AtomicU64, Ordering::Relaxed}};
use std::time::Duration;

use url::Url;

/// What came of asking for a link.
#[derive(Clone)]
pub enum Got {
    File(Arc<Vec<u8>>, String),
    /// Why there is nothing.
    Not(String),
    /// Nobody needs it: a font for letters that are not on the page.
    Spare,
}

#[derive(Default)]
struct Known { got: HashMap<String, Got>, allowed: HashSet<String>, wanted: HashMap<String, bool>, down: HashMap<String, String> }
static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Default::default);
/// The last page that was looked through.
static LAST: AtomicU64 = AtomicU64::new(0);

const MOST: u64 = 40 << 20;
/// Google gives each browser the fonts it can read, going by this.
const NAME: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 diff-anything";

pub fn is_web(url: &str) -> bool { url.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://")) || url.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) }

/// Loads all of a page's links at once, before the page is laid out.
pub fn prepare(html: &str) {
    if !html.contains("http:") && !html.contains("https:") && !html.contains("HTTP") { return }
    let own = crate::guest::print(html);
    if LAST.swap(own, Relaxed) == own { return }
    let used = LazyCell::new(|| letters(html));
    let (mut todo, mut lazy) = (vec![], vec![]);
    links(html, &mut todo, &mut lazy);
    styles(html, None, &used, &mut todo, &mut lazy, true);
    // A style sheet can link to others, and to fonts.
    for _ in 0..6 {
        let fresh: Vec<String> = {
            let mut known = KNOWN.lock().unwrap();
            known.allowed.extend(todo.iter().chain(&lazy).cloned());
            let mut fresh: Vec<String> = todo.drain(..).filter(|url| !known.got.contains_key(url) && known.wanted.get(url) != Some(&false)).collect();
            fresh.sort();
            fresh.dedup();
            fresh
        };
        lazy.clear();
        if fresh.is_empty() { return }
        let next = Mutex::new(fresh.iter());
        std::thread::scope(|s| for _ in 0..fresh.len().min(8) { s.spawn(|| loop { let Some(url) = next.lock().unwrap().next() else { break }; ask(url); }); });
        for url in &fresh {
            if let Some((css, from)) = sheet(url) { styles(&css, Url::parse(&from).ok().as_ref(), &used, &mut todo, &mut lazy, false); }
        }
    }
}

/// What a link in the page leads to.
pub fn get(url: &str) -> Got {
    let known = { let known = KNOWN.lock().unwrap(); if known.wanted.get(url) == Some(&false) { return Got::Spare } if !known.allowed.contains(url) { return Got::Not("a script asked for it".into()) } known.got.get(url).cloned() };
    known.unwrap_or_else(|| ask(url))
}

/// The style sheet that a link led to, and where it came from in the end.
pub fn sheet(url: &str) -> Option<(String, String)> {
    match KNOWN.lock().unwrap().got.get(url) { Some(Got::File(bytes, from)) if !binary(bytes) => Some((String::from_utf8_lossy(bytes).into(), from.clone())), _ => None }
}
fn binary(bytes: &[u8]) -> bool { bytes[..bytes.len().min(400)].contains(&0) }

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(5))).timeout_global(Some(Duration::from_secs(15))).user_agent(NAME)
        // The machine's own certificates, as an office may have its own.
        .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .build().new_agent()
});

fn ask(url: &str) -> Got {
    let host = Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default();
    // A machine with no way out is asked once, not for every link.
    let down = KNOWN.lock().unwrap().down.get(&host).cloned();
    let got = match down { Some(why) => Got::Not(why), None => match fetch(url) {
        Ok((bytes, from)) => Got::File(Arc::new(bytes), from),
        Err((why, all)) => { if all { KNOWN.lock().unwrap().down.insert(host, why.clone()); } Got::Not(why) }
    } };
    KNOWN.lock().unwrap().got.insert(url.into(), got.clone());
    got
}

/// The file and where it came from, or why not and whether the whole host is out of reach.
fn fetch(url: &str) -> Result<(Vec<u8>, String), (String, bool)> {
    use ureq::ResponseExt;
    let mut answer = AGENT.get(url).call().map_err(|e| match e { ureq::Error::StatusCode(code) => (format!("the answer was {code}"), false), e => (e.to_string(), true) })?;
    let kind = answer.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
    if kind.starts_with("text/html") { return Err(("it is a page".into(), false)) }
    let from = answer.get_uri().to_string();
    let mut bytes = vec![];
    answer.body_mut().as_reader().take(MOST + 1).read_to_end(&mut bytes).map_err(|e| (e.to_string(), false))?;
    if bytes.len() as u64 > MOST { return Err(("it is too big".into(), false)) }
    Ok((bytes, from))
}

/// Text as a page means it: `&amp;` is `&`.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest[1..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '#')).map_or(rest.len(), |n| n + 1);
        let name = &rest[1..end];
        let close = rest[end..].starts_with(';');
        let number = name.strip_prefix('#').and_then(|n| match n.strip_prefix(['x', 'X']) { Some(hex) => u32::from_str_radix(hex, 16).ok(), None => n.parse().ok() }).and_then(char::from_u32);
        let named = || web_atoms::NAMED_ENTITIES.get(&*format!("{name};")).filter(|(one, _)| *one != 0).map(|(one, two)| [char::from_u32(*one), char::from_u32(*two).filter(|c| *c != '\0')]);
        match number.map(|c| [Some(c), None]).or_else(|| close.then(named).flatten()) {
            Some(all) => { out.extend(all.into_iter().flatten()); rest = &rest[end + close as usize..]; }
            None => { out.push('&'); rest = &rest[1..]; }
        }
    }
    out + rest
}

/// Every letter that the page can come to show: as it is, as `&rarr;`, or as `\2192` in a style sheet or a script.
fn letters(html: &str) -> HashSet<u32> {
    let mut out: HashSet<u32> = plain(html).chars().flat_map(|c| [c as u32].into_iter().chain(c.to_uppercase().map(|c| c as u32)).chain(c.to_lowercase().map(|c| c as u32))).collect();
    for (at, _) in html.match_indices('\\') {
        let rest = html[at + 1..].trim_start_matches(['u', 'x', '{']);
        let end = rest.bytes().take(6).take_while(u8::is_ascii_hexdigit).count();
        for end in 2..=end { if let Ok(code) = u32::from_str_radix(&rest[..end], 16) { out.insert(code); } }
    }
    out
}

/// The link, if it is a whole one to the web.
fn whole(link: &str, base: Option<&Url>) -> Option<String> {
    let link = link.trim();
    if link.is_empty() || link.contains(['{', '<', '\\']) { return None }
    let url = match base { Some(base) => base.join(link).ok()?, None => Url::parse(link).ok()? };
    matches!(url.scheme(), "http" | "https").then(|| url.to_string())
}

/// What a page's own tags link to: style sheets and pictures. `lazy`: what may be asked for, and is only fetched then.
fn links(html: &str, todo: &mut Vec<String>, lazy: &mut Vec<String>) {
    for (at, _) in html.match_indices('<') {
        let rest = &html[at + 1..];
        let name = rest[..rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(0)].to_ascii_lowercase();
        if !matches!(name.as_str(), "link" | "img" | "image" | "source" | "video" | "input") { continue }
        let all = attributes(&rest[name.len()..]);
        let said = |key: &str| all.iter().find(|(own, _)| own == key).map(|(_, v)| plain(v));
        match name.as_str() {
            "link" if said("rel").is_some_and(|r| r.to_ascii_lowercase().split_whitespace().any(|r| r == "stylesheet")) => todo.extend(said("href").and_then(|v| whole(&v, None))),
            "link" => {}
            "video" => todo.extend(said("poster").and_then(|v| whole(&v, None))),
            "image" => todo.extend(said("href").or(said("xlink:href")).and_then(|v| whole(&v, None))),
            _ => {
                if name != "source" { todo.extend(said("src").and_then(|v| whole(&v, None))); }
                lazy.extend(said("srcset").iter().flat_map(|v| v.split_whitespace()).filter_map(|v| whole(v.trim_end_matches(','), None)));
            }
        }
    }
}

fn attributes(tag: &str) -> Vec<(String, &str)> {
    let mut out = vec![];
    let mut rest = tag;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/')).unwrap_or(rest.len());
        if end == 0 { return out }
        let name = rest[..end].to_ascii_lowercase();
        rest = rest[end..].trim_start();
        let Some(value) = rest.strip_prefix('=') else { out.push((name, "")); continue };
        let value = value.trim_start();
        let (own, after) = match value.chars().next() {
            Some(q @ ('"' | '\'')) => { let Some(end) = value[1..].find(q) else { return out }; (&value[1..=end], &value[end + 2..]) }
            _ => value.split_at(value.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(value.len())),
        };
        out.push((name, own));
        rest = after;
    }
}

/// What style sheets link to. A font is only for the letters that it says it has.
fn styles(css: &str, base: Option<&Url>, used: &LazyCell<HashSet<u32>, impl FnOnce() -> HashSet<u32>>, todo: &mut Vec<String>, lazy: &mut Vec<String>, page: bool) {
    let text = if page { css.replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&") } else { crate::controls::without_comments(css) };
    let mut fonts = vec![];
    for (at, _) in text.match_indices("@font-face") {
        let end = text[at..].find('}').map_or(text.len(), |n| at + n);
        let rule = &text[at..end];
        fonts.push(at..end);
        let need = rule.split_once("unicode-range").and_then(|(_, r)| r.split_once(':')).is_none_or(|(_, r)| ranges(r.split(';').next().unwrap_or(r)).any(|(from, to)| if to - from < 1000 { (from..=to).any(|c| used.contains(&c)) } else { used.iter().any(|c| (from..=to).contains(c)) }));
        let all: Vec<String> = urls(rule).filter_map(|u| whole(u, base)).collect();
        let mut known = KNOWN.lock().unwrap();
        for url in &all { *known.wanted.entry(url.clone()).or_insert(false) |= need; }
        if need { todo.extend(all.first().cloned()); }
        lazy.extend(all);
    }
    for (at, _) in text.match_indices("@import") {
        // A link to Google Fonts has a `;` in it, so the quotes or the brackets say where it ends.
        let said = text[at + 7..].trim_start();
        let link = if said.starts_with("url(") { urls(said).next().unwrap_or("") } else { said.get(1..).and_then(|s| s.split(['"', '\'']).next()).unwrap_or("") };
        todo.extend(whole(link, base));
    }
    // A picture may be for something that is not there.
    lazy.extend(urls(&text).filter_map(|u| whole(u, base)));
}

fn urls(css: &str) -> impl Iterator<Item = &str> {
    css.split("url(").skip(1).filter_map(|rest| { let rest = rest.trim_start(); match rest.chars().next()? { q @ ('"' | '\'') => rest[1..].split(q).next(), _ => rest.split(')').next().map(str::trim) } })
}

fn ranges(said: &str) -> impl Iterator<Item = (u32, u32)> + '_ {
    said.split(',').filter_map(|one| {
        let one = one.trim().trim_start_matches(['U', 'u']).trim_start_matches('+');
        let (from, to) = one.split_once('-').unwrap_or((one, one));
        Some((u32::from_str_radix(&from.replace('?', "0"), 16).ok()?, u32::from_str_radix(&to.replace('?', "F"), 16).ok()?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_read_as_a_page_means_them() {
        let (mut todo, mut lazy) = (vec![], vec![]);
        links("<link rel=preconnect href=https://a.b><LINK href='https://f.g/css2?family=A&amp;display=swap' rel=\"stylesheet\"><img alt='>' src=https://a.b/c.png><a href=https://no.no><img src='x.png' srcset='https://a.b/1.png 1x, https://a.b/2.png 2x'>", &mut todo, &mut lazy);
        assert_eq!(todo, ["https://f.g/css2?family=A&display=swap", "https://a.b/c.png"]);
        assert_eq!(lazy, ["https://a.b/1.png", "https://a.b/2.png"]);
    }

    #[test]
    fn a_font_is_for_its_letters() {
        let used = LazyCell::new(|| letters("Hi &rarr; <i>\\2713</i> &#233;"));
        for c in ['H', '→', '✓', 'é'] { assert!(used.contains(&(c as u32)), "{c}"); }
        let (mut todo, mut lazy) = (vec![], vec![]);
        styles("@import 'more.css?a;b'; @font-face{src:url(a.woff2);unicode-range:U+0-FF, U+131}@font-face{src:url('b.woff2');unicode-range:U+4??}.x{background:url(c.png)}", Url::parse("https://a.test/s/x.css").ok().as_ref(), &used, &mut todo, &mut lazy, false);
        assert_eq!(todo, ["https://a.test/s/a.woff2", "https://a.test/s/more.css?a;b"]);
        assert!(matches!(get("https://a.test/s/b.woff2"), Got::Spare));
        // A script's own.
        assert!(matches!(get("https://a.test/s/c.png?what=I-saw"), Got::Not(_)));
    }
}
