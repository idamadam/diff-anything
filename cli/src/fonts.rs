//! Which installed font a page's font names come to. A browser looks past the names of the fonts there are: it takes
//! Liberation Sans for Arial if the system says so, and falls back to Times, not to the system's own idea of a serif.
use std::sync::{Arc, LazyLock, Mutex};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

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
        let mut page = HtmlProvider.parse_document(html, DocumentConfig { font_ctx: Some(self.0.clone()), ua_stylesheets: sheets(), ..config });
        crate::controls::group(&mut page.inner_mut());
        if html.contains("shadowrootmode") { crate::shadow::adopt(&mut page.inner_mut()); }
        page
    }
}

/// The engine's own style sheet, and what a browser has in its own for drawings. Nothing goes over from one style to
/// another bit by bit: a picture would catch it on its way, also where only this program changed something.
static OURS: LazyLock<UserAgentStylesheet> = LazyLock::new(|| UserAgentStylesheet::parse(&crate::boxes::sheet()));

pub fn sheets() -> Vec<UserAgentStylesheet> {
    vec![OURS.clone(), UserAgentStylesheet::parse("*,::before,::after{transition-duration:0s!important;transition-delay:0s!important}svg *{transform-origin:0 0}foreignObject *{transform-origin:50% 50%}")]
}

/// Whether the last look around found no font at all.
static NONE: AtomicBool = AtomicBool::new(false);

/// What fontconfig said about a name: it takes a millisecond to say it.
static SAID: Mutex<Vec<(String, Vec<String>)>> = Mutex::new(vec![]);

/// Asks about several names at once.
fn ask(names: &[String]) {
    let many = names.iter().filter(|name| !SAID.lock().unwrap().iter().any(|(known, _)| known == *name)).collect::<Vec<_>>();
    if many.len() < 2 { return }
    std::thread::scope(|s| for part in many.chunks(many.len().div_ceil(4)) { s.spawn(move || for name in part { said(name); }); });
}

fn said(name: &str) -> Vec<String> {
    if let Some((_, own)) = SAID.lock().unwrap().iter().find(|(known, _)| known == name) { return own.clone() }
    let own = same_as(name);
    SAID.lock().unwrap().push((name.into(), own.clone()));
    own
}

/// What to do about a machine without a font, as every text on the page would be missing.
pub fn missing() -> Result<(), String> {
    let where_to = if cfg!(target_os = "linux") { "Install some, such as the package fonts-liberation (Debian, Ubuntu), liberation-fonts (Fedora) or font-liberation (Alpine), or put .ttf files in ~/.local/share/fonts." } else { "Install some first." };
    if NONE.load(Relaxed) { Err(format!("There are no fonts on this machine, so text cannot be drawn. {where_to}")) } else { Ok(()) }
}

/// The machine's fonts, before anything of a page is known: the same for every page, so they are looked for once.
struct Base { fonts: FontContext, system: Option<FamilyId> }
static BASE: LazyLock<Mutex<Base>> = LazyLock::new(|| Mutex::new(base()));
/// What fontconfig puts forward for a page in English, or in no language it names.
#[cfg(target_os = "linux")]
static ENGLISH: LazyLock<Vec<String>> = LazyLock::new(|| in_order("en"));

/// Starts to look for fonts, while everything else is made ready.
pub fn begin() {
    static BEGUN: std::sync::Once = std::sync::Once::new();
    BEGUN.call_once(|| {
    let start = |act: fn()| { let _ = std::thread::Builder::new().spawn(act); };
    start(|| { LazyLock::force(&BASE); });
    start(|| { LazyLock::force(&OURS); });
    #[cfg(target_os = "linux")]
    start(|| { LazyLock::force(&ENGLISH); });
    #[cfg(target_os = "linux")]
    start(|| ask(&names(crate::TEMPLATE)));
    });
}

/// What a page gets for the names that name no font.
fn defaults() -> [(GenericFamily, &'static str); 5] {
    let mac = cfg!(target_os = "macos");
    [
        (GenericFamily::Serif, if mac { "Times" } else { "Times New Roman" }),
        (GenericFamily::SansSerif, if mac { "Helvetica" } else { "Arial" }),
        (GenericFamily::Monospace, if mac { "Menlo" } else { "Monospace" }),
        (GenericFamily::Cursive, if mac { "Apple Chancery" } else { "Comic Sans MS" }),
        (GenericFamily::Fantasy, if mac { "Papyrus" } else { "Impact" }),
    ]
}

fn base() -> Base {
    let mut fonts = FontContext { source_cache: SourceCache::new_shared(), collection: Collection::new(CollectionOptions { shared: false, system_fonts: true }) };
    #[cfg(target_os = "linux")]
    if fontconfig_sys::statics::LIB_RESULT.is_err() {
        by_hand(&mut fonts);
    }
    NONE.store(fonts.collection.family_names().next().is_none(), Relaxed);
    fonts.collection.register_fonts(Blob::new(Arc::new(blitz_dom::BULLET_FONT) as _), None);
    // `system-ui` first, as it is read off the system before anything is changed.
    let system = fonts.collection.generic_families(GenericFamily::SystemUi).next();
    let defaults = defaults();
    let plain = stands_for(&mut fonts, defaults[0].1);
    for (generic, name) in defaults {
        let spare = matches!(generic, GenericFamily::Cursive | GenericFamily::Fantasy).then_some(plain).flatten();
        if let Some(family) = stands_for(&mut fonts, name).or(spare) {
            fonts.collection.set_generic_families(generic, [family].into_iter());
        }
    }
    Base { fonts, system }
}

pub fn context(html: &str) -> FontContext {
    let one = crate::times::span("fonts: the machine's");
    let mac = cfg!(target_os = "macos");
    let (mut fonts, system) = { let base = BASE.lock().unwrap_or_else(|broken| broken.into_inner()); (base.fonts.clone(), base.system) };
    drop(one);
    let three = crate::times::span("fonts: fall back");
    #[cfg(target_os = "linux")]
    fall_back(&mut fonts, html);
    drop(three);
    let _four = crate::times::span("fonts: names");
    let names = names(html);
    ask(&names);
    for name in names {
        if installed(&mut fonts, &name).is_some() {
            continue;
        }
        let family = match name.as_str() {
            "system-ui" => system,
            "-apple-system" | "BlinkMacSystemFont" if mac => system,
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

/// Whether a typeface is one of the machine's, and not one that a page brought along.
pub fn is_installed(fonts: &mut FontContext, font: &parley::FontData) -> bool {
    use skrifa::{MetadataProvider, string::StringId};
    let Ok(face) = skrifa::FontRef::from_index(font.data.as_ref(), font.index) else { return false };
    [StringId::TYPOGRAPHIC_FAMILY_NAME, StringId::FAMILY_NAME].into_iter().filter_map(|id| face.localized_strings(id).english_or_first()).any(|name| {
        let Some(family) = fonts.collection.family_by_name(&name.to_string()) else { return false };
        family.fonts().iter().any(|own| own.load(Some(&mut fonts.source_cache)).is_some_and(|data| data.id() == font.data.id()))
    })
}

/// The font names a page could ask for: what follows the word "font" up to the end of a declaration, and the common ones.
fn names(html: &str) -> Vec<String> {
    let html = html.replace("&quot;", "\"").replace("&#39;", "'").replace("&#34;", "\"");
    // Buttons and fields are in Arial with no word about it in the page.
    let fields = ["<button", "<input", "<select", "createElement"].iter().any(|own| html.contains(own));
    let mut out: Vec<String> = COMMON.iter().filter(|name| html.contains(**name) || fields && **name == "Arial").map(|name| name.to_string()).collect();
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
    let mut find = |name: &str| installed(fonts, name).or_else(|| said(name).iter().find_map(|name| installed(fonts, name)));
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

/// Fonts that stand in for others by having the same widths, as fontconfig's own settings have them.
#[cfg(target_os = "linux")]
const SAME: &[(&str, &[&str])] = &[
    ("Arial", &["Arimo", "Liberation Sans", "Albany", "Albany AMT"]),
    ("Arial Narrow", &["Liberation Sans Narrow"]),
    ("Helvetica", &["Nimbus Sans", "Nimbus Sans L", "TeX Gyre Heros"]),
    ("Times New Roman", &["Tinos", "Liberation Serif", "Thorndale", "Thorndale AMT"]),
    ("Times", &["Nimbus Roman", "Nimbus Roman No9 L", "TeX Gyre Termes"]),
    ("Courier New", &["Cousine", "Liberation Mono", "Cumberland", "Cumberland AMT"]),
    ("Courier", &["Nimbus Mono PS", "Nimbus Mono", "Nimbus Mono L", "TeX Gyre Cursor"]),
    ("Calibri", &["Carlito"]),
    ("Cambria", &["Caladea"]),
    ("Georgia", &["Gelasio"]),
    ("Palatino", &["Palatino Linotype", "P052", "URW Palladio L", "TeX Gyre Pagella"]),
];

/// The fonts of a machine without fontconfig: what is in the usual folders, and the order that fontconfig tries them in.
#[cfg(target_os = "linux")]
fn by_hand(fonts: &mut FontContext) {
    use parley::fontique::{Script, ScriptExt};
    use std::path::PathBuf;
    const SANS: &[&str] = &["DejaVu Sans", "Noto Sans", "Liberation Sans", "Nimbus Sans", "Cantarell", "Ubuntu", "Roboto", "FreeSans"];
    const LAST: &[&str] = &["Unifont", "OpenSymbol", "Emoji", "Mono", "Serif"];
    let home = |name: &str, rest: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(|v| PathBuf::from(v).join(rest));
    let mut folders: Vec<PathBuf> = ["/usr/share/fonts", "/usr/local/share/fonts", "/usr/share/X11/fonts", "/run/current-system/sw/share/X11/fonts"].map(PathBuf::from).into();
    folders.extend(home("XDG_DATA_HOME", "fonts").or_else(|| home("HOME", ".local/share/fonts")).into_iter().chain(home("HOME", ".fonts")));
    fonts.collection.load_fonts_from_paths(folders);

    // The plain sans first, then the others by name, and last the ones for a purpose of their own.
    let mut names: Vec<String> = fonts.collection.family_names().map(String::from).collect();
    names.sort_by_key(|name| (SANS.iter().position(|sans| sans == name).unwrap_or(SANS.len()), LAST.iter().any(|last| name.contains(last)), name.clone()));
    let all: Vec<FamilyId> = names.iter().filter_map(|name| installed(fonts, name)).collect();
    for (generic, firsts) in [
        (GenericFamily::SystemUi, SANS),
        (GenericFamily::SansSerif, SANS),
        (GenericFamily::Serif, &["DejaVu Serif", "Noto Serif", "Liberation Serif", "Nimbus Roman", "FreeSerif"]),
        (GenericFamily::Monospace, &["DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono", "Ubuntu Mono", "Nimbus Mono PS", "FreeMono"]),
        (GenericFamily::Emoji, &["Noto Color Emoji", "Twemoji", "Noto Emoji"]),
    ] {
        let first = firsts.iter().find_map(|name| installed(fonts, name));
        let any = all.first().copied().filter(|_| generic != GenericFamily::Emoji);
        fonts.collection.set_generic_families(generic, first.or(any).into_iter());
    }

    // For each script, the fonts that have its letters.
    let maps: Vec<_> = all.iter().filter_map(|id| {
        let font = fonts.collection.family(*id)?.default_font()?.clone();
        Some((*id, font.load(Some(&mut fonts.source_cache))?, font.charmap_index()))
    }).collect();
    let maps: Vec<_> = maps.iter().filter_map(|(id, data, index)| Some((*id, index.charmap(data.as_ref())?))).collect();
    for (script, sample) in Script::all_samples() {
        // The samples are the first letters of a script. For some those are marks that few fonts have, so take common ones.
        let sample = match &script.to_bytes() { b"Arab" => "ابجد", b"Hebr" => "אבגד", b"Grek" => "αβγδ", b"Cyrl" => "абвг", _ => sample };
        let has = |map: &parley::fontique::Charmap| 4 * sample.chars().filter(|c| map.map(*c).is_some_and(|glyph| glyph != 0)).count() >= 3 * sample.chars().count();
        fonts.collection.set_fallbacks(*script, maps.iter().filter(|(_, map)| has(map)).map(|(id, _)| *id));
    }
    // Signs and arrows belong to no script.
    fonts.collection.set_fallbacks(Script::from_bytes(*b"Zyyy"), all.into_iter());
}

/// Where a sign that the page's own fonts don't have comes from: as in Chrome, the first that has it, in the order that
/// fontconfig gives for a language and nothing else. Emoji have a font of their own.
#[cfg(target_os = "linux")]
fn fall_back(fonts: &mut FontContext, html: &str) {
    use parley::fontique::{FallbackKey, Language, Script, ScriptExt};
    // Which of the fonts for Chinese characters comes first goes by the language of the page.
    let lang = ["ja", "ko", "zh", "zh-CN", "zh-TW", "zh-HK", "zh-Hans", "zh-Hant"].into_iter().find(|lang| html.contains(&format!("lang=\"{lang}\""))).unwrap_or("en");
    let order = if lang == "en" { &*ENGLISH } else { &in_order(lang) };
    let plain: Vec<FamilyId> = order.iter().filter_map(|name| fonts.collection.family_id(name)).collect();
    if plain.is_empty() { return }
    if let (Some(first), Ok(mut all)) = (plain.first_chunk::<3>(), parley::NOT_NAMED.write()) && !all.contains(first) { all.push(*first); }
    let emoji = emoji(fonts, html);
    // The engine looks at everything fontconfig has for "serif" before it looks here, so this comes first there too.
    for generic in [GenericFamily::Serif, GenericFamily::SansSerif, GenericFamily::Monospace, GenericFamily::Cursive, GenericFamily::Fantasy, GenericFamily::SystemUi] {
        let first = fonts.collection.generic_families(generic).next();
        fonts.collection.set_generic_families(generic, first.into_iter().chain(emoji).chain(plain.iter().copied()));
    }
    for (script, _) in Script::all_samples() { fonts.collection.set_fallbacks(*script, plain.iter().copied()); }
    for script in [*b"Zyyy", *b"Zinh", *b"Hani"] { fonts.collection.set_fallbacks(Script::from_bytes(script), plain.iter().copied()); }
    if let Ok(own) = Language::parse(lang) { fonts.collection.set_fallbacks(FallbackKey::new(Script::from_bytes(*b"Hani"), Some(&own)), plain.into_iter()); }
}

/// What is an emoji without anything to say so. Of the rest, such as a heart or a warning sign, a page gets the plain one.
#[cfg(target_os = "linux")]
const EMOJI: &[(u32, u32)] = &[
    (0x200D, 0x200D), (0x231A, 0x231B), (0x23E9, 0x23EC), (0x23F0, 0x23F0), (0x23F3, 0x23F3), (0x25FD, 0x25FE), (0x2614, 0x2615), (0x2648, 0x2653),
    (0x267F, 0x267F), (0x2693, 0x2693), (0x26A1, 0x26A1), (0x26AA, 0x26AB), (0x26BD, 0x26BE), (0x26C4, 0x26C5), (0x26CE, 0x26CE), (0x26D4, 0x26D4),
    (0x26EA, 0x26EA), (0x26F2, 0x26F3), (0x26F5, 0x26F5), (0x26FA, 0x26FA), (0x26FD, 0x26FD), (0x2705, 0x2705), (0x270A, 0x270B), (0x2728, 0x2728),
    (0x274C, 0x274C), (0x274E, 0x274E), (0x2753, 0x2755), (0x2757, 0x2757), (0x2795, 0x2797), (0x27B0, 0x27B0), (0x27BF, 0x27BF), (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50), (0x2B55, 0x2B55), (0xFE0F, 0xFE0F), (0x1F004, 0x1F004), (0x1F0CF, 0x1F0CF), (0x1F18E, 0x1F18E), (0x1F191, 0x1F19A),
    (0x1F1E6, 0x1F201), (0x1F21A, 0x1F21A), (0x1F22F, 0x1F22F), (0x1F232, 0x1F236), (0x1F238, 0x1F23A), (0x1F250, 0x1F251), (0x1F300, 0x1F320),
    (0x1F32D, 0x1F335), (0x1F337, 0x1F37C), (0x1F37E, 0x1F393), (0x1F3A0, 0x1F3CA), (0x1F3CF, 0x1F3D3), (0x1F3E0, 0x1F3F0), (0x1F3F4, 0x1F3F4),
    (0x1F3F8, 0x1F43E), (0x1F440, 0x1F440), (0x1F442, 0x1F4FC), (0x1F4FF, 0x1F53D), (0x1F54B, 0x1F54E), (0x1F550, 0x1F567), (0x1F57A, 0x1F57A),
    (0x1F595, 0x1F596), (0x1F5A4, 0x1F5A4), (0x1F5FB, 0x1F64F), (0x1F680, 0x1F6C5), (0x1F6CC, 0x1F6CC), (0x1F6D0, 0x1F6D2), (0x1F6D5, 0x1F6D7),
    (0x1F6DC, 0x1F6DF), (0x1F6EB, 0x1F6EC), (0x1F6F4, 0x1F6FC), (0x1F7E0, 0x1F7EB), (0x1F7F0, 0x1F7F0), (0x1F90C, 0x1F93A), (0x1F93C, 0x1F945),
    (0x1F947, 0x1F9FF), (0x1FA70, 0x1FAFF), (0xE0020, 0xE007F),
];

/// The font for emoji, for those signs alone, if the page may have any.
#[cfg(target_os = "linux")]
fn emoji(fonts: &mut FontContext, html: &str) -> Option<FamilyId> {
    let known = |c: u32| c > 0x200D && EMOJI.iter().any(|(a, b)| (*a..=*b).contains(&c));
    if !html.contains("&#") && !html.contains('\\') && !html.chars().any(|c| known(c as u32)) { return None }
    let family = ["Noto Color Emoji", "Twemoji", "Twitter Color Emoji", "JoyPixels"].iter().find_map(|name| fonts.collection.family_by_name(name))?;
    fonts.collection.set_generic_families(GenericFamily::Emoji, [family.id()].into_iter());
    let data = family.default_font()?.load(Some(&mut fonts.source_cache))?;
    let only = parley::fontique::UnicodeRangeSet::new(EMOJI.iter().map(|(a, b)| *a..=*b));
    fonts.collection.register_fonts(data, Some(FontInfoOverride { family_name: Some("da-emoji"), unicode_range: Some(&only), ..Default::default() })).first().map(|(id, _)| *id)
}

/// The families that fontconfig puts forward for a language, best first.
#[cfg(target_os = "linux")]
fn in_order(lang: &str) -> Vec<String> {
    use fontconfig_sys::*;
    use std::ffi::{CStr, CString};
    let (Ok(fc), Ok(lang)) = (&*statics::LIB_RESULT, CString::new(lang)) else { return vec![] };
    let mut out: Vec<String> = vec![];
    // SAFETY: the pattern and the set are made and freed here, and what they hold is copied out before that.
    unsafe {
        let pattern = (fc.FcPatternCreate)();
        if pattern.is_null() { return out }
        (fc.FcPatternAddBool)(pattern, c"scalable".as_ptr(), 1);
        (fc.FcPatternAddString)(pattern, c"lang".as_ptr(), lang.as_ptr().cast());
        (fc.FcConfigSubstitute)(std::ptr::null_mut(), pattern, FcMatchPattern);
        (fc.FcDefaultSubstitute)(pattern);
        let mut result = FcResultMatch;
        let set = (fc.FcFontSort)(std::ptr::null_mut(), pattern, 0, std::ptr::null_mut(), &mut result);
        if !set.is_null() {
            for at in 0..(*set).nfont as usize {
                let mut text = std::ptr::null_mut();
                if (fc.FcPatternGetString)(*(*set).fonts.add(at), c"family".as_ptr(), 0, &mut text) == FcResultMatch {
                    let name = CStr::from_ptr(text.cast()).to_string_lossy().into_owned();
                    if !out.contains(&name) { out.push(name); }
                }
            }
            (fc.FcFontSetDestroy)(set);
        }
        (fc.FcPatternDestroy)(pattern);
    }
    out
}

/// As Chrome does it: every family fontconfig puts in, up to the last it holds to be as good as the one asked for.
/// What comes after that is only a guess at something similar.
#[cfg(target_os = "linux")]
fn same_as(name: &str) -> Vec<String> {
    use fontconfig_sys::*;
    use std::ffi::{CStr, CString, c_char, c_int};
    type GetWithBinding = unsafe extern "C" fn(*const FcPattern, *const c_char, c_int, *mut [u64; 2], *mut c_int) -> FcResult;
    let by_hand = || SAME.iter().find(|(of, _)| of.eq_ignore_ascii_case(name)).map_or(vec![], |(_, same)| same.iter().map(|name| name.to_string()).collect());
    let Ok(fc) = &*statics::LIB_RESULT else { return by_hand() };
    // The one call that the bindings leave out. The library is open already, so this only finds it again.
    // They also have the size of a value wrong, and fontconfig then writes over what lies beside it: a value is a number for
    // its kind and then a pointer or a double.
    // SAFETY: loading fontconfig runs nothing but its own start, and the type is the one in its header.
    let library = unsafe { libloading::Library::new("libfontconfig.so.1") };
    let Some(get_with_binding) = library.as_ref().ok().and_then(|l| unsafe { l.get::<GetWithBinding>(b"FcPatternGetWithBinding\0") }.ok()) else { return by_hand() };
    let Ok(name) = CString::new(name) else { return vec![] };
    let (mut out, mut sure) = (vec![], 0);
    // SAFETY: the pattern is made and freed here, and what it holds is copied out before that.
    unsafe {
        let pattern = (fc.FcPatternCreate)();
        if pattern.is_null() {
            return out;
        }
        (fc.FcPatternAddString)(pattern, c"family".as_ptr(), name.as_ptr().cast());
        (fc.FcConfigSubstitute)(std::ptr::null_mut(), pattern, FcMatchPattern);
        for at in 0.. {
            let (mut value, mut binding) = ([0u64; 2], 0);
            if get_with_binding(pattern, c"family".as_ptr(), at, &mut value, &mut binding) != FcResultMatch {
                break;
            }
            let mut text = std::ptr::null_mut();
            if (fc.FcPatternGetString)(pattern, c"family".as_ptr(), at, &mut text) == FcResultMatch {
                out.push(CStr::from_ptr(text.cast()).to_string_lossy().into_owned());
            }
            if binding != 0 {
                sure = out.len();
            }
        }
        (fc.FcPatternDestroy)(pattern);
    }
    out.truncate(sure);
    out
}
