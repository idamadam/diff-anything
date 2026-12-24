#!/usr/bin/env python3
"""Checks the rollout sheet: a change to a component, and what it is said to have done in each place.

    python3 dev/evals/rollout.py

Each case is a place where the outcome is known. A button gets wider, taller, rounder and blue; the place around
it decides what that breaks. "finds" is what the sheet must say there, by kind, and nothing else that needs a look.
"""
import json, os, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(HERE))
SCRIPT = os.path.join(ROOT, "skills/diff-anything/scripts/rollout.sh")
BASE = "*{box-sizing:border-box;margin:0}body{font:15px/21px Arial,sans-serif;padding:20px;color:#111}"
OLD = ".btn{border:0;border-radius:6px;background:#222;color:#fff;font:700 15px/20px Arial,sans-serif;padding:9px 14px}"
NEW = ".btn{border:0;border-radius:99px;background:#2b50e0;color:#fff;font:700 17px/22px Arial,sans-serif;padding:12px 24px}"
B = '<button class="btn">%s</button>'
CASES = [
    ("room to spare", 400, "", B % "Save", []),
    ("label wraps", 330, ".b{display:flex;gap:12px;align-items:center}.b p{flex:none}", '<div class="b"><p>Two parcels</p>%s</div>' % (B % "Choose a pickup time"), ["wraps"]),
    ("label cut short", 330, ".b{display:flex;gap:12px;align-items:center}.b p{flex:none}.btn{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;min-width:0}", '<div class="b"><p>Two parcels</p>%s</div>' % (B % "Choose a pickup time"), ["cut"]),
    ("neighbour drops", 280, ".b{display:flex;flex-wrap:wrap;gap:8px}", '<div class="b">%s%s</div>' % (B % "Cancel pickup", B % "Keep it"), ["drops"]),
    ("fewer rows fit", 320, "body{height:200px;overflow:hidden;padding:0 20px}.row{display:flex;justify-content:space-between;align-items:center;padding:6px 0}", "".join('<div class="row"><p>Parcel %d</p>%s</div>' % (n, B % "Track") for n in range(1, 6)), ["fewer"]),
    ("rows grow with room", 320, ".row{display:flex;justify-content:space-between;align-items:center;padding:6px 0}", "".join('<div class="row"><p>Parcel %d</p>%s</div>' % (n, B % "Track") for n in range(1, 4)), []),
    ("harder to read", 400, ".btn{color:#7d7dff!important}", B % "Save", ["faint"]),
    ("covers its neighbour", 300, ".b{position:relative;height:60px}.b .btn{position:absolute;left:0;top:0;white-space:nowrap}.b p{position:absolute;left:128px;top:10px}", '<div class="b">%s<p>Two parcels</p></div>' % (B % "Pay for both"), ["covers"]),
    ("scrolls sideways", 280, ".btn{white-space:nowrap}", B % "Choose a time for the pickup", ["sideways"]),
    ("did not take it", 400, ".old{border-radius:3px!important;background:#444!important;color:#fff!important;font:700 14px/20px Arial!important;padding:8px 12px!important}", B % "Save" + '<button class="btn old">Archive</button>', ["kept"]),
    ("text beside it wraps", 330, ".b{display:flex;gap:12px;align-items:center}.btn{flex:none}", '<div class="b"><p>We redirect your post for a year</p>%s</div>' % (B % "Set up"), []),
]


def run(folder, *options):
    made = subprocess.run(["sh", SCRIPT, os.path.join(folder, "before"), os.path.join(folder, "after"), "--theme", "none", "--out", os.path.join(folder, "sheet.html"), "--json", *options], capture_output=True, text=True)
    try: return json.loads(made.stdout)
    except ValueError: return {"error": (made.stderr or made.stdout)[:300]}


def write(folder, name, title, css, body, old=OLD, new=NEW):
    for side, rule in (("before", old), ("after", new)):
        os.makedirs(os.path.join(folder, side), exist_ok=True)
        with open(os.path.join(folder, side, name + ".html"), "w", encoding="utf8") as file: file.write(f'<!doctype html><meta charset="utf-8"><title>{title}</title><style>{BASE}{rule}{css}</style><body>{body}</body>')


def main():
    work, bad, held = tempfile.mkdtemp(prefix="diff-anything-rollout-"), [], 0
    def check(what, ok, why=""):
        nonlocal held
        held += bool(ok); print(("  ok    " if ok else "  MISS  ") + what + ("" if ok else ": " + str(why)))
        if not ok: bad.append(what)
    # Every case in one sheet, the way it is used.
    folder = os.path.join(work, "all"); names = {}
    for title, width, css, body, finds in CASES: names[title.replace(" ", "-")] = {"width": width}; write(folder, title.replace(" ", "-"), title, css, body)
    notes = os.path.join(work, "notes.json"); json.dump({"places": names}, open(notes, "w"))
    seen = run(folder, "--notes", notes)
    if "error" in seen: sys.exit("The sheet was not made: " + seen["error"])
    by = {place["place"]: place for place in seen["places"]}
    for title, width, css, body, finds in CASES:
        place = by[title.replace(" ", "-")]; loud = [item["kind"] for item in place["found"] if place["needsALook"] and item["kind"] not in ("lines", "rows", "taller")]
        check(title, loud == finds and place["needsALook"] == bool(finds), [(item["kind"], item["say"]) for item in place["found"]])
    check("the component is found without being named", seen["component"] == ".btn", seen["component"])
    check("the change is said once, with its values", {(item["property"], item["before"], item["after"]) for item in seen["change"]} >= {("Radius", "6", "99"), ("Padding", "9 14", "12 24"), ("Font size", "15", "17")}, seen["change"])
    check("how far it reached", seen["reach"]["none"] == 1 and sum(seen["reach"].values()) == seen["used"], seen["reach"])
    check("what needs a look comes first", [place["needsALook"] for place in seen["places"]] == sorted((place["needsALook"] for place in seen["places"]), reverse=True))
    check("a line goes to what was found in each place", not seen["withoutALine"], seen["withoutALine"])
    # Nothing changed at all.
    folder = os.path.join(work, "same"); write(folder, "one", "One", "", B % "Save", OLD, OLD); same = run(folder)
    check("nothing is said where nothing changed", not same.get("error") and not same["change"] and not same["needALook"], same)
    # The author can call a place fine. What was found there is still said.
    json.dump({"places": {**names, "label-wraps": {"width": 330, "fine": "Two lines are fine here."}}}, open(notes, "w"))
    folder = os.path.join(work, "all"); again = {place["place"]: place for place in run(folder, "--notes", notes)["places"]}["label-wraps"]
    check("a place called fine still says what was found", not again["needsALook"] and [item["kind"] for item in again["found"]] == ["wraps"], again)
    # Markup that differs between the two sides.
    folder = os.path.join(work, "markup"); write(folder, "one", "One", ".b{display:flex;flex-wrap:wrap;gap:8px}", '<div class="b">%s%s</div>' % (B % "Cancel pickup", B % "Keep it"))
    path = os.path.join(folder, "after/one.html"); text = open(path).read(); open(path, "w").write(text.replace("Cancel pickup", "<span>Cancel pickup</span>")); names2 = os.path.join(work, "n2.json"); json.dump({"places": {"one": {"width": 280}}}, open(names2, "w"))
    other = run(folder, "--notes", names2); check("markup that differs a little", not other.get("error") and "drops" in [item["kind"] for item in other["places"][0]["found"]], other.get("error") or other["places"])
    shutil.rmtree(work, ignore_errors=True)
    print(f"{held} of {held + len(bad)}"); sys.exit(1 if bad else 0)


if __name__ == "__main__": main()
