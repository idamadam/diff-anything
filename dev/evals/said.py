#!/usr/bin/env python3
"""Checks list.sh and annotate.sh as an agent would use them: what they print, what they forgive, what they draw, and
what they say when something is wrong.

  python3 dev/evals/said.py            # all of them, about half a minute
  python3 dev/evals/said.py --only a   # only the groups with "a" in their name
"""
import json, os, re, struct, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKILL = HERE.parent.parent / "skills/diff-anything"
PAIRS = HERE.parent / "bench/pairs"
only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""

def sh(script, *args, said=None, cwd=None):
    done = subprocess.run(["sh", str(SKILL / "scripts" / script), *map(str, args)], input=said if said is not None else "", capture_output=True, text=True, cwd=cwd)
    return done.returncode, done.stdout, done.stderr

def size(png): return struct.unpack(">II", Path(png).read_bytes()[16:24])
def pair(folder, name):
    for side in ("before", "after"): (folder / f"{side}.html").write_text((PAIRS / name / f"{side}.html").read_text())

LIST = '''a  Border colour on Input: light grey #d0d5dd -> light grey #e4e7ec (lighter)
     ! the edge is fainter: contrast on white 1.5 -> 1.2 (3 is the minimum for a field or button edge)
b  Form "Create your account Free...": gap 16px -> 18px
c  Label x3 ("Full name", "Work email", "Password") (all 3 like it): weight 500 -> 600
d  Input, beside "Work email": "you@example.com" -> "name@company.example.com"
e  Help x2 ("We'll send a confirmation...", "Use a mix of letters...") (all 2 like it): text colour grey #98a2b3 -> grey #858d9d (darker)
f  Button "Create account": height 40px -> 44px
'''

def listing(at, ok):
    pair(at, "subtle")
    code, out, err = sh("list.sh", "before.html", "after.html", "--width", 380, cwd=at)
    ok("the list, line for line", LIST in out, out + err)
    ok("it says how to go on", f"annotate.sh {at}/diff.png <<'END'" in out and "a?: short title" in out, out)
    ok("a picture, a small one of half its size, and the page", [n // 2 for n in size(at / "diff.png")] == list(size(at / "diff.small.png")) and (at / "diff.html").exists())
    ok("a width that was given is not questioned", "--width 1200" not in out)
    out = [(at / f"p{n}.html").write_text(f"<p>One {n}</p>") for n in (1, 2)] and sh("list.sh", "p1.html", "p2.html", "--png", "wide.png", cwd=at)[1]; ok("without one it says what it did", "Laid out 640 wide" in out, out)
    (at / "own.html").write_text("<style>body{margin:0;width:432px}</style><p>One 5</p>"); (at / "own2.html").write_text("<style>body{margin:0;width:432px}</style><p>One 6</p>")
    out = sh("list.sh", "own.html", "own2.html", "--png", "mine.png", cwd=at)[1]
    ok("the width a page gives itself is taken", "Laid out" not in out and '"width": 432' in (at / "mine.html").read_text(), out)
    ok("two alike", sh("list.sh", "before.html", "before.html", "--png", "same.png", cwd=at)[1] == "No visible difference.\n")
    ok("the page of somebody else stays", sh("list.sh", "before.html", "after.html", "--png", "own2.png", cwd=at)[0] == 1 and "6" in (at / "own2.html").read_text())
    ok("nor are the two written over", "write over one of the two" in sh("list.sh", "before.html", "after.html", "--png", "before.png", cwd=at)[2])

def words(at, ok):
    pair(at, "subtle"); sh("list.sh", "before.html", "after.html", "--width", 380, cwd=at); plain = (at / "diff.png").read_bytes()
    say = lambda text, *more: sh("annotate.sh", "diff.png", *more, said=text, cwd=at)
    code, out, err = say("# Easier to read\nb c f: More room | Bolder labels.\nhide d\n")
    ok("what is on it without being asked, and what is not", all(one in out for one in ("added by the tool: ? Border colour | The edge is fainter", "(values only: e)", "(left off: d. Tell the person.)", "a: you said nothing about its !")), out + err)
    ok("it is drawn again", (at / "diff.png").read_bytes() != plain)
    code, out, err = say("# Easier to read, but the field borders fade\na?: Field borders | Do they still read as fields?\n")
    ok("a later line replaces only its letters", "(kept from before: b c f)" in out and "Done." in out, out + err)
    page = (at / "diff.html").read_text(); ok("the words stay in the page, to open anywhere", "Do they still read as fields?" in page and "Bolder labels." in page)
    code, out, err = say("", "--stack"); ok("drawn another way with nothing new to say", code == 0 and "Done." in out and '"layout": "stack"' in (at / "diff.html").read_text(), out + err)
    code, out, err = say("k: T | S\n"); ok("a letter that is not there", code == 1 and 'line 1: there is no "k". The differences here are a to f.' in err, err)
    ok("and nothing is lost by it", (at / "diff.html").read_text().count("Do they still read as fields?") == 1 and "kept from before" in say("e: Hints | Darker.\n")[1])
    code, out, err = say("a: Tag </script><b>x</b> & more | It says </script> here.\n"); ok("a closing tag in the words", code == 0 and "Done." in out or "headline" in out, out + err)
    code, out, err = say('{"headline":"H","notes":[{"changes":[3,5],"title":"T","properties":["Border colour"],"say":"S"}],"rest":"hide"}'); ok("a notes file as compare.sh takes it", code == 0 and "(left off: " in out, out + err)
    ok("JSON that does not parse", "The JSON does not parse" in say('{"notes":[,]}')[2])
    code, out, err = say("clear\n# Three\na: T | S\n", "--out", "other.png"); ok("under another name", code == 0 and (at / "other.png").exists() and (at / "other.small.png").exists() and "other.png" in out, out + err)
    ok("nothing said, nothing drawn", say("")[0] == 1)
    (at / "after.html").write_text((at / "after.html").read_text() + "<p>more</p>"); ok("the files moved on", "have changed since" in say("a: T | S\n")[2])
    ok("a picture that is not ours", "was not drawn by list.sh" in sh("annotate.sh", "nope.png", said="a: x\n", cwd=at)[2])

def drawn(at, ok):
    """What ends up in the finished page, read from its own marks."""
    pair(at, "nav-header"); sh("list.sh", "before.html", "after.html", "--width", 1000, cwd=at)
    ok("nobody wrote on it: it has its count", "change" in dump(at / "diff.html", "figcaption"))
    code, out, err = sh("annotate.sh", "diff.png", "--stack", said="", cwd=at); ok("drawn another way before anything is said", code == 0 and out.startswith("Drawn: ") and '"layout": "stack"' in (at / "diff.html").read_text(), out + err); sh("annotate.sh", "diff.png", "--auto", cwd=at)
    code, out, err = sh("annotate.sh", "diff.png", said="# Shorter menu, heading on two lines\nb: Docs moved\nf?: Heading | Two lines now?\n", cwd=at)
    ok("words on a wide piece", code == 0 and "Done." in out, out + err)
    ok("no count beside somebody's own words", "change" not in dump(at / "diff.html", "figcaption"))
    dom = dump(at / "diff.html"); ok("a check is marked, on its note alone", len(re.findall(r'<div class="note-box[^>]*data-check="true"', dom)) == 1 and not re.search(r'<(path|circle)[^>]*data-check', dom))

def lines(at, ok):
    """A line that is shut in by cards on every side still gets to its thing."""
    card = lambda n, price: f"<div class=c><h3>Plan number {n}</h3><p>What you get with plan {n}</p><b>{price}</b><p>Every month, for everyone</p></div>"
    page = lambda price: "<style>body{margin:0;padding:20px;font:15px sans-serif}main{display:grid;grid-template-columns:repeat(4,1fr);gap:6px}.c{border:1px solid #bbb;background:#eee;padding:12px}</style><main>" + "".join(card(n, price if n == 6 else f"${n}0") for n in range(1, 13)) + "</main>"
    (at / "c1.html").write_text(page("$60")); (at / "c2.html").write_text(page("$75"))
    sh("list.sh", "c1.html", "c2.html", "--width", 1100, "--png", "c.png", cwd=at); code, out, err = sh("annotate.sh", "c.png", said="# Plan 6 costs more\na?: Price up | Was it meant to go up?\n", cwd=at)
    dots = re.findall(r"<circle[^>]*data-side[^>]*>", dump(at / "c.html")); ok("a line in among cards reaches its thing", code == 0 and dots and all('data-reached="true"' in dot for dot in dots), out + err + str(dots))

def straight(at, ok):
    """On a whole page the notes are to the right of it, and every line runs level, or turns at 45 degrees. Words that moved into a <strong> keep their type."""
    row = lambda n, words: f"<section><h3>Plan {n}</h3><ul><li>Five people</li><li>{words}</li></ul><p>For teams of any size</p></section>"
    page = lambda words, price: "<style>body{margin:0;padding:24px;font:16px sans-serif}main{display:grid;grid-template-columns:repeat(3,1fr);gap:24px}section{border:1px solid #bbb;padding:20px}</style><h1>Plans</h1><main>" + row(1, "5GB") + row(2, words) + row(3, "5GB") + f"</main><p>From {price} a month</p>"
    (at / "s1.html").write_text(page("5GB storage", "$9")); (at / "s2.html").write_text(page("<strong>50GB storage</strong>", "$12"))
    code, out, err = sh("list.sh", "s1.html", "s2.html", "--width", 1200, "--png", "s.png", cwd=at); ok("words that went take no type with them", code == 0 and "none" not in out.split("Now say")[0], out + err)
    letters = [one[0] for one in out.split("\n") if re.match(r"[a-z]  ", one)]; said = "# Plan 2 gets more\n" + "\n".join(f"{one}: Change {one} | What it means for you" for one in letters) + "\n"
    code, out, err = sh("annotate.sh", "s.png", said=said, cwd=at); page = dump(at / "s.html"); lines = re.findall(r'<path class="reached"[^>]* d="([^"]*)"', page)
    corners = lambda d: [one[-2:] for one in re.findall(r"(M|Q|L(?=[^LQ]*$))([-\d.]+) ([-\d.]+)", d)]; level = lambda d: len(corners(d)) <= 4 and all(a[1] == b[1] or abs(abs(float(a[0]) - float(b[0])) - abs(float(a[1]) - float(b[1]))) < 1.1 for a, b in zip(corners(d), corners(d)[1:]))
    ok("the notes are on the right and their lines run level or turn at 45 degrees", code == 0 and lines and all(map(level, lines)) and size(at / "s.png")[0] > 2400 and 'class="notes"' in page, out + err + str(lines))

def paths(at, ok):
    folder = at / "it's a % folder"; folder.mkdir(); pair(folder, "subtle")
    code, out, err = sh("list.sh", "before.html", "after.html", "--width", 380, "--png", "a b.png", cwd=folder); ok("a path with spaces", code == 0 and LIST in out, out + err)
    line = next((one for one in out.split("\n") if "annotate.sh" in one), ""); done = subprocess.run(["sh", "-c", line + "\n# T\na: Edge | Fainter.\nEND\n"], capture_output=True, text=True, cwd=at); ok("the line it prints works as it is", done.returncode == 0 and "Drawn: " in done.stdout, done.stdout + done.stderr)
    (at / "e1.html").write_text("<p>" + "🎉" * 40 + " one</p><p>x</p>"); (at / "e2.html").write_text("<p style='padding:9px'>" + "🎉" * 40 + " two</p><p>x</p>")
    code, out, err = sh("list.sh", "e1.html", "e2.html", "--width", 400, cwd=at); ok("a name cut in the middle of an emoji", code == 0 and "difference" in out, out + err)
    (at / "v1.html").write_text("<script>document.write('<p>Say </'+'p>')</script><p>Pay 5</p>"); (at / "v2.html").write_text("<script>document.write('<p>Say </'+'p>')</script><p>Pay 6</p>")
    code, out, err = sh("list.sh", "v1.html", "v2.html", "--width", 400, cwd=at); ok("a page with a script", '"Pay 5" -> "Pay 6"' in out or "5 -> 6" in out, out + err)

def screens(at, ok):
    pair(at, "subtle")
    for side in ("before", "after"): shot(at / f"{side}.html", at / f"{side}.png", 380, 620)
    code, out, err = sh("list.sh", "before.png", "after.png", cwd=at); ok("two pictures: where things are", re.search(r"^b  top left, \d+ px from the left and \d+ px down", out, re.M) and "give each a title" in out, out + err)
    code, out, err = sh("annotate.sh", "diff.png", said="# The example address is a company's\na b c: Labels | Heavier than before.\ne?: Example address | Is a company address meant?\nhide d\n", cwd=at); ok("with names", code == 0 and "(left off: d." in out, out + err)
    dom = dump(at / "diff.html"); ok("and a check is marked there too", 'data-check="true"' in dom and "<h1>The example address" in dom)
    ok("a picture needs titles", "needs a title" in sh("annotate.sh", "diff.png", said="a: It is a good deal lower on the page than it was before.\n", cwd=at)[2])
    ok("two pictures alike", sh("list.sh", "before.png", "before.png", "--png", "same.png", cwd=at)[1] == "No visible difference.\n")
    ok("one of each", "Give two of a kind" in sh("list.sh", "before.png", "after.html", "--png", "x.png", cwd=at)[2])

def browser():
    for one in (os.environ.get("CHROME_PATH"), "/usr/bin/google-chrome", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/chromium"):
        if one and Path(one).exists(): return one
    sys.exit("No Chrome found. Set CHROME_PATH.")
BASE = ["--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars", "--virtual-time-budget=8000"]
def dump(page, tag=""):
    dom = subprocess.run([browser(), *BASE, "--window-size=2400,900", "--dump-dom", page.as_uri()], capture_output=True, text=True).stdout
    dom = re.sub(r"<script[\s\S]*?</script>", "", dom); return " ".join(re.findall(rf"<{tag}[^>]*>([^<]*)", dom)) if tag else dom
def shot(page, png, w, h): subprocess.run([browser(), *BASE, f"--window-size={w},{h}", f"--screenshot={png}", page.as_uri()], capture_output=True)

def run(group):
    said = []
    with tempfile.TemporaryDirectory() as folder:
        at = Path(folder).resolve(); (at / ".git").mkdir()
        try: group(at, lambda name, fine, why="": said.append((name, bool(fine), why)))
        except Exception as error: said.append((group.__name__ + " stopped", False, repr(error)))
    return said

if __name__ == "__main__":
    groups = [one for one in (listing, words, drawn, lines, straight, paths, screens) if only in one.__name__]
    with ThreadPoolExecutor(3) as pool: said = [one for some in pool.map(run, groups) for one in some]
    for name, fine, why in said: print(("  ok    " if fine else "  FAIL  ") + name + ("" if fine else "\n" + str(why)[:1500]))
    good = sum(fine for _, fine, _ in said); print(f"{good} of {len(said)}"); sys.exit(good != len(said))
