//! Which installed font a page's font names come to. A browser looks past the names of the fonts there are: it takes
//! Liberation Sans for Arial if the system says so, and falls back to Times, not to the system's own idea of a serif.
use std::sync::Arc;

use blitz_dom::{Document, DocumentConfig, DocumentMutator, FontContext, HtmlParserProvider, NodeId, UserAgentStylesheet};
use blitz_html::HtmlProvider;
use parley::GenericFamily;
use parley::fontique::{Blob, Collection, CollectionOptions, FamilyId, FontInfoOverride, SourceCache};

/// Names a style sheet can hold away from the word "font", in a variable.
const COMMON: &[&str] = &[
    "Arial", "Helvetica", "Helvetica Neue", "Times", "Times New Roman", "Courier", "Courier New", "Georgia", "Verdana",
    "Cambria", "Calibri", "Segoe UI", "Roboto", "Menlo", "Monaco", "Consolas", "SF Pro Text", "SF Pro Display", "SF Mono",
    "system-ui", "-apple-system", "BlinkMacSystemFont", "ui-sans-serif", "ui-serif", "ui-monospace", "ui-rounded",
];

/// Parses what is in an iframe with the same fonts as the page around it, which reads them once.
pub struct Provider(pub FontContext);
impl HtmlParserProvider for Provider {
    fn parse_inner_html<'m, 'doc>(&self, change: &'m mut DocumentMutator<'doc>, node: NodeId, html: &str) {
        HtmlProvider.parse_inner_html(change, node, html);
    }
    fn parse_document(&self, html: &str, config: DocumentConfig) -> Box<dyn Document> {
        HtmlProvider.parse_document(html, DocumentConfig { font_ctx: Some(self.0.clone()), ua_stylesheets: sheets(), ..config })
    }
}

/// The engine's own style sheet, and what a browser has in its own for drawings.
pub fn sheets() -> Vec<UserAgentStylesheet> {
    vec![UserAgentStylesheet::default_sheet(), UserAgentStylesheet::parse("svg *{transform-origin:0 0}foreignObject *{transform-origin:50% 50%}")]
}

pub fn context(html: &str) -> FontContext {
    let mut fonts = FontContext { source_cache: SourceCache::new_shared(), collection: Collection::new(CollectionOptions { shared: false, system_fonts: true }) };
    fonts.collection.register_fonts(Blob::new(Arc::new(blitz_dom::BULLET_FONT) as _), None);
    let mac = cfg!(target_os = "macos");
    let defaults = [
        (GenericFamily::Serif, if mac { "Times" } else { "Times New Roman" }),
        (GenericFamily::SansSerif, if mac { "Helvetica" } else { "Arial" }),
        (GenericFamily::Monospace, if mac { "Menlo" } else { "Monospace" }),
        (GenericFamily::Cursive, if mac { "Apple Chancery" } else { "Comic Sans MS" }),
        (GenericFamily::Fantasy, if mac { "Papyrus" } else { "Impact" }),
    ];
    // `system-ui` first, as it is read off the system before anything is changed.
    let system: Vec<FamilyId> = fonts.collection.generic_families(GenericFamily::SystemUi).collect();
    let plain = stands_for(&mut fonts, defaults[0].1);
    for (generic, name) in defaults {
        let spare = matches!(generic, GenericFamily::Cursive | GenericFamily::Fantasy).then_some(plain).flatten();
        if let Some(family) = stands_for(&mut fonts, name).or(spare) {
            fonts.collection.set_generic_families(generic, [family].into_iter());
        }
    }
    for name in names(html) {
        if installed(&mut fonts, &name).is_some() {
            continue;
        }
        let family = match name.as_str() {
            "system-ui" => system.first().copied(),
            "-apple-system" | "BlinkMacSystemFont" if mac => system.first().copied(),
            _ => stands_for(&mut fonts, &name),
        };
        let Some(family) = family.and_then(|id| fonts.collection.family(id)) else { continue };
        let mut seen = vec![];
        for font in family.fonts() {
            if !seen.contains(&font.source().id()) {
                seen.push(font.source().id());
                if let Some(data) = font.load(Some(&mut fonts.source_cache)) {
                    fonts.collection.register_fonts(data, Some(FontInfoOverride { family_name: Some(&name), ..Default::default() }));
                }
            }
        }
    }
    fonts
}

/// The font names a page could ask for: what follows the word "font" up to the end of a declaration, and the common ones.
fn names(html: &str) -> Vec<String> {
    let html = html.replace("&quot;", "\"").replace("&#39;", "'").replace("&#34;", "\"");
    let mut out: Vec<String> = COMMON.iter().filter(|name| html.contains(**name)).map(|name| name.to_string()).collect();
    for rest in html.split("font").skip(1) {
        let Some(value) = rest.strip_prefix("-family").unwrap_or(rest).trim_start().strip_prefix([':', '=']) else { continue };
        let value = value.trim_start().trim_start_matches('"');
        for name in value.split([';', '}', '<', '>', '\n']).next().unwrap_or("").split(',').take(12) {
            // `font: 600 14px/1.5 "Inter"` has the name last.
            let name = name.trim();
            let name = name.split_once(['"', '\'']).map_or(name, |(_, quoted)| quoted).trim_matches(['"', '\'', ' ']);
            let name = name.split(['"', '\'']).next().unwrap_or("");
            let name = if name.contains(|c: char| c.is_ascii_digit()) { name.rsplit(' ').next().unwrap_or("") } else { name };
            if (2..40).contains(&name.len()) && !out.iter().any(|known| known == name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// The installed family the system gives for a name, if it holds that they are the same or that one is preferred for the other.
fn stands_for(fonts: &mut FontContext, name: &str) -> Option<FamilyId> {
    // Chrome tries these for each other, whatever the system says.
    let twin = [("Helvetica", "Arial"), ("Courier", "Courier New"), ("Times", "Times New Roman")]
        .iter()
        .find_map(|(a, b)| if name.eq_ignore_ascii_case(a) { Some(*b) } else { name.eq_ignore_ascii_case(b).then_some(*a) });
    let mut find = |name: &str| installed(fonts, name).or_else(|| same_as(name).iter().find_map(|name| installed(fonts, name)));
    find(name).or_else(|| find(twin?))
}

/// A family there is, in outlines: old systems also have a Helvetica and a Courier made of dots, for one size each.
fn installed(fonts: &mut FontContext, name: &str) -> Option<FamilyId> {
    let family = fonts.collection.family_by_name(name)?;
    let data = family.default_font()?.load(Some(&mut fonts.source_cache))?;
    matches!(data.as_ref().get(..4)?, [0, 1, 0, 0] | b"OTTO" | b"ttcf" | b"true").then(|| family.id())
}

#[cfg(not(target_os = "linux"))]
fn same_as(_: &str) -> Vec<String> {
    vec![]
}

/// As Chrome does it: every family fontconfig puts in, up to the last it holds to be as good as the one asked for.
/// What comes after that is only a guess at something similar.
#[cfg(target_os = "linux")]
fn same_as(name: &str) -> Vec<String> {
    use fontconfig_sys::*;
    use std::ffi::{CStr, CString, c_char, c_int};
    unsafe extern "C" {
        fn FcPatternGetWithBinding(p: *const FcPattern, object: *const c_char, n: c_int, value: *mut FcValue, binding: *mut c_int) -> FcResult;
    }
    let Ok(name) = CString::new(name) else { return vec![] };
    let (mut out, mut sure) = (vec![], 0);
    // SAFETY: the pattern is made and freed here, and what it holds is copied out before that.
    unsafe {
        let pattern = FcPatternCreate();
        if pattern.is_null() {
            return out;
        }
        FcPatternAddString(pattern, c"family".as_ptr(), name.as_ptr().cast());
        FcConfigSubstitute(std::ptr::null_mut(), pattern, FcMatchPattern);
        for at in 0.. {
            let (mut value, mut binding) = (std::mem::zeroed::<FcValue>(), 0);
            if FcPatternGetWithBinding(pattern, c"family".as_ptr(), at, &mut value, &mut binding) != FcResultMatch {
                break;
            }
            let mut text = std::ptr::null_mut();
            if FcPatternGetString(pattern, c"family".as_ptr(), at, &mut text) == FcResultMatch {
                out.push(CStr::from_ptr(text.cast()).to_string_lossy().into_owned());
            }
            if binding != 0 {
                sure = out.len();
            }
        }
        FcPatternDestroy(pattern);
    }
    out.truncate(sure);
    out
}
