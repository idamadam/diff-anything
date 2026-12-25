#!/usr/bin/env python3
"""Scores the skill against its principles and writes a report a person can read.

    python3 dev/evals/run.py                 every principle, every example
    python3 dev/evals/run.py --only form     examples whose name contains "form"
    python3 dev/evals/run.py --selftest      plant a fault for each check and confirm the check fails

principles/ says what each principle is and how it is judged. pieces/ holds the base designs and
the single edits made to them. README.md has the rest. Python 3.9, standard library only. Needs Chrome.
"""
import concurrent.futures, copy, datetime, html, json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SKILL = os.path.join(os.path.dirname(os.path.dirname(HERE)), "skills", "diff-anything")
CHROME = os.environ.get("CHROME_PATH", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
OUT = os.path.join(HERE, "results")
PILE = [2, 5, 10, 15]

# What the picture may call each property. The values must match exactly; the wording is free.
CALLED = {"font-weight": r"weight", "color": r"colou?r", "background-color": r"background|fill|colou?r", "border-color": r"border|outline|colou?r",
          "font-size": r"size", "height": r"height", "gap": r"gap|spac", "padding": r"padding|spac|room", "border-radius": r"radius|corner|round"}
# Words an annotation's name may use without their being on the piece: plain nouns and the words that count and join them.
PLAIN = set("""a all an and area around at badge bar below both button buttons card cell cells chart checkbox chip column drawing each element every field fields
form heading header hint icon image in input item label line lines link list menu navigation notice of on one page panel part place places radio row rows
section sidebar table tag text the tile title two three four five six seven eight nine ten under with caption shape group box dot circle oval drawing filled black white grey red orange brown yellow green teal blue purple pink beige grid by
illustration message price status switch""".split())


# ---------------------------------------------------------------- examples

def read(path):
    with open(path, encoding="utf8") as file: return file.read()


def apply(source, pairs, name):
    for find, put in pairs:
        if source.count(find) != 1: raise SystemExit(f"{name}: the text to change must appear exactly once, found {source.count(find)} times: {find[:60]!r}")
        source = source.replace(find, put)
    return source


def examples(only):
    found = []
    pieces = os.path.join(HERE, "pieces")
    for piece in sorted(os.listdir(pieces)):
        folder = os.path.join(pieces, piece)
        if not os.path.exists(os.path.join(folder, "edits.json")): continue
        spec = json.loads(read(os.path.join(folder, "edits.json")))
        base = read(os.path.join(folder, "piece.html"))
        by_name = {edit["name"]: edit for edit in spec["edits"]}
        for edit in spec["edits"]:
            before = apply(base, edit.get("setup", []), piece + "/" + edit["name"])
            found.append({"id": piece + "/" + edit["name"], "group": "grid", "piece": spec["piece"], "kind": edit["kind"], "size": edit.get("size"), "does": edit["does"],
                          "width": spec["width"], "before": before, "after": apply(before, edit["change"], piece + "/" + edit["name"]), "expect": edit["expect"]})
        for count in PILE if spec.get("pile") else []:
            edits = [by_name[name] for name in spec["pile"][:count]]
            after = base
            for edit in edits: after = apply(after, edit["change"], f"{piece}/pile-{count}")
            found.append({"id": f"{piece}/pile-of-{count:02d}", "group": "pile", "piece": spec["piece"], "kind": "pile", "count": count, "does": f"{count} edits at once: " + "; ".join(edit["does"] for edit in edits),
                          "width": spec["width"], "before": base, "after": after, "expect": [dict(item, edit=edit["name"]) for edit in edits for item in edit["expect"]]})
    corpus = os.path.join(HERE, "corpus", "corpus.json")
    if os.path.exists(corpus):
        for item in json.loads(read(corpus)):
            folder = os.path.join(HERE, "corpus")
            found.append({"id": "corpus/" + item["name"], "group": "corpus", "piece": item.get("about", item["name"]), "kind": "real", "does": item.get("about", ""), "width": item["width"],
                          "before": read(os.path.join(folder, item["before"])), "after": read(os.path.join(folder, item["after"])),
                          "notes": os.path.join(folder, item["notes"]) if item.get("notes") else None, "options": item.get("options", []), "expect": None,
                          "closeUps": item.get("closeUps"), "notShown": item.get("notShown", []), "keeps": item.get("keeps", []), "themeChanged": item.get("themeChanged")})
    return [example for example in found if not only or any(word in example["id"] for word in only)]


# ---------------------------------------------------------------- reading a picture

def look(example, work, picture=False):
    """Draws the example with the skill and reads the finished page. One browser start."""
    folder = os.path.join(work, example["id"].replace("/", "__"))
    os.makedirs(folder, exist_ok=True)
    for side in ("before", "after"):
        with open(os.path.join(folder, side + ".html"), "w", encoding="utf8") as file: file.write(example[side])
    page = os.path.join(folder, "compare.html")
    command = ["sh", os.path.join(SKILL, "scripts/compare.sh"), os.path.join(folder, "before.html"), os.path.join(folder, "after.html"), "--width", str(example["width"]), "--out", page]
    if example.get("notes"): command += ["--notes", example["notes"]]
    options = list(example.get("options", []))
    if "--theme" in options: options[options.index("--theme") + 1] = os.path.join(os.path.dirname(os.path.dirname(HERE)), options[options.index("--theme") + 1])
    else: options += ["--theme", "none"]
    command += options
    if picture:
        made = subprocess.run(command + ["--png", os.path.join(folder, "picture.png")], capture_output=True, text=True)
        return os.path.join(folder, "picture.png") if os.path.exists(os.path.join(folder, "picture.png")) else None
    made = subprocess.run(command, capture_output=True, text=True)
    if not os.path.exists(page): return {"error": (made.stderr or made.stdout).strip().splitlines()[-1:] or ["the page was not written"]}
    where = {}
    for index, want in enumerate(example["expect"] or []):
        where[str(index)] = {"before": want.get("before"), "after": want.get("after")}
    source = read(page); at = source.rindex("</body>")
    asked = "<script>window.evalAsk = " + json.dumps({"where": where}).replace("</", "<\\/") + ";</script>"
    scripts = "".join("<script>" + read(os.path.join(place, name)) + "</script>" for place, name in ((os.path.dirname(HERE), "check-lines.js"), (HERE, "probe.js")))
    with open(os.path.join(folder, "probe.html"), "w", encoding="utf8") as file: file.write(source[:at] + asked + scripts + source[at:])
    dom = subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars", "--allow-file-access-from-files", "--user-data-dir=" + os.path.join(folder, "chrome"),
                          "--virtual-time-budget=8000", "--window-size=1800,1200", "--dump-dom", "file://" + os.path.join(folder, "probe.html")], capture_output=True, text=True).stdout
    shutil.rmtree(os.path.join(folder, "chrome"), ignore_errors=True)
    seen = re.search(r'<pre id="eval-probe">(.*?)</pre>', dom, re.S)
    lines = re.search(r'<pre id="line-check">(.*?)</pre>', dom, re.S)
    if not seen: return {"error": ["the page did not finish drawing"]}
    result = json.loads(html.unescape(seen.group(1)))
    if "error" in result: return {"error": [str(result["error"])[:200]]}
    checked = json.loads(html.unescape(lines.group(1))) if lines else {"error": "no line check"}
    result["line_faults"] = [str(checked["error"])[:200]] if "error" in checked else checked.get("found", [])
    return result


# ---------------------------------------------------------------- judging

def tidy(value):
    value = str(value or "").strip().lower().strip("“”\"' ")
    short = re.fullmatch(r"#([0-9a-f])([0-9a-f])([0-9a-f])", value)
    if short: value = "#" + "".join(letter * 2 for letter in short.groups())
    return re.sub(r"(\d)px\b", r"\1", value)


def numbers(value): return re.findall(r"\d+(?:\.\d+)?", tidy(value))


def same_value(shown, wanted):
    shown, wanted = tidy(shown), tidy(wanted)
    return shown == wanted or (not wanted.startswith("#") and wanted in numbers(shown))


def overlaps(a, b): return a["left"] < b["right"] and b["left"] < a["right"] and a["top"] < b["bottom"] and b["top"] < a["bottom"]


def area(rect): return max(0, rect["right"] - rect["left"]) * max(0, rect["bottom"] - rect["top"])


def shared(a, b):
    return max(0, min(a["right"], b["right"]) - max(a["left"], b["left"])) * max(0, min(a["bottom"], b["bottom"]) - max(a["top"], b["top"]))


def about(place, spot):
    """A marked place is about a spot when most of either lies in the other and the place is not far bigger."""
    if not place or not area(spot) or not area(place): return False
    over = shared(place, spot)
    return over >= 0.5 * area(place) or (over >= 0.5 * area(spot) and area(place) <= 6 * area(spot))


def inside(rect, spot):
    x, y = (rect["left"] + rect["right"]) / 2, (rect["top"] + rect["bottom"]) / 2
    return spot["left"] - 1 <= x <= spot["right"] + 1 and spot["top"] - 1 <= y <= spot["bottom"] + 1


def points_at(seen, callout, side, spots):
    return any(line["side"] == side and any(about(seen[side]["places"].get(str(line["n"])), spot) for spot in spots) for line in callout["lines"])


def match(seen, index, want):
    """Is this one edit in the picture? Says which annotations and marked words it accounts for."""
    spots = {side: seen[side]["where"].get(str(index), []) for side in ("before", "after")}
    for side in ("before", "after"):
        if want.get(side) and not spots[side]: return {"ok": False, "why": f"the example is wrong: nothing on the {side} side matches {want[side]}", "callouts": [], "broken": True}
    words = {side: [word for word in seen[side]["marked"] if any(inside(word["rect"], spot) for spot in spots[side])] for side in ("before", "after")}
    pointing = [number for number, callout in enumerate(seen["callouts"]) if any(points_at(seen, callout, side, spots[side]) for side in ("before", "after"))]
    said = lambda number, pattern: re.search(pattern, seen["callouts"][number]["text"], re.I)
    found = {"callouts": pointing, "words": words, "spots": spots}
    kind = want["is"]
    if kind == "values":
        called = CALLED[want["css"]]
        hits = [number for number, callout in enumerate(seen["callouts"])
                if any(re.search(called, row["property"] + " " + callout["name"], re.I) and same_value(row["before"], want["from"]) and same_value(row["after"], want["to"]) for row in callout["rows"])]
        fits = lambda row, callout: re.search(called, row["property"] + " " + callout["name"], re.I) and same_value(row["before"], want["from"]) and same_value(row["after"], want["to"])
        # Anything else the same annotation lists was not edited.
        more = [f"{seen['callouts'][number]['name']} · {row['text']}" for number in hits for row in seen["callouts"][number]["rows"] if not fits(row, seen["callouts"][number])]
        return dict(found, ok=bool(hits), callouts=hits, hits=hits, more=more, why="" if hits else f"no annotation says {want['css']} {want['from']} → {want['to']}")
    if kind == "reworded":
        # Words can only be struck where some were taken away, and only marked new where some were added.
        plain = lambda items: sorted(re.sub(r"[^\w]", "", str(item).lower()) for item in items)
        ok = bool(words["before"] or words["after"])
        why = "" if ok else "the changed words are not marked"
        # "struck" and "fresh" say which words should be marked on each side: a list of them, or true for "some".
        for side, key in (("before", "struck"), ("after", "fresh")):
            if not ok or key not in want: continue
            have = " ".join(word["text"] for word in words[side])
            if want[key] is True:
                if not words[side]: ok, why = False, f"nothing is marked on the {side} side"
            elif plain(word["text"] for word in words[side]) != plain(want[key]):
                ok, why = False, f"on the {side} side the marked words are “{have}”, and what changed there is “{' '.join(want[key])}”"
        return dict(found, ok=ok, why=why)
    if kind == "marked":
        ok = bool(words["before"] or words["after"] or pointing)
        return dict(found, ok=ok, why="" if ok else "nothing marks this place")
    if kind == "says":
        hits = [number for number in pointing if said(number, want["says"])]
        return dict(found, ok=bool(hits), why="" if hits else f"no annotation here says {want['says']}" + (": " + " | ".join(seen["callouts"][number]["text"] for number in pointing) if pointing else ""))
    if kind == "removed":
        ok = any(said(number, r"removed") and points_at(seen, seen["callouts"][number], "before", spots["before"]) for number in pointing) or bool(words["before"])
        return dict(found, ok=ok, why="" if ok else "nothing on the before side says this was removed")
    if kind == "added":
        ok = any(said(number, r"added|\bnew\b") and points_at(seen, seen["callouts"][number], "after", spots["after"]) for number in pointing) or bool(words["after"])
        return dict(found, ok=ok, why="" if ok else "nothing on the after side says this was added")
    if kind == "moved":
        ok = any(said(number, r"moved") for number in pointing)
        return dict(found, ok=ok, why="" if ok else "no annotation says this moved")
    raise SystemExit("unknown expectation: " + kind)


def code_words(seen):
    """Words in annotation names that a reader could not have seen on the piece and are not plain nouns."""
    visible = set(re.findall(r"[a-z0-9]+", (seen["before"]["text"] + " " + seen["after"]["text"]).lower()))
    bad = []
    for callout in seen["callouts"]:
        if callout["written"]: continue
        name = callout["name"]
        if re.search(r"[a-z]\.[a-z]|[#<>_]|\b(div|span|ul|ol|li|td|tr|th|svg|tspan|rect|btn|nav|img|h[1-6])\b", name, re.I) and not all(word in visible for word in re.findall(r"[a-z0-9]+", name.lower())):
            bad.append(name); continue
        if re.fullmatch(r"(one|an?) (element|area|place)", name.strip().lower()): bad.append(name + " (says nothing)"); continue
        # Anything an annotation puts in quotes is offered as words from the piece, so it has to be on the piece as written.
        shown = " ".join((seen["before"]["text"] + " " + seen["after"]["text"]).lower().split())
        quoted = [phrase for phrase in re.findall(r"“([^”]+)”", callout["text"]) if not any(phrase == row["before"].strip("“”") or phrase == row["after"].strip("“”") for row in callout["rows"])]
        off = [phrase for phrase in quoted if " ".join(phrase.lower().rstrip("…").split()) not in shown]
        if off: bad.append(f"{callout['text']} (“{off[0]}” is not on the piece as written)"); continue
        cut = set(re.findall(r"([a-z0-9]+)…", name.lower()))
        for word in re.findall(r"[a-z0-9]+", name.lower()):
            stem = [word, re.sub(r"e?s$", "", word), re.sub(r"s$", "", word)]
            # A name cut short with an ellipsis ends in part of a word.
            if word.isdigit() or (word in cut and any(other.startswith(word) for other in visible)): continue
            if not any(form in visible or form in PLAIN for form in stem): bad.append(f"{name} (“{word}” is not on the piece and is not a plain noun)"); break
    return bad


def judge(example, seen):
    """Every principle that applies to this example: did it hold, and if not, why."""
    out = {}
    out[8] = (not seen["line_faults"], "; ".join(seen["line_faults"]))
    bad = code_words(seen)
    out[5] = (not bad, "named: " + "; ".join(bad))
    close = [(callout, window) for callout in seen["callouts"] for window in callout.get("windows", [])]
    empty = [callout["name"] + (" is missing a side in its close-up" if not window["filled"] else " has two sides enlarged by different amounts" if not window["alike"] else f" has a close-up whose two sides look the same ({window['apart']:.1f}px apart)")
             for callout, window in close if not window["filled"] or not window["alike"] or (window["spaces"] and window["apart"] < 1.5)]
    # Words that changed are marked in a close-up as they are in the picture, and nothing is marked where none did.
    reworded = {change["n"] for change in seen["changes"] if any(detail["property"] == "Text" for detail in change["details"])}
    empty += [callout["name"] + (" has changed words that its close-up does not mark" if window["n"] in reworded else " has words marked in its close-up that are not its own")
              for callout, window in close if window["filled"] and bool(window["struck"]) != (window["n"] in reworded)]
    # An amount written on a close-up is one the annotation beside it gives, on the same side.
    for callout, window in close:
        for side, key in enumerate(("before", "after")):
            given = {number for row in callout["rows"] for number in numbers(row[key])}
            if window["filled"]: empty += [f"{callout['name']} says {number} in its close-up and not in its words" for number in window["numbers"][side] if number not in given and not callout["written"]]
    if close: out[10] = (not empty, "; ".join(empty))
    if example.get("themeChanged") is not None:
        theme, look, faults = seen.get("theme") or {}, seen["look"], []
        changed = sorted({item["key"] for item in theme.get("changed", [])})
        if changed != sorted(example["themeChanged"]): faults.append(f"put right {changed}, and {sorted(example['themeChanged'])} needed it")
        faults += [f"{what} is {value:.1f} to 1 against the page" for what, value in look["contrast"].items() if value < 4.4]
        faults += [f"a word mark is {look['marks']:.1f} to 1 against what it is on"] if look["marks"] < 2 else []
        said = " ".join(" ".join(callout["text"].split()) for callout in seen["callouts"])
        faults += [f"“{text}” is no longer in the picture" for text in example["keeps"] if text not in said]
        out[12] = (not faults, "; ".join(faults))
    if example.get("closeUps") is not None:
        drawn, faults = sum(len(callout["windows"]) for callout in seen["callouts"]), []
        if sorted(seen["closeUps"]) != sorted(example["closeUps"]) or drawn != len(example["closeUps"]): faults.append(f"close-ups of {seen['closeUps']} ({drawn} drawn), and {example['closeUps']} were asked for")
        if sorted(seen["closeUpsNotShown"]) != sorted(example["notShown"]): faults.append(f"says it could not show {seen['closeUpsNotShown']}, and that is {example['notShown']}")
        said = " | ".join(" ".join(callout["text"].split()) for callout in seen["callouts"])
        faults += [f"“{text}” is no longer in the picture" for text in example["keeps"] if text not in said]
        out[11] = (not faults, "; ".join(faults))
    if example["group"] == "corpus":
        wrong = [callout["name"] for callout in seen["callouts"] if not callout["written"] and any(line["side"] == "before" for line in callout["lines"]) and not re.search(r"removed", callout["text"], re.I)]
        if seen["loose"]: out["unjudged"] = f"principle 7: {len(seen['loose'])} line(s) could not be tied to an annotation"
        else: out[7] = (not wrong, "annotated on the before side without being removed: " + "; ".join(wrong))
        return out
    found = [match(seen, index, want) for index, want in enumerate(example["expect"])]
    if any(item.get("broken") for item in found): return {"broken": next(item["why"] for item in found if item.get("broken"))}
    missing = [f"{want.get('edit', '')} {item['why']}".strip() for want, item in zip(example["expect"], found) if not item["ok"]]
    out["shown"] = (len(found) - len(missing), len(found))
    out[1] = (not missing, "; ".join(missing))
    if example["group"] == "pile": return out
    if example.get("size"): out[4] = out[1]
    accounted = {number for item in found for number in item["callouts"]}
    extra = [seen["callouts"][number]["text"] for number in range(len(seen["callouts"])) if number not in accounted]
    extra += [line for item in found for line in item.get("more", [])]
    extra += [f"{seen['callouts'][number]['name']} · {row['text']}" for want, item in zip(example["expect"], found) if want["is"] in ("added", "removed", "moved")
              for number in item["callouts"] for row in seen["callouts"][number]["rows"] if row["before"] and row["after"]]
    for side in ("before", "after"):
        stray = [word["text"] for word in seen[side]["marked"] if not any(inside(word["rect"], spot) for item in found for spot in item["spots"][side])]
        if stray: extra.append(f"words marked on the {side} side: " + " ".join(stray[:8]) + (" …" if len(stray) > 8 else ""))
    out[2] = (not extra, "also says: " + " | ".join(extra))
    for want, item in zip(example["expect"], found):
        if want["is"] == "values" and want.get("alike", 1) > 1:
            times = len(item.get("hits", []))
            out[3] = (times == 1, "not said at all" if not times else f"said {times} times: " + " | ".join(seen["callouts"][number]["text"] for number in item["hits"]))
    # A change of shape or spacing, said beside the picture, has a close-up that is on the thing that was edited.
    for want, item in zip(example["expect"], found):
        if want["is"] != "values" or want["css"] not in ("padding", "gap", "border-radius"): continue
        for number in item.get("hits", []):
            callout = seen["callouts"][number]
            if callout["written"] or callout["listed"] or callout.get("banded"): continue
            on = [window for window in callout["windows"] if any(overlaps(window["shows"], spot) for spot in item["spots"]["after"] or [seen["after"]["places"][line["n"]] for line in callout["lines"] if line["n"] in seen["after"]["places"]])]
            if not on: out[10] = (False, f"{callout['name']} " + ("has a close-up of somewhere else" if callout["windows"] else "has no close-up"))
            elif 10 not in out: out[10] = (True, "")
    if example["kind"] == "reword":
        noted = [seen["callouts"][number]["text"] for item in found for number in item["callouts"]]
        marked = all(item["ok"] for item in found)
        out[6] = (marked and not noted, "; ".join(item["why"] for item in found if not item["ok"]) + ("it also gets an annotation: " + " | ".join(noted) if noted else ""))
    removed = {number for want, item in zip(example["expect"], found) if want["is"] == "removed" for number in item["callouts"]}
    wrong = [callout["text"] for number, callout in enumerate(seen["callouts"]) if number not in removed and any(line["side"] == "before" for line in callout["lines"])]
    # A line the probe could not tie to an annotation leaves this unjudged, which is not a pass.
    if seen["loose"]: out["unjudged"] = f"principle 7: {len(seen['loose'])} line(s) could not be tied to an annotation"
    else: out[7] = (not wrong, "annotated on the before side: " + " | ".join(wrong))
    return out


# ---------------------------------------------------------------- self test

def selftest(results):
    """Each check must be able to fail. Take a picture that passes, plant one fault in what was read, judge again."""
    def passing(principle, wanted=lambda example: True):
        return next(((example, seen) for example, seen, verdict in results if example["group"] == ("corpus" if principle >= 11 else "grid") and wanted(example) and verdict.get(principle, (False,))[0]), None)
    fake = lambda **more: dict({"name": "Planted", "text": "Planted · Weight 1 → 2", "rows": [], "kind": "changed", "written": False, "listed": False, "rect": {"left": 0, "top": 0, "right": 1, "bottom": 1}, "lines": [], "windows": []}, **more)
    def plant_missing(example, seen): seen["callouts"] = []; seen["before"]["marked"] = []; seen["after"]["marked"] = []
    def plant_extra(example, seen): seen["callouts"].append(fake())
    def plant_twice(example, seen): seen["callouts"] += [copy.deepcopy(callout) for callout in seen["callouts"] if callout["rows"]]
    def plant_code(example, seen): seen["callouts"][0]["name"] = "div.field label"
    def plant_class(example, seen): seen["callouts"][0]["name"] = "Sub"
    def plant_row(example, seen):
        callout = next(callout for callout in seen["callouts"] if callout["rows"])
        callout["rows"].append({"property": "Line height", "before": "18", "after": "22", "copy": False, "text": "Line height 18 → 22"})
    def plant_unstruck(example, seen): seen["before"]["marked"] = []
    def plant_overmarked(example, seen): seen["after"]["marked"].append(dict(seen["after"]["marked"][0], text="planted"))
    def plant_note(example, seen):
        seen["after"]["places"]["planted"] = seen["after"]["where"]["0"][0]
        seen["callouts"].append(fake(lines=[{"n": "planted", "side": "after"}], text="Planted · Reworded"))
    def plant_before(example, seen): seen["callouts"].append(fake(lines=[{"n": "planted", "side": "before"}]))
    def plant_line(example, seen): seen["line_faults"] = ["words: planted"]
    def plant_blank(example, seen):
        for callout in seen["callouts"]:
            for window in callout["windows"]: window["apart"] = 0
    def plant_other(example, seen):
        for callout in seen["callouts"]:
            for window in callout["windows"]: window["numbers"][1] = ["977"]
    def plant_astray(example, seen):
        for callout in seen["callouts"]:
            for window in callout["windows"]: window["shows"] = {"left": -9, "right": -8, "top": -9, "bottom": -8}
    def plant_unasked(example, seen): seen["closeUps"].append(99)
    def plant_buried(example, seen): seen["callouts"] = [callout for callout in seen["callouts"] if callout["windows"]]
    def plant_faint(example, seen): seen["look"]["contrast"]["a name"] = 1.2
    def plant_silent(example, seen): seen["theme"]["changed"] = []
    plants = [(1, "the annotation and marks are taken away", plant_missing, lambda example: True),
              (2, "an annotation about nothing is added", plant_extra, lambda example: True),
              (2, "an unedited value is listed in the right annotation", plant_row, lambda example: example["kind"].startswith("restyle")),
              (1, "the struck words are taken off the before side", plant_unstruck, lambda example: example["kind"] == "reword" and example["expect"][0].get("struck")),
              (6, "a word that did not change is marked", plant_overmarked, lambda example: example["kind"] == "reword" and isinstance(example["expect"][0].get("fresh"), list)),
              (5, "a name is swapped for a bare class name", plant_class, lambda example: example["kind"].startswith("restyle")),
              (3, "the annotation is said twice", plant_twice, lambda example: example["kind"] == "restyle alike"),
              (5, "a name is swapped for a code name", plant_code, lambda example: example["kind"].startswith("restyle")),
              (6, "the reworded text is given an annotation", plant_note, lambda example: example["kind"] == "reword"),
              (7, "an annotation is put on the before side", plant_before, lambda example: example["kind"] != "remove"),
              (8, "a line fault is reported", plant_line, lambda example: True),
              (10, "the two sides of a close-up look the same", plant_blank, lambda example: bool(example["expect"]) and example["expect"][0].get("css") in ("padding", "gap")),
              (11, "a close-up nobody asked for is there", plant_unasked, lambda example: True),
              (11, "a change loses its annotation with its close-up", plant_buried, lambda example: True),
              (12, "a theme makes the words too faint", plant_faint, lambda example: True),
              (12, "a bad theme is used without a word", plant_silent, lambda example: bool(example.get("themeChanged"))),
              (10, "a close-up gives another amount than its annotation", plant_other, lambda example: bool(example["expect"]) and example["expect"][0].get("css") in ("padding", "gap")),
              (10, "a close-up looks at the wrong place", plant_astray, lambda example: bool(example["expect"]) and example["expect"][0].get("css") in ("padding", "gap", "border-radius"))]
    ok = True
    for principle, what, plant, wanted in plants:
        base = passing(principle, wanted)
        if not base: print(f"  principle {principle}: could not test, no example passes it"); ok = False; continue
        example, seen = base[0], copy.deepcopy(base[1])
        plant(example, seen)
        caught = not judge(example, seen).get(principle, (True,))[0]
        ok = ok and caught
        print(f"  principle {principle}: {'caught' if caught else 'MISSED'} when {what} ({example['id']})")
    return ok


# ---------------------------------------------------------------- report

def titles():
    found = {}
    folder = os.path.join(HERE, "principles")
    for name in sorted(os.listdir(folder)):
        number = re.match(r"(\d+)-", name)
        if number: found[int(number.group(1))] = (read(os.path.join(folder, name)).splitlines()[0].lstrip("# ").strip(), name)
    return found


def main():
    args = sys.argv[1:]
    test = "--selftest" in args
    only = [args[index + 1] for index, arg in enumerate(args) if arg == "--only" and index + 1 < len(args)]
    todo = examples(only)
    work = tempfile.mkdtemp(prefix="diff-anything-evals-")
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        seen_all = list(pool.map(lambda example: look(example, work), todo))
    results, could_not = [], []
    for example, seen in zip(todo, seen_all):
        if "error" in seen: could_not.append((example, "; ".join(seen["error"]))); continue
        verdict = judge(example, seen)
        if "broken" in verdict: could_not.append((example, verdict["broken"])); continue
        results.append((example, seen, verdict))
    if test:
        print("Self test: one fault planted for each check."); ok = selftest(results); shutil.rmtree(work, ignore_errors=True); sys.exit(0 if ok else 1)

    shutil.rmtree(OUT, ignore_errors=True); os.makedirs(os.path.join(OUT, "pictures"))
    named = titles()
    failing = {example["id"] for example, seen, verdict in results if any(isinstance(key, int) and not value[0] for key, value in verdict.items())}
    piled = [item for item in results if item[0]["group"] == "pile"]
    wanted = [example for example, seen, verdict in results if example["id"] in failing or example["group"] == "pile"]
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        made = list(pool.map(lambda example: look(example, work, picture=True), wanted))
    pictures = {}
    for example, path in zip(wanted, made):
        if path:
            name = example["id"].replace("/", "--") + ".png"
            shutil.copy(path, os.path.join(OUT, "pictures", name)); pictures[example["id"]] = "pictures/" + name
    with open(os.path.join(OUT, "read.json"), "w", encoding="utf8") as file:
        json.dump({example["id"]: {"read": seen, "verdict": {str(key): value for key, value in verdict.items()}} for example, seen, verdict in results}, file, indent=1)

    report = [f"# Eval run, {datetime.date.today().strftime('%-d %B %Y')}", "",
              f"{len(results)} examples drawn and read" + (f", {len(could_not)} could not be run" if could_not else "") + ". A principle's score is how many of the examples it applies to hold to it.", "",
              "| | Principle | Holds | Of | |", "| --- | --- | --- | --- | --- |"]
    detail = []
    for number in sorted(named):
        title, file = named[number]
        if number == 9:
            report.append(f"| 9 | {title} | | {len(piled)} | measured, not scored: see below |")
            continue
        scored = [(example, verdict[number]) for example, seen, verdict in results if number in verdict]
        held = sum(ok for _, (ok, _) in scored)
        note = ""
        if number == 4:
            by = {size: [ok for example, (ok, _) in scored if example.get("size") == size] for size in ("tiny", "clear")}
            note = f"small edits {sum(by['tiny'])} of {len(by['tiny'])}, clear edits {sum(by['clear'])} of {len(by['clear'])}"
        report.append(f"| {number} | {title} | {held if scored else ''} | {len(scored)} | {note if scored else 'no examples yet'} |")
        broke = [(example, why) for example, (ok, why) in scored if not ok]
        detail += [f"## {number}. {title}", "", f"{held} of {len(scored)}. What it means and how it is judged: [principles/{file}](../principles/{file})", ""]
        if not broke: detail += ["Every example holds.", ""]
        held_on = [example for example, (ok, _) in scored if ok]
        for example, why in broke:
            detail += [f"**{example['piece']}: {example['does']}**" if example["does"] else f"**{example['piece']}**", "", f"- {why}", f"- example `{example['id']}`", ""]
            if example["id"] in pictures: detail += [f"![{example['id']}]({pictures[example['id']]})", ""]
        made = [example for example in held_on if example["group"] != "corpus"]
        real = [example for example in held_on if example["group"] == "corpus"]
        if made: detail += ["Holds on:", ""] + [f"- ✓ {example['piece']}: {example['does'] if example['group'] == 'grid' else str(example['count']) + ' edits at once'}" for example in made] + [""]
        if real: detail += [f"Holds on {len(real)} real pairs: " + ", ".join(example["id"].split("/")[1] for example in real) + ".", ""]
    if piled:
        title, file = named.get(9, ("As edits pile up", ""))
        detail += [f"## 9. {title}", "", "The same piece with more and more edits made at once. Whether it is still easy to read is for a reader to say, and the reader test has not been run. These are the measurements.", "",
                   "| Edits | In the picture | Annotations | Lines | Line faults | Design drawn at | Names |", "| --- | --- | --- | --- | --- | --- | --- |"]
        for example, seen, verdict in piled:
            shown, total = verdict["shown"]
            detail.append(f"| {example['count']} | {shown} of {total} | {len(seen['callouts'])} | {seen['lines']} | {len(seen['line_faults']) or 'none'} | {round((seen.get('scale') or 0) * 100)}% | {'ok' if verdict[5][0] else 'fault'} |")
        detail.append("")
        for example, seen, verdict in piled:
            if not verdict[1][0]: detail += [f"- At {example['count']} edits, not in the picture: {verdict[1][1]}"]
            if seen["line_faults"]: detail += [f"- At {example['count']} edits, lines: " + "; ".join(seen["line_faults"])]
        detail.append("")
        for example, seen, verdict in piled:
            if example["id"] in pictures: detail += [f"{example['count']} edits", "", f"![{example['id']}]({pictures[example['id']]})", ""]
    unjudged = [(example, verdict["unjudged"]) for example, seen, verdict in results if "unjudged" in verdict]
    if unjudged:
        detail += ["## Could not be judged", "", "These count for nothing: not as a pass and not as a fail.", ""] + [f"- `{example['id']}`: {why}" for example, why in unjudged] + [""]
    if could_not:
        detail += ["## Could not be run", "", "These count for nothing: not as a pass and not as a fail.", ""] + [f"- `{example['id']}`: {why}" for example, why in could_not] + [""]
    text = "\n".join(report + [""] + detail)
    with open(os.path.join(OUT, "report.md"), "w", encoding="utf8") as file: file.write(text)
    shutil.rmtree(work, ignore_errors=True)
    print("\n".join(report)); print("\nFull report:", os.path.join(OUT, "report.md"))


if __name__ == "__main__":
    main()
