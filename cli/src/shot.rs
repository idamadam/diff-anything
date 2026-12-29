//! Opens a finished page, waits for it, and takes its data and its picture: ../skills/diff-anything/scripts/screenshot.sh.
use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request};

use crate::{dom, fonts, picture, script};

/// What a page may load: what is written in it, and what it links to on the web. Local files are put in before it gets here.
pub struct Inside;
/// How many things were asked for so far.
pub static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl NetProvider for Inside {
    fn fetch(&self, _page: usize, request: Request, handler: Box<dyn NetHandler>) {
        ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let url = request.url.to_string();
        let read = data_url::DataUrl::process(&url).ok().and_then(|d| d.decode_to_vec().ok());
        match read {
            Some((bytes, _)) => handler.bytes(url, Bytes::from(picture::plain(bytes))),
            None => {
                if crate::web::is_web(&url) {
                    match crate::web::get(&url) {
                        crate::web::Got::File(bytes, from) => return handler.bytes(from, Bytes::from(picture::plain(bytes.to_vec()))),
                        crate::web::Got::Not(why) => crate::guest::say(format!("Not loaded, it is on the web: {url} ({why})")),
                        crate::web::Got::Spare => {}
                    }
                }
                handler.error(url, "not loaded".into())
            }
        }
    }
}

pub fn save(path: &str, (width, height, pixels): &(u32, u32, Vec<u8>)) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("The picture could not be saved to {path}: {e}"))?;
    let _span = crate::times::span("write the png");
    picture::write(std::io::BufWriter::new(file), *width, *height, pixels).map_err(|e| format!("The picture could not be saved to {path}: {e}"))
}

/// Where the small copy of a picture goes: for whoever only wants to check it. A model pays for a picture by its dots,
/// and this has a quarter of them.
pub fn small_name(path: &std::path::Path) -> std::path::PathBuf { path.with_extension("small.png") }

/// At one dot to a pixel, each the mean of four.
fn small(path: &str, (width, height, pixels): &(u32, u32, Vec<u8>)) -> Result<(), String> {
    if !SMALL.load(std::sync::atomic::Ordering::Relaxed) { return Ok(()); }
    let (wide, w, h) = (*width as usize * 4, *width as usize / 2, *height as usize / 2);
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let (one, two) = (&pixels[2 * y * wide..][..w * 8], &pixels[(2 * y + 1) * wide..][..w * 8]);
        for (a, b) in one.chunks_exact(8).zip(two.chunks_exact(8)) { for c in 0..4 { out.push(((a[c] as u32 + a[c + 4] as u32 + b[c] as u32 + b[c + 4] as u32 + 2) / 4) as u8); } }
    }
    save(&small_name(path.as_ref()).to_string_lossy(), &(w as u32, h as u32, out))
}

/// Whether a small copy is wanted: where an agent reads what is printed, and not for the scripts' own commands.
pub static SMALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The page once its script is done, and what it found.
fn read(html: &str, width: u32, height: u32) -> Result<(script::Page, String, (u32, u32)), String> {
    let (pages, engine) = dom::Pages::new(html, std::sync::Arc::new(Inside), width, height, script::Engine::new);
    let page = script::Page::open(pages, engine?)?;
    fonts::missing()?;
    let read = |name: &str| page.ask(&format!("document.documentElement.getAttribute('data-diff-anything{name}')"));
    let result = page.ask("(document.getElementById('diff-anything-result') || {}).textContent || null")?.unwrap_or_default();
    match read("")?.as_deref() {
        Some("ready") => {}
        // One thing wrong to a line, as the shell says it.
        Some("failed") => return Err(format!("The page could not compare: {}", result.replace("\\n", "\n"))),
        Some("empty") => return Err("The page's two slots are still empty: put the before and the after HTML in them first.".into()),
        _ => return Err(format!("The page did not finish comparing.{}", page.fault.borrow().as_ref().map(|f| format!(" Its script stopped: {}", f.lines().next().unwrap_or_default())).unwrap_or_default())),
    }
    if let Some(missing) = read("-missing")?.filter(|m| !m.is_empty()) {
        return Err(format!("The notes file names changes that are not in this comparison: {missing}. Read the numbers from a --json run of these same two files."));
    }
    let size = read("-page")?.unwrap_or_default();
    let size = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("The page did not say how big it is.")?;
    Ok((page, result, size))
}

/// Reads the page as its script left it, and saves its picture. `width` is the one in its settings.
pub fn shot(html: &str, width: u32, png: Option<&str>) -> Result<String, String> { look(html, width, png, None, |_, _| true).map(|found| found.0) }

/// The same, and what the finished page answers to a question of ours. `keep` is told both, and says whether this is the
/// page to take a picture of.
pub fn look(html: &str, width: u32, png: Option<&str>, asks: Option<&str>, keep: impl Fn(&str, &str) -> bool + Send + Sync + 'static) -> Result<(String, String), String> {
    fonts::begin();
    let (html, png, asks) = (html.to_string(), png.map(str::to_string), asks.map(str::to_string));
    crate::guest::watched(move || take(&html, width, png.as_deref(), asks.as_deref(), &keep))?
}

fn take(html: &str, width: u32, png: Option<&str>, asks: Option<&str>, keep: &dyn Fn(&str, &str) -> bool) -> Result<(String, String), String> {
    // Never cleaned up, as the program ends soon after: that would take as long as a small layout.
    let (page, result, (w, h)) = read(html, width * 2 + 268 + 120, 900)?;
    let mut page = std::mem::ManuallyDrop::new(page);
    let asking = crate::times::span("script: words");
    if asks.is_some() { page.read_words()?; }
    let answer = asks.map(|asks| page.ask(asks)).transpose()?.flatten().unwrap_or_default();
    drop(asking);
    let kept = keep(&result, &answer);
    if let Some(path) = png && kept {
        let places = crate::times::span("places");
        // The picture is taken in a window as big as the page. Where that changes the layout, the page is drawn again in it.
        let before = page.pages.borrow_mut().places();
        page.pages.borrow_mut().resize(w, h);
        let after = page.pages.borrow_mut().places();
        if after != before { page = std::mem::ManuallyDrop::new(read(html, w, h)?.0); }
        drop(places);
        let picture = page.pages.borrow_mut().picture(w, h);
        std::thread::scope(|all| {
            let small = all.spawn(|| small(path, &picture));
            save(path, &picture).and(small.join().unwrap_or_else(|_| Err("The small copy could not be made.".into())))
        })?;
    }
    Ok((result, answer))
}

/// The width in a finished page's own settings.
pub fn width_of(html: &str) -> u32 {
    html.split_once("id=\"diff-anything-settings\"").and_then(|(_, r)| r.split_once("\"width\":")).and_then(|(_, r)| r.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(640)
}

/// The data as the page wrote it, with where the page and the picture went.
pub fn told(result: &str, page: &str, png: Option<&str>) -> String {
    let path = |path: &str| crate::inline::whole(path.as_ref()).to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let open = result.trim_end().strip_suffix('}').unwrap_or(result);
    let picture = png.map(|p| format!("  ,\"picture\": \"{}\"\n", path(p))).unwrap_or_default();
    format!("{open}\n{picture}  ,\"engine\": \"diff-anything\"\n  ,\"pageFile\": \"{}\"\n}}", path(page))
}
