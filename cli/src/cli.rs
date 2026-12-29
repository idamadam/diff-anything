//! What was asked for: the words on the command line, checked before any work is done.
use std::path::{Path, PathBuf};

use crate::{Failure, inline::whole, wrong};

pub const HELP: &str = "\
Finds every visible difference between two versions of something, and draws them.

  diff-anything before.html after.html [--out diff.png]
      Saves the picture and prints one line for each difference, named by a letter.
  diff-anything annotate diff.png <<'END'
  # one line for the whole change
  a: title | what it means, or what to check
  b c: one title for differences that are one decision | why
  hide d
  END
      Draws it again with your words. Values stay on it. Lines you leave out keep theirs.

  --width 640         how wide each side is drawn: near the thing's own width
  --out file          the picture (.png), or the page as well (.html)
  --notes file        your words, from a file or - for stdin (also JSON, see --json)
  --json              print everything measured, as JSON
  --labels \"v1,v2\"    names over the two sides
  --fit 900           the width the picture will be read at
  --side | --stack    notes beside, or before above after
  --close-ups auto|chosen|none
  --bands             draw changed padding and gaps
  --theme file|none   the look; else the nearest diff-theme.json

Exit: 0 drawn, 1 something in the input is wrong, 2 it could not run.
";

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
}

#[derive(Debug, PartialEq)]
pub enum Ask {
    Help,
    /// A compare page that is already made.
    Render { page: PathBuf, png: Option<PathBuf> },
    Compare { before: PathBuf, after: PathBuf, look: Look, picture: PathBuf, page: Option<PathBuf>, notes: Option<String>, json: bool },
    Annotate { picture: PathBuf, notes: Option<String>, json: bool },
}

const DRAW: &[&str] = &["--out", "--png", "--width", "--labels", "--notes", "--fit", "--side", "--stack", "--bands", "--close-ups", "--theme", "--json"];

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
    let file = whole(Path::new(path));
    let folder = file.parent().unwrap_or(Path::new("/"));
    if !folder.is_dir() { return Err(wrong(format!("No such folder: {}", folder.display()))); }
    let end = file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if !ending.contains(&end.as_str()) || file.is_dir() { return Err(wrong(format!("\"{path}\" should end in .{}, such as --out diff.{}", ending.join(" or ."), ending[0]))); }
    Ok(file)
}

pub fn read(args: &[String]) -> Result<Ask, Failure> {
    let command = args.first().map(String::as_str).unwrap_or("");
    if args.iter().any(|a| a == "--help" || a == "-h") || command == "help" { return Ok(Ask::Help); }
    // A file of that name is still a file to compare.
    let named = ["annotate", "render"].into_iter().find(|c| *c == command);
    let allowed: &[&str] = match named { Some("annotate") => &["--notes", "--json"], Some(_) => &["--png"], None => DRAW };

    let mut look = Look { width: 640, labels: ("Before".into(), "After".into()), fit: None, layout: "auto".into(), bands: false, close_ups: "auto".into(), theme: None };
    let (mut files, mut out, mut png, mut notes, mut theme, mut json) = (vec![], None, None, None, None, false);
    let mut rest = args[named.is_some() as usize..].iter();
    while let Some(arg) = rest.next() {
        if !arg.starts_with("--") { files.push(arg.clone()); continue; }
        let (name, joined) = match arg.split_once('=') { Some((n, v)) => (n, Some(v.to_string())), None => (arg.as_str(), None) };
        if !allowed.contains(&name) { return Err(wrong(format!("Unknown option {name}. Options here: {}.", allowed.join(", ")))); }
        let mut value = || joined.clone().or_else(|| rest.next().cloned()).ok_or_else(|| wrong(format!("{name} needs a value after it.")));
        let number = |v: String| v.parse::<u32>().ok().filter(|_| v.bytes().all(|c| c.is_ascii_digit())).ok_or_else(|| wrong(format!("{name} takes a whole number of pixels, not \"{v}\".")));
        match name {
            "--out" => out = Some(value()?),
            "--png" => png = Some(value()?),
            "--notes" => notes = Some(value()?),
            "--theme" => theme = Some(value()?),
            "--width" => look.width = number(value()?)?.max(120),
            "--fit" => look.fit = Some(number(value()?)?),
            "--labels" => {
                let given = value()?;
                let mut two = given.split(',').map(|l| l.trim_matches(' ').to_string());
                look.labels = (two.next().unwrap_or_default(), two.next().unwrap_or_default());
            }
            "--close-ups" => {
                look.close_ups = value()?;
                if !["auto", "chosen", "none"].contains(&look.close_ups.as_str()) { return Err(wrong(format!("--close-ups takes auto, chosen or none, not \"{}\".", look.close_ups))); }
            }
            "--side" => look.layout = "side".into(),
            "--stack" => look.layout = "stack".into(),
            "--bands" => look.bands = true,
            _ => json = true,
        }
    }

    if named == Some("render") {
        let [page] = &files[..] else { return Err(wrong("render takes one page: diff-anything render compare.html --png diff.png")) };
        return Ok(Ask::Render { page: exists(Path::new(page))?, png: png.map(|p| place(&p, &["png"])).transpose()? });
    }
    if named == Some("annotate") {
        let (picture, notes) = match &files[..] {
            [picture] => (picture, notes),
            [picture, words] if notes.is_none() => (picture, Some(words.clone())),
            _ => return Err(wrong("annotate takes one picture: diff-anything annotate diff.png --notes notes.txt")),
        };
        return Ok(Ask::Annotate { picture: whole(Path::new(picture)).with_extension("png"), notes, json });
    }
    let [before, after] = &files[..] else {
        return Err(wrong(format!("Two files are needed, and {} given: diff-anything before.html after.html\nMore: diff-anything --help", match files.len() { 0 => "none was".into(), 1 => "one was".into(), n => format!("{n} were") })));
    };
    let (before, after) = (exists(Path::new(before))?, exists(Path::new(after))?);
    look.theme = match theme.as_deref() { None => nearest_theme(), Some("none") => None, Some(file) => Some(exists(Path::new(file))?) };
    let (mut picture, mut page) = (png.map(|p| place(&p, &["png"])).transpose()?, None);
    if let Some(out) = out {
        let file = place(&out, &["png", "html", "htm"])?;
        if file.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { picture = Some(file); } else { page = Some(file); }
    }
    let picture = match (picture, &page) { (Some(p), _) => p, (None, Some(page)) => page.with_extension("png"), _ => place("diff.png", &["png"])? };
    if page.as_ref().is_some_and(|p| *p == before || *p == after) || picture == before || picture == after { return Err(wrong("That would write over one of the two files. Choose another --out.")); }
    Ok(Ask::Compare { before, after, look, picture, page, notes, json })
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
    }

    #[test]
    fn what_is_wrong() {
        for (words, says) in [
            ("Cargo.toml", "one was given"), ("Cargo.toml nope", "No such file: nope"), ("Cargo.toml Cargo.lock --wide 3", "Unknown option --wide."),
            ("Cargo.toml Cargo.lock --width 3x", "--width takes a whole number of pixels, not \"3x\"."), ("Cargo.toml Cargo.lock --fit", "--fit needs a value"),
            ("Cargo.toml Cargo.lock --close-ups all", "--close-ups takes auto, chosen or none, not \"all\"."), ("Cargo.toml Cargo.lock --out x.json", ".png"),
            ("Cargo.toml Cargo.lock --out no/x.png", "No such folder"), ("annotate a.png --width 3", "Unknown option --width."),
        ] {
            let failure = ask(words).unwrap_err();
            assert!(failure.code == 1 && failure.says.contains(says), "{words}: {}", failure.says);
        }
    }
}
