//! The script files that lie beside a compared page. Chrome runs those that a tag in the page names, as long as the
//! picture is made in the page's folder, so they run here as well. What a script asks for itself is never read.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A page as it was read: its folder, its text and the files its script tags name.
struct Beside { folder: PathBuf, html: String, names: Vec<String> }
static PAGES: Mutex<Vec<Arc<Beside>>> = Mutex::new(Vec::new());

/// The file for a link from a page. A browser goes by the page's folder, and never by a folder further up for "/x.js".
fn find(folder: &Path, link: &str) -> Option<PathBuf> {
    let name = link.trim().split(['?', '#']).next()?;
    let name = percent(name);
    if name.is_empty() || name.starts_with(['/', '\\']) || name.contains(':') { return None }
    let file = folder.join(name);
    // Nothing but scripts, whatever a link points at.
    (matches!(file.extension()?.to_str()?.to_ascii_lowercase().as_str(), "js" | "mjs" | "cjs") && file.is_file()).then_some(file)
}
fn percent(name: &str) -> String {
    let (b, mut out, mut at) = (name.as_bytes(), vec![], 0);
    while at < b.len() {
        let hex = if b[at] == b'%' { name.get(at + 1..at + 3).and_then(|two| u8::from_str_radix(two, 16).ok()) } else { None };
        out.push(hex.unwrap_or(b[at]));
        at += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into()
}

/// Keeps a page that is about to be compared, so that its scripts can be found.
pub fn note(folder: &Path, html: &str) {
    let names: Vec<String> = crate::web::script_names(html).into_iter().filter(|name| find(folder, name).is_some()).collect();
    if names.is_empty() { return }
    let mut all = PAGES.lock().unwrap();
    if all.iter().any(|own| own.folder == folder && own.html == html) { return }
    all.push(Arc::new(Beside { folder: folder.into(), html: html.into(), names }));
}

/// What all of them say, for the letters that they can show.
pub fn all() -> String {
    PAGES.lock().unwrap().iter().flat_map(|own| own.names.iter().filter_map(|name| find(&own.folder, name)).collect::<Vec<_>>()).filter_map(|file| std::fs::read(file).ok()).map(|b| String::from_utf8_lossy(&b).into_owned()).collect::<Vec<_>>().join("\n")
}

/// The pages that what a frame shows can be, the likeliest first: both sides can have a file of the same name.
#[derive(Clone, Default)]
pub struct Of(Vec<Arc<Beside>>);
pub fn of(shown: &str) -> Of {
    let mut all = PAGES.lock().unwrap().clone();
    all.sort_by_key(|own| !shown.contains(own.html.trim()));
    Of(all)
}

impl Of {
    /// The code in a file that a tag of the page names.
    pub fn script(&self, link: &str) -> Option<String> {
        let own = self.0.iter().find(|own| own.names.iter().any(|name| name == link.trim()))?;
        Some(String::from_utf8_lossy(&std::fs::read(find(&own.folder, link)?).ok()?).into())
    }
}
