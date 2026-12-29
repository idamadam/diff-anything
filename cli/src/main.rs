mod dom;
mod drawing;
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Deep pages are walked by recursion, in the layout and in the script.
    let work = std::thread::Builder::new().stack_size(256 << 20).spawn(move || match args.first().map(String::as_str) {
        Some("render") => render(&args[1..]),
        Some("page") => pages::page_command(&args[1..]),
        Some("start") => pages::start_command(&args[1..]),
        Some("read-pictures") => pages::read_command(&args[1..]),
        _ => Err("Usage: diff-anything render|page|start|read-pictures ...".into()),
    });
    match work.unwrap().join().unwrap() {
        Ok(out) => println!("{out}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1) }
    }
}
