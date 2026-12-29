//! The fonts a page gets. The layout engine only knows the names of the fonts that are installed. A browser also
//! gives Arial to a page that asks for it on a machine that has Liberation Sans, and has its own idea of what
//! `serif` is. So the fonts are listed here under those names as well.

use parley::FontContext;
use parley::fontique::{Blob, Collection, CollectionOptions, FontInfoOverride, GenericFamily, SourceCache};
use std::sync::Arc;

/// Names that pages ask for, and that a machine may have another font for.
#[cfg(target_os = "linux")]
const ASKED: &[&str] = &[
    "Arial", "Helvetica", "Helvetica Neue", "Segoe UI", "Roboto", "-apple-system", "BlinkMacSystemFont", "ui-sans-serif", "ui-serif",
    "ui-monospace", "ui-rounded", "system-ui", "SF Pro Text", "SF Pro Display", "SF Mono", "SFMono-Regular", "Menlo", "Monaco", "Consolas", "Georgia", "Verdana",
    "Tahoma", "Times", "Times New Roman", "Courier", "Courier New", "Calibri", "Cambria", "Palatino", "Palatino Linotype", "Garamond", "Trebuchet MS",
    "Impact", "Comic Sans MS", "Lucida Console", "Lucida Grande", "Arial Black", "Arial Narrow", "Century Gothic", "Bookman", "Symbol",
    "Arimo", "Tinos", "Cousine", "Carlito", "Caladea", "Ubuntu", "Cantarell", "Oxygen", "Noto Sans", "Noto Serif", "Open Sans", "Fira Sans", "Droid Sans",
    "Nimbus Sans", "Nimbus Roman", "Gelasio", "Andale Mono",
];

pub fn installed() -> FontContext {
    let mut fonts = FontContext {
        source_cache: SourceCache::new_shared(),
        collection: Collection::new(CollectionOptions { shared: false, system_fonts: true }),
    };
    fonts.collection.register_fonts(Blob::new(Arc::new(blitz_dom::BULLET_FONT) as _), None);
    #[cfg(target_os = "linux")]
    {
        let found = linux::stand_ins(ASKED);
        for (asked, stands_in) in &found {
            also_called(&mut fonts, stands_in, asked);
        }
        // What Chrome's own settings name for these.
        let named = |fonts: &mut FontContext, name: &str| fonts.collection.family_id(name);
        let plain = named(&mut fonts, "Times New Roman");
        for (kind, name) in [(GenericFamily::Serif, "Times New Roman"), (GenericFamily::SansSerif, "Arial"), (GenericFamily::Cursive, "Comic Sans MS"), (GenericFamily::Fantasy, "Impact")] {
            if let Some(id) = named(&mut fonts, name).or(plain) {
                let rest: Vec<_> = fonts.collection.generic_families(kind).filter(|other| *other != id).collect();
                fonts.collection.set_generic_families(kind, std::iter::once(id).chain(rest));
            }
        }
    }
    fonts
}

/// Lists a font under one more name.
#[cfg(target_os = "linux")]
fn also_called(fonts: &mut FontContext, name: &str, other: &str) {
    if name.eq_ignore_ascii_case(other) || fonts.collection.family_id(other).is_some() {
        return;
    }
    let Some(family) = fonts.collection.family_by_name(name) else { return };
    let mut seen = vec![];
    // The first to be listed is the last to be tried.
    for font in family.fonts().iter().rev() {
        if seen.contains(&font.source().id()) {
            continue;
        }
        seen.push(font.source().id());
        if let Some(data) = font.load(Some(&mut fonts.source_cache)) {
            fonts.collection.register_fonts(data, Some(FontInfoOverride { family_name: Some(other), ..Default::default() }));
        }
    }
}

/// Which installed font stands in for one that is not, by the rules Chrome has for it on Linux.
#[cfg(target_os = "linux")]
mod linux {
    use fontconfig_sys::constants::FC_FAMILY;
    use fontconfig_sys::*;
    use std::ffi::{CStr, CString};

    /// Fonts made to take the same room as each other.
    const ALIKE: &[&[&str]] = &[
        &["Arial", "Arimo", "Liberation Sans"],
        &["Times New Roman", "Liberation Serif", "Tinos"],
        &["Courier New", "Cousine", "Liberation Mono"],
        &["Calibri", "Carlito"],
        &["Cambria", "Caladea"],
        &["Georgia", "Gelasio"],
        &["Arial Narrow", "Liberation Sans Narrow"],
    ];
    /// Names tried when the first has nothing.
    const OTHER: &[(&str, &str)] = &[("Helvetica", "Arial"), ("Arial", "Helvetica"), ("Times", "Times New Roman"), ("Times New Roman", "Times"), ("Courier", "Courier New"), ("Courier New", "Courier")];

    pub fn stand_ins(asked: &[&str]) -> Vec<(String, String)> {
        // SAFETY: each pattern is made, used and freed here, and the names read from it are copied out first.
        unsafe {
            let config = FcInitLoadConfigAndFonts();
            if config.is_null() {
                return vec![];
            }
            let out = asked.iter().filter_map(|name| {
                let other = OTHER.iter().find(|(from, _)| from == name).map(|(_, to)| *to);
                let found = stand_in(config, name).or_else(|| stand_in(config, other?))?;
                Some((name.to_string(), found))
            }).collect();
            FcConfigDestroy(config);
            out
        }
    }

    unsafe fn stand_in(config: *mut FcConfig, name: &str) -> Option<String> {
        unsafe {
            let family = CString::new(name).ok()?;
            let pattern = FcPatternCreate();
            FcPatternAddString(pattern, FC_FAMILY.as_ptr(), family.as_ptr() as *const FcChar8);
            FcConfigSubstitute(config, pattern, FcMatchPattern);
            FcDefaultSubstitute(pattern);
            let asked = family_of(pattern, 0).unwrap_or_default();
            let mut result = FcResultNoMatch;
            let found = FcFontMatch(config, pattern, &mut result);
            let mut out = None;
            if !found.is_null() {
                let first = family_of(found, 0);
                let mut at = 0;
                while let Some(one) = family_of(found, at) {
                    let alike = ALIKE.iter().any(|set| [name, one.as_str()].iter().all(|n| set.iter().any(|own| own.eq_ignore_ascii_case(n))));
                    if one.eq_ignore_ascii_case(&asked) || one.eq_ignore_ascii_case(name) || alike {
                        out = first;
                        break;
                    }
                    at += 1;
                }
                FcPatternDestroy(found);
            }
            FcPatternDestroy(pattern);
            out
        }
    }

    unsafe fn family_of(pattern: *mut FcPattern, at: i32) -> Option<String> {
        unsafe {
            let mut out: *mut FcChar8 = std::ptr::null_mut();
            (FcPatternGetString(pattern, FC_FAMILY.as_ptr(), at, &mut out) == FcResultMatch).then(|| CStr::from_ptr(out as *const _).to_string_lossy().into_owned())
        }
    }
}
