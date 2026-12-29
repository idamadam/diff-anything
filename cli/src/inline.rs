//! Puts the local files a page links to inside it: stylesheets, what they import, fonts and images.
//! A port of ../skills/diff-anything/scripts/inline.sh, and it opens only what that would.
use std::path::{Component, Path, PathBuf};

const SPACE: &[char] = &[' ', '\t', '\n', '\r'];

/// A whole path with its `.` and `..` worked out, without following links: what `cd` and `pwd` make of it.
pub fn whole(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in std::path::absolute(path).unwrap_or_else(|_| path.into()).components() {
        if part == Component::ParentDir { out.pop(); } else if part != Component::CurDir { out.push(part); }
    }
    out
}

/// The file a link means: beside what links to it, or for "/x.css" up the folders.
fn find(folder: &Path, link: &str) -> Option<PathBuf> {
    let name = link.split(['?', '#']).next()?.replace("%20", " ");
    if !name.starts_with('/') { return Some(folder.join(name)).filter(|f| f.is_file()); }
    for at in folder.ancestors() {
        let file = at.join(name.trim_start_matches('/'));
        if file.is_file() { return Some(file); }
        if at.join(".git").exists() { break; }
    }
    None
}

/// Where the value of an attribute is in a tag.
fn value(tag: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let low = tag.to_ascii_lowercase();
    for (at, _) in low.match_indices(name) {
        if !low[..at].ends_with(SPACE) { continue; }
        let Some(rest) = low[at + name.len()..].trim_start_matches(SPACE).strip_prefix('=') else { continue };
        let rest = rest.trim_start_matches(SPACE);
        let from = low.len() - rest.len();
        if let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\''))
            && let Some(end) = rest[1..].find(quote) { return Some(from + 1..from + 1 + end); }
        let end = rest.find([' ', '\t', '\n', '\r', '>']).unwrap_or(rest.len());
        if end > 0 { return Some(from..from + end); }
    }
    None
}

/// The next link in the text, as (from, to).
fn next(text: &str) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    let tag = |rest: &[u8], name: &[u8]| rest.len() > 5 && rest[..5].eq_ignore_ascii_case(name) && matches!(rest[5], b' ' | b'\t' | b'\n' | b'\r');
    let img = |rest: &[u8]| rest.len() > 4 && rest[..4].eq_ignore_ascii_case(b"<img") && matches!(rest[4], b' ' | b'\t' | b'\n' | b'\r');
    for at in 0..b.len() {
        let rest = &b[at..];
        let end = match b[at] {
            b'<' if tag(rest, b"<link") || img(rest) => b'>',
            b'u' if rest.starts_with(b"url(") => b')',
            b'@' if rest.starts_with(b"@import") => b';',
            _ => continue,
        };
        if let Some(long) = rest.iter().position(|c| *c == end) { return Some((at, at + long + 1)); }
    }
    None
}

pub fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for three in bytes.chunks(3) {
        let n = (three[0] as u32) << 16 | (*three.get(1).unwrap_or(&0) as u32) << 8 | *three.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { out.push(if i <= three.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    out
}

/// What was found for a link, or nothing to leave the text as it is.
fn open(folder: &Path, link: &str, css: bool, missing: &mut Vec<String>) -> Option<(PathBuf, String)> {
    if link.is_empty() || link.starts_with('#') || link.starts_with("//") || link.contains(':') { return None; }
    let Some(file) = find(folder, link) else { missing.push(link.into()); return None };
    let ending = file.extension()?.to_string_lossy().to_ascii_lowercase();
    // Only what a page shows is put in, whatever a link points at.
    let kind = match ending.as_str() {
        "css" if css => "text/css".into(),
        _ if css => return None,
        "png" | "gif" | "webp" | "avif" => format!("image/{ending}"),
        "jpg" | "jpeg" => "image/jpeg".into(),
        "svg" => "image/svg+xml".into(),
        "woff" | "woff2" | "ttf" | "otf" => format!("font/{ending}"),
        _ => return None,
    };
    Some((file, kind))
}

fn asset(folder: &Path, link: &str, missing: &mut Vec<String>) -> Option<String> {
    let (file, kind) = open(folder, link, false, missing)?;
    Some(format!("data:{kind};base64,{}", base64(&std::fs::read(file).ok()?)))
}

fn sheet(folder: &Path, link: &str, deep: usize, missing: &mut Vec<String>) -> Option<String> {
    let (file, _) = open(folder, link, true, missing)?;
    if deep >= 6 { return Some(String::new()); }
    let text = String::from_utf8_lossy(&std::fs::read(&file).ok()?).into_owned();
    Some(fill(&text, file.parent()?, deep + 1, missing))
}

fn fill(text: &str, folder: &Path, deep: usize, missing: &mut Vec<String>) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some((from, to)) = next(rest) {
        let found = &rest[from..to];
        out.push_str(&rest[..from]);
        rest = &rest[to..];
        // What is in the file already, such as a font as data, goes straight through.
        if found.len() > 4000 { out.push_str(found); continue; }
        let put = if let Some(inside) = found.strip_prefix("url(") {
            asset(folder, inside.trim_end_matches(')').trim_matches([' ', '\t', '"', '\'']), missing).map(|d| format!("url({d})"))
        } else if let Some(inside) = found.strip_prefix("@import") {
            let inside = inside.trim_start_matches(SPACE);
            let inside = inside.strip_prefix("url(").map_or(inside, |i| i.trim_start_matches([' ', '\t']));
            let inside = inside.strip_prefix(['"', '\'']).unwrap_or(inside);
            let end = inside.find(['"', '\'', ')', ';']).unwrap_or(inside.len());
            let when = inside[end..].strip_prefix(['"', '\'']).unwrap_or(&inside[end..]).trim_start_matches([' ', '\t']);
            let when = when.strip_prefix(')').unwrap_or(when).trim_end_matches(';').trim_matches(SPACE);
            sheet(folder, &inside[..end], deep, missing).map(|css| if when.is_empty() { css } else { format!("@media {when} {{{css}}}") })
        } else if found[..5].eq_ignore_ascii_case("<link") {
            let read = |name| value(found, name).map(|at| &found[at]).unwrap_or_default();
            let link = read("href");
            let web = link.starts_with("//") || link.split_once(':').is_some_and(|(s, _)| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphabetic()));
            if link.is_empty() || web || !read("rel").to_ascii_lowercase().split(' ').any(|r| r == "stylesheet") { None } else {
                let media = match read("media") { "" => String::new(), m => format!(" media=\"{m}\"") };
                Some(format!("<style{media}>{}</style>", sheet(folder, link, deep, missing).unwrap_or_default()))
            }
        } else {
            value(found, "src").and_then(|at| Some(format!("{}{}{}", &found[..at.start], asset(folder, &found[at.clone()], missing)?, &found[at.end..])))
        };
        out.push_str(put.as_deref().unwrap_or(found));
    }
    out.push_str(rest);
    out
}

/// The page with its files in it, and the links that lead nowhere.
pub fn inline(page: &Path) -> std::io::Result<(String, Vec<String>)> {
    let text = String::from_utf8_lossy(&std::fs::read(page)?).into_owned();
    let mut missing = vec![];
    let page = whole(page);
    let out = fill(&text, page.parent().unwrap_or(Path::new("/")), 0, &mut missing);
    Ok((out, missing))
}
