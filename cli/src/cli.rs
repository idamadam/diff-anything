//! What was asked for: the words on the command line, checked before any work is done.
use std::path::{Path, PathBuf};

use crate::{Failure, inline::whole, wrong};

pub const HELP: &str = "\
diff-anything: draws what changed between two HTML files or two screenshots, with your words on it. Two steps:

1. diff-anything before.html after.html --out PICTURE.png     (or before.png after.png)
   Reads both files, draws the picture, and lists every difference as a, b, c... No need to open or diff the files first.
2. diff-anything annotate PICTURE.png     with your words on stdin
   Step 1 prints how. It checks the result: nothing overlaps, no word is cut.

That is all a picture needs, also with many small changes. Only for JSON, another layout or a theme: --help more
Several ideas for one screen, in one picture beside today's version: diff-anything ideas --help
";
pub const MORE: &str = include_str!("help/more.txt");
pub const IDEAS: &str = include_str!("help/ideas.txt");
pub const PAGE: &str = include_str!("help/page.txt");
pub const PICTURES: &str = include_str!("help/pictures.txt");

/// Everything that decides what the page looks like, and is kept for drawing it again.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub width: u32,
    pub labels: (String, String),
    pub fit: Option<u32>,
    pub layout: String,
    pub bands: bool,
    pub close_ups: String,
    pub theme: Option<PathBuf>,
    /// For two pictures: how many dots there are to a pixel.
    pub scale: Option<String>,
}

impl Default for Look {
    fn default() -> Self { Look { width: 640, labels: ("Before".into(), "After".into()), fit: None, layout: "auto".into(), bands: false, close_ups: "auto".into(), theme: None, scale: None } }
}

/// One option about the look, and its value if it takes one.
pub type Set = (String, String);

#[derive(Debug, PartialEq)]
pub enum Ask {
    Help(&'static str),
    /// A compare page that is already made.
    Render { page: PathBuf, png: Option<PathBuf> },
    /// `wide` is whether a width was given: else the page's own is used.
    Compare { before: PathBuf, after: PathBuf, look: Look, wide: bool, picture: PathBuf, /** Whether somebody gave it that name. */ named: bool, page: Option<PathBuf>, notes: Option<String>, json: bool },
    /// Today's version, and the ideas after it.
    Ideas { files: Vec<PathBuf>, look: Look, wide: bool, picture: PathBuf, page: Option<PathBuf>, notes: Option<String>, json: bool },
    /// `out`: another place for the annotated picture than over the one that was drawn.
    Annotate { picture: PathBuf, out: Option<PathBuf>, page: Option<PathBuf>, notes: Option<String>, json: bool, set: Vec<Set> },
}

const VALUED: &[&str] = &["--labels", "--fit", "--close-ups", "--theme", "--width", "--scale"];
const FLAGS: &[&str] = &["--side", "--stack", "--bands"];

fn exists(path: &Path) -> Result<PathBuf, Failure> {
    if path.is_file() { Ok(whole(path)) } else { Err(wrong(format!("No such file: {}", path.display()))) }
}

/// The project's own look: diff-theme.json here or in a folder above, as far up as the top of the repository.
fn nearest_theme() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    for folder in here.ancestors() {
        let file = folder.join("diff-theme.json");
        if file.is_file() { return Some(file); }
        if folder.join(".git").exists() || Some(folder) == home.as_deref() { break; }
    }
    None
}

fn place(path: &str, ending: &[&str]) -> Result<PathBuf, Failure> {
    let mut file = whole(Path::new(path));
    if file.extension().is_none() && !file.is_dir() { file.set_extension(ending[0]); }
    let folder = file.parent().unwrap_or(Path::new("/"));
    if !folder.is_dir() { return Err(wrong(format!("No such folder: {}", folder.display()))); }
    let end = file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if !ending.contains(&end.as_str()) || file.is_dir() { return Err(wrong(format!("\"{path}\" should end in .{}, such as diff.{}.", ending.join(" or ."), ending[0]))); }
    Ok(file)
}

/// Puts what was asked about the look into it.
pub fn dress(look: &mut Look, set: &[Set]) -> Result<(), Failure> {
    for (name, value) in set {
        let number = || value.parse::<u32>().ok().filter(|_| value.bytes().all(|c| c.is_ascii_digit())).ok_or_else(|| wrong(format!("{name} takes a whole number of pixels, not \"{value}\".")));
        match name.as_str() {
            "--width" => look.width = number()?.max(120),
            "--fit" => look.fit = Some(number()?),
            "--labels" => {
                let mut two = value.split(',').map(|l| l.trim_matches(' ').to_string());
                look.labels = (two.next().unwrap_or_default(), two.next().unwrap_or_default());
            }
            "--close-ups" if ["auto", "chosen", "none"].contains(&value.as_str()) => look.close_ups = value.clone(),
            "--close-ups" => return Err(wrong(format!("--close-ups takes auto, chosen or none, not \"{value}\"."))),
            "--theme" => look.theme = if value == "none" { None } else { Some(exists(Path::new(value))?) },
            "--bands" => look.bands = true,
            "--scale" => look.scale = Some(value.clone()),
            layout => look.layout = layout[2..].into(),
        }
    }
    Ok(())
}

pub fn read(args: &[String]) -> Result<Ask, Failure> {
    let command = args.first().map(String::as_str).unwrap_or("");
    if args.is_empty() || command == "help" || args.iter().any(|a| a == "--help" || a == "-h") {
        return Ok(Ask::Help(match args.iter().rfind(|a| !a.starts_with('-') && *a != "help").map(String::as_str) { Some("more" | "annotate") => MORE, Some("ideas") => IDEAS, Some("page" | "start") => PAGE, Some("pictures" | "read-pictures") => PICTURES, _ => HELP }));
    }
    // A file of that name is still a file to compare.
    let named = ["annotate", "render", "ideas"].into_iter().find(|c| *c == command);
    let (mut files, mut out, mut page, mut notes, mut json, mut set) = (vec![], None, None, None, false, Vec::<Set>::new());
    let mut rest = args[named.is_some() as usize..].iter();
    while let Some(arg) = rest.next() {
        if !arg.starts_with("--") { files.push(arg.clone()); continue; }
        let (name, joined) = match arg.split_once('=') { Some((n, v)) => (n, Some(v.to_string())), None => (arg.as_str(), None) };
        let mut value = || joined.clone().or_else(|| rest.next().cloned()).ok_or_else(|| wrong(format!("{name} needs a value after it.")));
        match name {
            "--out" if named != Some("render") => out = Some(value()?),
            "--png" if named != Some("annotate") => out = match (out, value()?) { (Some(o), v) if o.ends_with(".html") || o.ends_with(".htm") => { page = Some(o); Some(v) } (_, v) => Some(v) },
            "--html" if named != Some("render") => page = Some(value()?),
            "--notes" if named != Some("render") => notes = Some(value()?),
            "--json" => json = true,
            "--width" if named == Some("annotate") => return Err(wrong("--width changes what is measured, so it goes with the two files: diff-anything before.html after.html --width N")),
            _ if named != Some("render") && VALUED.contains(&name) => set.push((name.into(), value()?)),
            _ if named != Some("render") && FLAGS.contains(&name) => set.push((name.into(), String::new())),
            _ => return Err(wrong(format!("There is no option {name}. See diff-anything --help."))),
        }
    }

    if named == Some("render") {
        let [page] = &files[..] else { return Err(wrong("render takes one page: diff-anything page compare.html --png diff.png")) };
        return Ok(Ask::Render { page: exists(Path::new(page))?, png: out.map(|p| place(&p, &["png"])).transpose()? });
    }
    if named == Some("annotate") {
        let (picture, notes) = match &files[..] {
            [picture] => (picture, notes),
            [picture, words] if notes.is_none() => (picture, Some(words.clone())),
            _ => return Err(wrong("Name the picture to annotate:\n  diff-anything annotate diff.png <<'END'\n  a: short title | what it means\n  END")),
        };
        dress(&mut Look::default(), &set)?;
        return Ok(Ask::Annotate { picture: whole(Path::new(picture)).with_extension("png"), out: out.map(|p| place(&p, &["png"])).transpose()?, page: page.map(|p| place(&p, &["html", "htm"])).transpose()?, notes, json, set });
    }
    if named == Some("ideas") {
        if files.len() < 2 || files.len() > 7 { return Err(wrong("Give today's version first, then one to six ideas:\n  diff-anything ideas today.html idea1.html idea2.html idea3.html --width 390 --out ideas.png")); }
        let files = files.iter().map(|f| exists(Path::new(f))).collect::<Result<Vec<_>, _>>()?;
        if let Some((name, _)) = set.iter().find(|(name, _)| name != "--width" && name != "--theme") { return Err(wrong(format!("There is no option {name} for ideas. See diff-anything ideas --help."))); }
        if files.iter().any(|f| !f.extension().is_some_and(|e| ["html", "htm"].iter().any(|own| e.eq_ignore_ascii_case(own)))) { return Err(wrong("Ideas are HTML files. Save each as a page first: words are read from it, and a picture has none.")); }
        let mut look = Look::default();
        if !set.iter().any(|(name, _)| name == "--theme") { look.theme = nearest_theme(); }
        dress(&mut look, &set)?;
        return Ok(Ask::Ideas { files, look, wide: set.iter().any(|(name, _)| name == "--width"), picture: place(out.as_deref().unwrap_or("ideas.png"), &["png"])?, page: page.map(|p| place(&p, &["html", "htm"])).transpose()?, notes, json });
    }
    let [before, after] = &files[..] else { return Err(wrong("Give two HTML files, or two pictures:\n  diff-anything before.html after.html --out diff.png")) };
    let (before, after) = (exists(Path::new(before))?, exists(Path::new(after))?);
    let mut look = Look::default();
    if !set.iter().any(|(name, _)| name == "--theme") { look.theme = nearest_theme(); }
    dress(&mut look, &set)?;
    let given = out.is_some() || page.is_some();
    // As with the scripts, --out can name the page: then the picture goes beside it.
    let out = place(out.as_deref().unwrap_or(match &page { Some(p) => p, None => "diff.png" }), &["png", "html", "htm"])?;
    let page = match page { Some(p) => Some(place(&p, &["html", "htm"])?), None => (!out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))).then(|| out.clone()) };
    let picture = out.with_extension("png");
    if [Some(&picture), page.as_ref()].into_iter().flatten().any(|p| *p == before || *p == after) { return Err(wrong("That would write over one of the two files. Choose another --out.")); }
    Ok(Ask::Compare { before, after, look, wide: set.iter().any(|(name, _)| name == "--width"), picture, named: given, page, notes, json })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(words: &str) -> Result<Ask, Failure> { read(&words.split(' ').map(String::from).collect::<Vec<_>>()) }

    #[test]
    fn options_in_any_order() {
        let Ok(Ask::Compare { look, picture, page, json, .. }) = ask("--width=90 Cargo.toml --labels v1 --stack Cargo.lock --out target/x.html --json --theme none") else { panic!() };
        assert_eq!((look.width, look.labels, look.layout.as_str(), json), (120, ("v1".into(), String::new()), "stack", true));
        assert_eq!((picture, page), (whole(Path::new("target/x.png")), Some(whole(Path::new("target/x.html")))));
        for words in ["Cargo.toml Cargo.lock --out target/x --html target/y.html", "Cargo.toml Cargo.lock --out target/y.html --png target/x.png"] {
            let Ok(Ask::Compare { picture, page, .. }) = ask(words) else { panic!("{words}") };
            assert_eq!((picture, page), (whole(Path::new("target/x.png")), Some(whole(Path::new("target/y.html")))), "{words}");
        }
        for (words, says) in [("--help", HELP), ("--help more", MORE), ("page --help", PAGE), ("--help pictures", PICTURES), ("ideas --help", IDEAS)] { assert_eq!(ask(words).unwrap(), Ask::Help(says)); }
    }

    #[test]
    fn what_is_wrong() {
        for (words, says) in [
            ("Cargo.toml", "Give two HTML files"), ("Cargo.toml nope", "No such file: nope"), ("Cargo.toml Cargo.lock --wide 3", "There is no option --wide. See diff-anything --help."),
            ("Cargo.toml Cargo.lock --width 3x", "--width takes a whole number of pixels, not \"3x\"."), ("Cargo.toml Cargo.lock --fit", "--fit needs a value"),
            ("Cargo.toml Cargo.lock --close-ups all", "--close-ups takes auto, chosen or none, not \"all\"."), ("Cargo.toml Cargo.lock --out x.json", ".png"),
            ("Cargo.toml Cargo.lock --out no/x.png", "No such folder"), ("annotate a.png --width 3", "goes with the two files"), ("annotate", "Name the picture to annotate"), ("ideas Cargo.toml", "Give today's version first"), ("ideas Cargo.toml Cargo.lock --stack", "no option --stack for ideas"), ("ideas Cargo.toml Cargo.lock", "Ideas are HTML files"),
        ] {
            let failure = ask(words).unwrap_err();
            assert!(failure.code == 1 && failure.says.contains(says), "{words}: {}", failure.says);
        }
    }
}
