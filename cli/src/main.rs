mod fonts;
mod dom;
mod fit;
mod script;

use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request};

/// What a page may load: what is written in it, and nothing else. Local files are put in before it gets here.
struct Inside;
impl NetProvider for Inside {
    fn fetch(&self, _page: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url.to_string();
        let read = data_url::DataUrl::process(&url).ok().and_then(|d| d.decode_to_vec().ok());
        match read {
            Some((bytes, _)) => handler.bytes(url, Bytes::from(bytes)),
            None => handler.error(url, "not loaded".into()),
        }
    }
}

fn save(path: &str, (width, height, pixels): (u32, u32, Vec<u8>)) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("The picture could not be saved to {path}: {e}"))?;
    let mut out = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    out.set_color(png::ColorType::Rgba);
    out.set_depth(png::BitDepth::Eight);
    out.set_compression(png::Compression::Fast);
    out.write_header().and_then(|mut w| w.write_image_data(&pixels)).map_err(|e| e.to_string())
}

/// `render page.html [--png out.png]`: what screenshot.sh does with a page that is already made.
fn render(page: &str, png: Option<&str>) -> Result<String, String> {
    let html = std::fs::read_to_string(page).map_err(|e| format!("{page}: {e}"))?;
    let at = |mark: &str| html.split_once(mark).map(|(_, rest)| rest);
    let width: u32 = at("id=\"diff-anything-settings\"").and_then(|r| r.split_once("\"width\":")).and_then(|(_, r)| r.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(640);
    let pages = dom::Pages::new(&html, std::sync::Arc::new(Inside), width * 2 + 268 + 120, 900);
    let page = script::Page::open(pages)?;
    let read = |name: &str| page.ask(&format!("document.documentElement.getAttribute('data-diff-anything{name}')"));
    let result = page.ask("(document.getElementById('diff-anything-result') || {}).textContent || null")?.unwrap_or_default();
    match read("")?.as_deref() {
        Some("ready") => {}
        Some("failed") => return Err(format!("The page could not compare: {result}")),
        other => return Err(format!("The page did not finish comparing ({}).", other.unwrap_or("no state"))),
    }
    if let Some(path) = png {
        let size = read("-page")?.unwrap_or_default();
        let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or("The page did not say how big it is.")?;
        let picture = page.pages.borrow_mut().picture(w, h);
        save(path, picture)?;
    }
    Ok(result)
}

/// `probe page.html script.js width`: what a script says about a page, for comparing the layout with a browser's.
fn probe(page: &str, script: &str, width: u32) -> Result<String, String> {
    let read = |path: &str| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    let page = script::Page::open(dom::Pages::new(&read(page)?, std::sync::Arc::new(Inside), width, 900))?;
    Ok(page.ask(&read(script)?)?.unwrap_or_default())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let png = args.iter().position(|a| a == "--png").and_then(|i| args.get(i + 1)).cloned();
    let page = args.get(1).cloned().unwrap_or_default();
    // Deep pages are walked by recursion, in the layout and in the script.
    let work = std::thread::Builder::new().stack_size(256 << 20).spawn(move || match args.first().map(String::as_str) {
        Some("probe") => probe(&page, args.get(2).map_or("", |s| s), args.get(3).and_then(|w| w.parse().ok()).unwrap_or(640)),
        _ => render(&page, png.as_deref()),
    }).unwrap().join().unwrap();
    match work {
        Ok(out) => println!("{out}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1) }
    }
}
