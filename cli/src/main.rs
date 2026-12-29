mod dom;
mod drawing;
mod fit;
mod fonts;
mod inline;
mod pages;
mod picture;
mod reader;
mod script;
mod shot;

/// `render page.html [--png out.png]`: what screenshot.sh does with a page that is already made.
fn render(args: &[String]) -> Result<String, String> {
    let png = args.iter().position(|a| a == "--png").and_then(|i| args.get(i + 1)).map(String::as_str);
    let page = args.first().cloned().unwrap_or_default();
    let html = std::fs::read_to_string(&page).map_err(|e| format!("{page}: {e}"))?;
    shot::shot(&html, shot::width_of(&html), png)
}

/// `probe page.html script.js width`: what a script says about a page, for comparing the layout with a browser's.
fn probe(args: &[String]) -> Result<String, String> {
    let read = |at: usize| args.get(at).ok_or("Usage: probe page.html script.js width".to_string()).and_then(|path| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}")));
    let width = args.get(2).and_then(|w| w.parse().ok()).unwrap_or(640);
    let page = script::Page::open(dom::Pages::new(&read(0)?, std::sync::Arc::new(shot::Inside), width, 900))?;
    Ok(page.ask(&read(1)?)?.unwrap_or_default())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Deep pages are walked by recursion, in the layout and in the script.
    let work = std::thread::Builder::new().stack_size(256 << 20).spawn(move || match args.first().map(String::as_str) {
        Some("render") => render(&args[1..]),
        Some("page") => pages::page_command(&args[1..]),
        Some("start") => pages::start_command(&args[1..]),
        Some("read-pictures") => pages::read_command(&args[1..]),
        Some("probe") => probe(&args[1..]),
        _ => Err("Usage: diff-anything render|page|start|read-pictures ...".into()),
    });
    match work.unwrap().join().unwrap() {
        Ok(out) => println!("{out}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1) }
    }
}
