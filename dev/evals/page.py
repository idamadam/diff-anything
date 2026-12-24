#!/usr/bin/env python3
"""Checks the parts (kit.js, scripts/page.sh) one at a time, on pages small enough to know the answer to.

    python3 dev/evals/page.py [--only words]

Every case is a page and what must be true of it once it is drawn. What is checked is read back out of the page in the
browser: where the lines end, which words are struck, what the data says was left out.
"""
import json, os, re, shutil, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(HERE))
SCRIPT = os.path.join(ROOT, "skills/diff-anything/scripts/page.sh")
CARD = """<style>*{box-sizing:border-box;margin:0}body{font:15px/21px Arial,sans-serif;padding:20px;background:#eef;color:#111}.card{background:#fff;border-radius:%(radius)s;padding:%(pad)s}h2{font-size:%(size)s;line-height:28px}
.list{display:grid;gap:%(gap)s;margin:12px 0;padding:0;list-style:none}button{border:0;border-radius:6px;background:%(colour)s;color:#fff;font:700 15px/20px Arial;padding:9px 14px}</style>
<div class="card"><h2>%(title)s</h2><p class="hint">For two people</p><ul class="list"><li>Unlimited albums</li><li>%(space)s TB of space</li><li>Print orders</li></ul><button>%(go)s</button>%(extra)s</div>"""
OLD = dict(radius="8px", pad="16px", size="20px", gap="6px", colour="#222", title="Studio", space="2", go="Start", extra="")
NEW = dict(OLD, radius="20px", pad="24px", size="24px", gap="12px", colour="#2b50e0", space="5", go="Start today")
PROBE = """<script>window.addEventListener('load',()=>{const wait=()=>{if(!document.documentElement.dataset.diffAnything)return setTimeout(wait,20);
const box=(n)=>{const b=n.getBoundingClientRect();return [b.left,b.top,b.right,b.bottom].map((v)=>Math.round(v*10)/10)};const all=(s,r=document)=>[...r.querySelectorAll(s)];
const marks=all('diff-view iframe').map((f)=>all('#critter-change-islands .critter-annotation',f.contentWindow.document).length);
const out={views:all('diff-view .shell').map(box),callouts:all('diff-callout').map((n)=>({box:box(n),title:(n.querySelector('.note-title')||{}).textContent||'',rows:all('.note-row',n).map((r)=>r.textContent),say:(n.querySelector('.note-say')||{}).textContent||'',del:all('del',n).map((d)=>d.textContent),ins:all('ins',n).map((d)=>d.textContent),window:all('.window',n).length})),
paths:all('.page-lines path').map((p)=>{const a=p.getPointAtLength(0),b=p.getPointAtLength(p.getTotalLength());return [a.x,a.y,b.x,b.y].map((v)=>Math.round(v*10)/10)}),dots:all('.page-lines circle').map((c)=>[+c.getAttribute('cx'),+c.getAttribute('cy')]),
values:all('diff-value').map((v)=>v.textContent),boxes:all('diff-view').map((v)=>v.querySelectorAll('.box').length),together:(()=>{const v=document.querySelector('diff-view[marks*=together]');if(!v)return null;const d=v.querySelector('iframe').contentWindow.document,w=(k)=>all('[data-diff-word='+k+']',d).map((n)=>n.textContent);for(const n of all('p,.cost',d))n.after(' ');return {text:[...d.body.querySelectorAll('p,.cost')].map((n)=>n.textContent.trim()).join(' ').replace(/\\s+/g,' '),was:w('was'),now:w('now'),cost:d.querySelector('.cost')?d.querySelector('.cost').offsetWidth:0}})(),valueWords:all('diff-value').map((v)=>[all('del',v).map((d)=>d.textContent),all('ins',v).map((d)=>d.textContent)]),windows:all('.window').map(box),space:all('.marks').map((m)=>({rects:all(':scope > rect',m).length,text:all('text',m).map((t)=>t.textContent)})),marks,
places:Object.fromEntries(all('diff-view[id]').map((v)=>[v.id,Object.fromEntries(['.card','h2','button','.list','.hint'].map((s)=>{const f=v.querySelector('iframe'),n=f.contentWindow.document.querySelector(s);if(!n)return [s,null];const o=f.getBoundingClientRect(),k=o.width/f.offsetWidth,b=n.getBoundingClientRect();return [s,[o.left+b.left*k,o.top+b.top*k,o.left+b.right*k,o.top+b.bottom*k]]}))])),paper:getComputedStyle(document.body).backgroundColor,failed:document.documentElement.dataset.diffAnything==='failed'};
const s=document.createElement('script');s.type='application/json';s.id='probe';s.textContent=JSON.stringify(out).replace(/</g,'\\\\u003c');document.body.append(s)};wait()})</script>"""


def draw(work, name, page, sides=None, theme="none", files=True):
    folder = os.path.join(work, re.sub(r"\W+", "-", name)); os.makedirs(folder, exist_ok=True)
    for side, values in (sides or {"was": OLD, "now": NEW}).items():
        with open(os.path.join(folder, side + ".html"), "w", encoding="utf8") as file: file.write(values if isinstance(values, str) else CARD % values)
    names = list((sides or {"was": 0, "now": 0}).keys())
    head = "".join(f'<diff-version id="{side}" src="{side}.html" width="300"></diff-version>\n' for side in names) if files else ""
    path = os.path.join(folder, "page.html"); open(path, "w", encoding="utf8").write(head + PROBE + page)
    made = subprocess.run(["sh", SCRIPT, path, "--theme", theme, "--json"], capture_output=True, text=True, cwd=folder)
    dom = subprocess.run([os.environ.get("CHROME_PATH", "google-chrome"), "--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars", "--window-size=1600,900", "--virtual-time-budget=8000", "--dump-dom", "file://" + os.path.join(folder, "page.built.html")], capture_output=True, text=True).stdout
    probe = re.search(r'<script type="application/json" id="probe">(.*?)</script>', dom, re.S)
    try: data = json.loads(made.stdout)
    except ValueError: data = {"error": (made.stdout + made.stderr).strip()}
    return data, json.loads(probe[1]) if probe else {}


PAIR = '<div style="display:flex;gap:20px;padding:30px"><diff-view of="was" id="a" width="240"></diff-view><diff-view of="now" id="b" width="240"></diff-view>%s</div>'
COLUMN = '<div style="margin-left:50px;width:%dpx">%s</div>'
def near(a, b, by=1.5): return abs(a - b) <= by


def cases(work, only):
    results = []
    def check(name, ok, why=""): results.append((name, bool(ok), why))
    def case(name): return not only or only in name

    if case("words"):
        d, p = draw(work, "words", PAIR % ""); check("space is not shaded unless asked for", not p["space"], p["space"])
        d, p = draw(work, "space", PAIR.replace('width="240"', 'width="240" marks="words, space"') % "")
        check("words are marked on both sides without being asked for", p["marks"][0] >= 2 and p["marks"][1] >= 2, p["marks"])
        check("space that changed is shaded on both sides, with how much", all(s["rects"] >= 6 for s in p["space"]) and "16" in p["space"][0]["text"] and "24" in p["space"][1]["text"], p["space"])
        d, p = draw(work, "words off", '<diff-view of="now" id="b" marks="none"></diff-view>'); check("marks can be turned off", p["marks"] == [0] and not p["space"], (p["marks"], p["space"]))
        check("what the page does not say is listed", {row["property"] for row in d["notShown"]} >= {"Radius", "Padding", "Gap", "Background", "Font size"} and len([row for row in d["notShown"] if row["property"] in ("Text", "Reworded")]) >= 1, d["notShown"])
    if case("callouts"):
        d, p = draw(work, "callouts", PAIR % (COLUMN % (300, '<diff-callouts on="b"></diff-callouts>')))
        rows = " ".join(row for c in p["callouts"] for row in c["rows"])
        check("every change measured is said, with old and new", all(text in rows for text in ("Radius8→20", "Padding16→24", "Font size20→24", "Gap6→12")) and "Background" in rows, rows)
        check("nothing is left unsaid", d["notShown"] == [], d["notShown"]); check("nothing is wrong with the page", d["problems"] == [], d["problems"])
        check("each callout has its line", len(p["paths"]) == len(p["callouts"]) >= 4, (len(p["paths"]), len(p["callouts"])))
        boxes = sorted(c["box"] for c in p["callouts"]); tops = sorted(c["box"][1::2] for c in p["callouts"])
        check("callouts never touch", all(a[1] + 10 <= b[0] for a, b in zip(tops, tops[1:])), tops)
        ends = sorted(path[3] for path in p["paths"]); check("a line ends level with the name of its callout", all(any(near(y, c["box"][1] + 9.5, 2.5) for c in p["callouts"]) for y in ends), (ends, tops))
        check("a line ends just before its callout", all(near(path[2], p["callouts"][0]["box"][0] - 8, 1) for path in p["paths"]), p["paths"])
        view, places = p["views"][1], p["places"]["b"]
        check("a dot is on its thing or at the edge of the view", all(any(b and b[0] <= x <= b[2] + 6 and b[1] - 3 <= y <= b[3] + 3 for b in places.values()) or near(x, view[2] + 8, 1) for x, y in p["dots"]), p["dots"])
        check("no two dots share a height", all(b - a >= 5 for a, b in zip(sorted(y for x, y in p["dots"]), sorted(y for x, y in p["dots"])[1:])), p["dots"])
        order = [y for y, _ in sorted(((path[1], path[3]) for path in p["paths"]))]; ends = [e for _, e in sorted(((path[1], path[3]) for path in p["paths"]))]; check("lines do not cross", ends == sorted(ends), p["paths"])
        d, p = draw(work, "left", '<div style="display:flex;gap:50px;padding:30px"><diff-callouts on="b" style="width:240px;text-align:right"></diff-callouts><diff-view of="now" id="b"></diff-view></div>')
        check("a column on the left works the same", d["problems"] == [] and len(p["paths"]) == len(p["callouts"]) and all(path[2] < path[0] for path in p["paths"]), (d["problems"], p["paths"]))
        d, p = draw(work, "under", '<div style="padding:30px"><diff-view of="now" id="b"></diff-view><diff-callout on="b" about="button" style="margin-top:40px"></diff-callout></div>')
        check("a callout under its view has a line down to it", len(p["paths"]) == 1 and near(p["paths"][0][0], p["paths"][0][2], 3) and p["paths"][0][3] > p["views"][0][3], p["paths"])
        d, p = draw(work, "pick", PAIR % (COLUMN % (300, '<diff-callouts on="b" only=".card, h2"></diff-callouts>'))); check("a column can be kept to some things", len(p["callouts"]) == 2 and any(row["property"] == "Gap" or row["property"] == "Background" for row in d["notShown"]), (p["callouts"], d["notShown"]))
        crowd = [dict(OLD, extra="".join(f'<p class="x{n}" style="color:#{c}">Line {n}</p>' for n in range(10))) for c in ("111", "a33")]; crowd[1]["extra"] = "".join(f'<p class="x{n}" style="color:#a{n}3;font-size:{12 + n}px">Line {n}</p>' for n in range(10))
        d, p = draw(work, "crowd", PAIR % (COLUMN % (300, '<diff-callouts on="b"></diff-callouts>')), {"was": crowd[0], "now": crowd[1]}); tops = sorted(c["box"][1::2] for c in p["callouts"])
        pairs = sorted((path[1], path[3]) for path in p["paths"]); check("ten close together still do not touch or cross", len(p["callouts"]) >= 8 and all(a[1] + 10 <= b[0] for a, b in zip(tops, tops[1:])) and [e for _, e in pairs] == sorted(e for _, e in pairs) and not d["problems"], (len(p["callouts"]), d["problems"], pairs))
    if case("restraint"):
        d, p = draw(work, "restraint", PAIR.replace('width="240"', 'width="240" marks="words, space"') % (COLUMN % (300, '<diff-callouts on="b"></diff-callouts>'))); check("says when a change is shown twice", any("both shaded and listed" in x for x in d["crowded"]), d["crowded"])
        many = [dict(OLD, extra="".join(f'<p style="font-size:{size + n * step}px">Line {n}</p>' for n in range(11))) for size, step in ((12, 0), (13, 1))]
        d, p = draw(work, "too many", PAIR % (COLUMN % (300, '<diff-callouts on="b"></diff-callouts>')), {"was": many[0], "now": many[1]}); check("says when there are too many callouts to follow", any("about eight" in x for x in d["crowded"]), d["crowded"])
    if case("written"):
        d, p = draw(work, "written", PAIR % (COLUMN % (300, '<diff-callouts on="b"><diff-callout about="button" name="The way in">Says when.</diff-callout></diff-callouts>'))); mine = next(c for c in p["callouts"] if c["title"] == "The way in")
        check("words of your own keep what was measured", mine["say"] == "Says when." and any("Background" in row for row in mine["rows"]), mine); check("and the words that changed", mine["ins"] and "today" in " ".join(mine["ins"]), mine)
        check("a thing you wrote about is not said twice", sum("Background" in " ".join(c["rows"]) for c in p["callouts"]) == 1, p["callouts"])
        d, p = draw(work, "claimed", PAIR % (COLUMN % (300, '<diff-callout on="b" about=".hint" name="Small print"><diff-value from="7.1" to="4.6">Contrast</diff-value></diff-callout>'))); check("a value of your own is shown and named as not measured", p["callouts"][0]["rows"] == ["Contrast7.1→4.6"] and d["notMeasured"] == [{"about": "Small print", "value": "Contrast", "from": "7.1", "to": "4.6"}], (p["callouts"], d.get("notMeasured")))
    if case("values"):
        d, p = draw(work, "values", '<p style="width:500px">Room <diff-value about=".card" show="Padding"></diff-value>, colour <diff-value about="button" show="Background"></diff-value>, words <diff-value about="button" show="Text"></diff-value>, list <diff-value about="li:nth-child(2)" show="Text"></diff-value></p>')
        check("a value in a sentence is the measured one", p["values"][0] == "16→24" and p["values"][1] == "→", p["values"]); check("words in a sentence are struck and underlined", p["valueWords"][2] == [[], ["today"]] and p["valueWords"][3] == [["2"], ["5"]], p["valueWords"])
        d2, p2 = draw(work, "bare words", '<p>It now holds <diff-value about="li:nth-child(2)" show="Words"></diff-value> TB.</p>'); check("a value can be only the words that changed", p2["values"] == ["2 5"] and p2["valueWords"] == [[["2"], ["5"]]], (p2.get("values"), d2.get("error")))
        check("a value counts as said", not any(row["property"] in ("Padding", "Background") for row in d["notShown"]), d["notShown"])
    if case("closeups"):
        d, p = draw(work, "closeups", '<div style="width:500px"><p>Text <diff-closeup about="button"></diff-closeup> and <diff-closeup about=".card" show="Padding" width="240"></diff-closeup></p></div>'); check("a close-up can stand in a sentence, at the width asked for", len(p["windows"]) == 2 and near(p["windows"][1][2] - p["windows"][1][0], 240), (p["windows"], d.get("problems"), d.get("error")))
        long = '<style>*{margin:0}body{font:13.5px/19px Arial;padding:20px}</style><p class="rule">Free changes until 6 %s the day before.</p>'
        d, p = draw(work, "long line", '<diff-closeup about=".rule" width="430"></diff-closeup>', {"was": long % "pm", "now": long % "am"}); check("a line of words can be enlarged whole", len(p["windows"]) == 1 and not d["problems"], (p["windows"], d["problems"]))
        d, p = draw(work, "narrow", '<div style="padding:30px;width:360px"><diff-view of="now" id="b"></diff-view><diff-callout on="b" about="button" closeup style="margin-top:40px;width:220px"></diff-callout></div>'); check("a close-up fits a narrow callout", len(p["windows"]) == 1 and p["windows"][0][2] <= p["callouts"][0]["box"][0] + 221, (p["windows"], p["callouts"]))
    if case("versions"):
        three = {"base": OLD, "a": NEW, "b": dict(OLD, colour="#a33", go="Go")}
        d, p = draw(work, "versions", '<div style="display:flex;gap:20px"><diff-view of="base" id="x"></diff-view><diff-view of="a" id="y"></diff-view><diff-view of="b" id="z"></diff-view></div>', three)
        check("with several versions each is compared with the first", [(c["before"], c["after"]) for c in d["comparisons"]] == [("base", "a"), ("base", "b")] and p["marks"][0] == 0 and p["marks"][2] > 0, ([(c["before"], c["after"]) for c in d["comparisons"]], p["marks"]))
        steps = "".join(f'<diff-version id="{n}" {f} src="{n}.html" width="300"></diff-version>\n' for n, f in (("base", ""), ("a", 'from="base"'), ("b", 'from="a"')))
        folder = os.path.join(work, "versions"); open(os.path.join(folder, "steps.html"), "w").write(steps + '<diff-view of="a"></diff-view><diff-view of="b"></diff-view>')
        made = json.loads(subprocess.run(["sh", SCRIPT, os.path.join(folder, "steps.html"), "--theme", "none", "--json"], capture_output=True, text=True).stdout); check("a version can come from another than the first", [(c["before"], c["after"]) for c in made["comparisons"]] == [("base", "a"), ("a", "b")], made.get("error") or [(c["before"], c["after"]) for c in made["comparisons"]])
        d, p = draw(work, "inline", '<diff-version id="was" width="300"><script type="text/plain">' + CARD % OLD + '</script></diff-version><diff-version id="now" width="300"><script type="text/plain">' + CARD % NEW + '</script></diff-version><diff-view of="now" id="b"></diff-view>', files=False); check("a version can be written in the page", d.get("comparisons") and d["comparisons"][0]["total"] >= 5, d.get("error"))
    if case("crop"):
        d, p = draw(work, "crop", '<div style="display:flex;gap:20px"><diff-view of="was" id="a" crop="button" width="200"></diff-view><diff-view of="now" id="b" crop="button" width="200"></diff-view></div>'); a, b = p["views"]; check("two crops of one thing are the same size and scale", near(a[2] - a[0], b[2] - b[0]) and near(a[3] - a[1], b[3] - b[1]), p["views"])
        check("the thing is inside its crop", all(v[0] <= p["places"][k]["button"][0] and v[2] >= p["places"][k]["button"][2] and v[1] <= p["places"][k]["button"][1] and v[3] >= p["places"][k]["button"][3] for v, k in zip(p["views"], "ab")), (p["views"], p["places"]))
        d, p = draw(work, "alone", '<div style="display:flex"><diff-view of="now" id="b" crop="button" alone width="260"></diff-view><diff-callouts on="b" style="width:200px;margin-left:50px"></diff-callouts></div>'); check("a thing on its own is only itself", len(p["callouts"]) == 1 and "button" in p["callouts"][0]["title"], p["callouts"])
        d, p = draw(work, "outside", PAIR.replace('id="b" width', 'id="b" crop="h2" width') % (COLUMN % (300, '<diff-callouts on="b"></diff-callouts>'))); check("what a crop leaves out gets no callout and is listed", not any("Start" in c["title"] for c in p["callouts"]) and any(row["property"] == "Background" for row in d["notShown"]), (p["callouts"], d["notShown"]))
    if case("broke"):
        bar = '<style>*{box-sizing:border-box;margin:0}body{font:15px/21px Arial;padding:20px}.b{display:flex;gap:12px;align-items:center}.b p{flex:none}.btn{border:0;font:700 15px/20px Arial;padding:%s;background:#222;color:#fff}</style><div class="b"><p>Two parcels</p><button class="btn">Choose pickup time</button></div>'
        d, p = draw(work, "broke", PAIR % (COLUMN % (300, '<diff-callouts on="b" show="broke" component=".btn"></diff-callouts>')), {"was": bar % "9px 8px", "now": bar % "9px 26px"}); check("what a change broke is found and pointed at", d["broke"][0]["needsALook"] and [f["kind"] for f in d["broke"][0]["found"]] == ["wraps"] and p["callouts"][0]["rows"] == ["Lines1→2"] and len(p["paths"]) == 1, (d.get("broke"), p["callouts"]))
        d, p = draw(work, "broke nothing", PAIR % (COLUMN % (300, '<diff-callouts on="b" show="broke" component=".btn"></diff-callouts>')), {"was": bar % "9px 8px", "now": bar % "9px 9px"}); check("and nothing is made up where nothing broke", not d["broke"][0]["needsALook"] and not p["callouts"], d.get("broke"))
        clip = '<style>*{box-sizing:border-box;margin:0}body{font:15px/21px Arial;padding:20px}.l{height:140px;overflow:hidden}.f{display:block;height:%s;width:100%%;font:%s Arial}.r{padding:4px 0}</style><div class="l">' + "".join('<div class="r"><input class="f" value="Row"></div>' for _ in range(6)) + "</div>"
        d, p = draw(work, "clipped", PAIR % (COLUMN % (300, '<diff-callouts on="b" show="broke" component=".f"><diff-callout about=".f" name="The list">Four was enough.</diff-callout></diff-callouts>')), {"was": clip % ("24px", "14px"), "now": clip % ("40px", "16px")})
        check("a list that is cut off is no taller than what shows", near(p["views"][0][3], p["views"][1][3]) and d["sizes"]["now"]["height"] == 180, (p["views"], d.get("sizes"), d.get("error")))
        check("your name and words go on what was found, once", len(p["callouts"]) == 1 and p["callouts"][0]["title"] == "The list" and p["callouts"][0]["say"] == "Four was enough." and "Rows in view4→2" in p["callouts"][0]["rows"], (p["callouts"], d.get("error")))
        check("the type in a field is measured", any(x["property"] == "Font size" for c in d["comparisons"][0]["changes"] for x in c["details"]), d["comparisons"][0]["changes"][:1])
        check("rows that only went out of sight are not called removed", not any(c["kind"] in ("added", "removed") for c in d["comparisons"][0]["changes"]), [c["kind"] for c in d["comparisons"][0]["changes"]])
    if case("check"):
        words = '<style>*{margin:0}body{font:15px/21px Arial;padding:20px;color:#222}</style><p style="color:%s">Free changes until 6 %s the day before.</p><p>%s this ticket</p>'
        d, p = draw(work, "check", '<diff-view of="now"></diff-view>', {"was": words % ("#666", "pm", "View"), "now": words % ("#aaa", "am", "Show")}); check("a changed fact and faint words are pointed out, and nothing else", [c["why"].split(":")[0] for c in d["check"]] == ["A fact changed in the words", "Harder to read"] and d["check"][0]["from"] == "pm", d.get("check"))
    if case("anywhere"):
        d, p = draw(work, "anywhere", '<style>.sides,.board,.value,.window,.words{display:block;color:rgb(1,2,3)}</style><p class="sides">Card <diff-value about=".card" show="Height"></diff-value> px. <diff-value from="7.1" to="4.6">Contrast</diff-value></p><diff-view of="now" frame="none" marks="none"></diff-view>'); check("a value of your own can stand anywhere", p["values"][1] == "Contrast 7.1→4.6" and d["notMeasured"][0]["value"] == "Contrast", (p["values"], d.get("notMeasured"), d.get("error"))); check("how tall a thing is drawn can be said though nobody wrote it down", re.fullmatch(r"\d+→\d+", p["values"][0]), p["values"])
        kit = open(os.path.join(ROOT, "skills/diff-anything/kit.js")).read(); css = json.loads(re.search(r'look\.textContent = ("(?:[^"\\]|\\.)*")', kit)[1]); loose = [rule for rule in re.findall(r"([^{}]+)\{", re.sub(r"/\*.*?\*/", "", css, flags=re.S)) for name in rule.split(",") if name.strip().startswith(".") and not name.strip().startswith(".page-lines")]; check("the kit's styles stay inside its tags", not loose, loose[:5])
    if case("theme"):
        theme = os.path.join(work, "theme.json"); json.dump({"paper": "#101828", "ink": "#ffffff"}, open(theme, "w"))
        d, p = draw(work, "theme", PAIR % "", theme=theme); check("the project's theme is used", p["paper"] == "rgb(16, 24, 40)", p["paper"]); d, p = draw(work, "own look", "<style>body{background:#fffbe6}</style>" + PAIR % "", theme=theme); check("and the page's own style wins over it", p["paper"] == "rgb(255, 251, 230)", p["paper"])
    if case("cases"):
        E, R = os.path.join(ROOT, "examples"), os.path.join(ROOT, "examples/rollout"); real = {"tell-someone": ("plan-before.html", "plan-after.html"), "before-and-after": ("plan-before.html", "plan-after.html"), "one-picture": ("plan-before.html", "plan-after.html"), "written-note": ("alerts-before.html", "alerts-after.html")}
        for file in sorted(os.listdir(os.path.join(ROOT, "skills/diff-anything/cases"))):
            name = file[:-5]; folder = os.path.join(work, "case-" + name); os.makedirs(folder); shutil.copy(os.path.join(ROOT, "skills/diff-anything/cases", file), folder)
            if name in real: [shutil.copy(os.path.join(E, a), os.path.join(folder, b)) for a, b in zip(real[name], ("before.html", "after.html"))]
            elif name == "directions": [shutil.copy(os.path.join(E, a), os.path.join(folder, b)) for a, b in (("booking-before.html", "today.html"), ("booking-after.html", "calm.html"), ("pages/booking-bold.html", "bold.html"))]
            elif name == "pictures": [shutil.copy(os.path.join(E, "pictures", a), os.path.join(folder, b)) for a, b in (("hook-before.png", "before.png"), ("hook-after.png", "after.png"), ("hook.json", "changes.json"))]
            elif name == "rollout": [shutil.copytree(os.path.join(R, side), os.path.join(folder, side)) for side in ("before", "after")]
            made = subprocess.run(["sh", SCRIPT, os.path.join(folder, file), "--theme", "none", "--json"], capture_output=True, text=True)
            try: data = json.loads(made.stdout)
            except ValueError: data = {"error": made.stdout + made.stderr}
            check("the case " + name + " draws with nothing wrong", not data.get("error") and data["problems"] == [] and data["crowded"] == [], data.get("error") or data["problems"] + data["crowded"])
            check("and shows what changed, not only the result", data.get("comparisons") and any(tag in open(os.path.join(folder, file)).read() for tag in ("diff-callout", "diff-value")), name)
            if name == "rollout": check("and finds the four places that broke", sum(row["needsALook"] for row in data["broke"]) == 4, data["broke"])
    if case("pictures"):
        folder = os.path.join(work, "shots"); os.makedirs(folder); CHROME = os.environ.get("CHROME_PATH", "google-chrome")
        def shoot(name, html): open(os.path.join(folder, name + ".html"), "w").write('<style>*{box-sizing:border-box;margin:0}body{font:16px/22px Arial,sans-serif;padding:20px;width:500px;height:400px;background:#fff;color:#222}p{margin-bottom:14px}</style>' + html); subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--no-sandbox", "--hide-scrollbars", "--window-size=500,400", "--screenshot=" + os.path.join(folder, name + ".png"), "file://" + os.path.join(folder, name + ".html")], capture_output=True)
        rows = "<p>Orders shipped this week</p>%s<p style='padding-top:%dpx'>Returns waiting for a label</p><p style='color:%s'>Invoices that need a look</p>%s<p>Customers who wrote back</p>"
        shoot("before", rows % ("", 0, "#1a7f37", "<p>Drafts nobody has opened</p>")); shoot("after", rows % ("<p>Something for the holidays</p>", 16, "#c62828", "")); shoot("other", "<div style='columns:3;font-size:9px'>" + "Quite another screen, full of small words. " * 60 + "</div>")
        read = lambda a, b, *more: subprocess.run(["sh", os.path.join(ROOT, "skills/diff-anything/scripts/read-pictures.sh"), os.path.join(folder, a), os.path.join(folder, b), *more], capture_output=True, text=True)
        path = os.path.join(folder, "changes.json"); made = read("before.png", "after.png", "--out", path); found = json.load(open(path)) if os.path.exists(path) else {"changes": []}; hints = [c["hint"] for c in found["changes"]]
        check("two screenshots: what is new, gone and recoloured is found, with the space that came with it, and nothing else", len(hints) == 3 and hints[0].startswith("new, ") and hints[0].endswith("moved down 52 px") and "new colour" in hints and any(h.startswith("gone") for h in hints), hints or made.stderr)
        colours = [c["measurements"]["Colour"] for c in found["changes"] if "Colour" in c.get("measurements", {})]; check("the colours are the real ones", colours == [{"from": "#1a7f37", "to": "#c62828"}], colours)
        check("nothing is named by a machine, and it says what measured it", all(c["name"] == "" for c in found["changes"]) and found.get("measuredBy"), found)
        check("the same picture twice is no change", json.loads(read("before.png", "before.png").stdout or "{}").get("changes") == [], "")
        made = read("before.png", "other.png"); check("two different screens are not forced to match", made.returncode and "two different things" in made.stderr, made.stdout[:200] + made.stderr)
        shoot("green", "<h1 style='color:#1a7f37'>Paid</h1>"); shoot("red", "<h1 style='color:#c62828'>Paid</h1>"); check("but one thing that only changed colour is not two screens", [c["hint"] for c in json.loads(read("green.png", "red.png").stdout or '{"changes":[]}')["changes"]] == ["new colour"], "")
        tags = '<diff-version id="was" src="before.png"></diff-version>\n<diff-version id="now" src="after.png" changes="%s"></diff-version>\n'
        def drawn(name, changes, page):
            at = os.path.join(folder, name + ".json"); open(at, "w").write(changes if isinstance(changes, str) else json.dumps(changes)); head = tags % (name + ".json"); target = os.path.join(work, re.sub(r"\W+", "-", name)); os.makedirs(target, exist_ok=True)
            for file in ("before.png", "after.png", name + ".json"): shutil.copy(os.path.join(folder, file), target)
            return draw(work, name, head + page, files=False)
        ALL = '<div style="display:flex;gap:40px;padding:20px"><diff-view of="now" id="v" width="500"></diff-view><diff-callouts on="v" closeups="all" style="width:300px"></diff-callouts></div>'
        d, p = drawn("unnamed", found, ALL); check("a change with no name is not drawn, and the hint says which", "has no name" in d.get("error", "") and "new colour" in d.get("error", ""), d.get("error"))
        for change, name in zip(found["changes"], ("The holiday line", "The invoices line", "The drafts line")): change["name"] = name
        d, p = drawn("named", found, ALL); check("once named, the list draws as it is", not d.get("error") and d["problems"] == [] and sorted(c["title"] for c in p["callouts"]) == sorted(c["name"] for c in found["changes"]) and len(p["windows"]) == 3, (d.get("error"), d.get("problems"), [c["title"] for c in p.get("callouts", [])]))
        A, B, C = dict(left=20, top=20, width=100, height=40), dict(left=60, top=120, width=100, height=40), dict(left=20, top=20, width=100, height=60); one = lambda *changes: {"measuredBy": "test.py", "changes": list(changes)}
        d, p = drawn("kinds", one(dict(name="Gone", whereBefore=A), dict(name="New", whereAfter=B), dict(name="Moved", whereBefore=A, whereAfter=B), dict(name="Grew", whereBefore=A, whereAfter=C, measurements={"Height": {"from": "40 px", "to": "60 px"}}), dict(name="Slid", whereBefore=A, whereAfter=B, kind="recoloured", comment="Only the colour matters.")), ALL)
        kinds = [c["kind"] for c in d["comparisons"][0]["changes"]] if d.get("comparisons") else d; check("what kind of change it is follows from its places, unless said", kinds == ["gone", "new", "moved", "changed", "changed"], kinds); check("a measurement and a comment are on the callout", any("40 px" in "".join(c["rows"]) and "60 px" in "".join(c["rows"]) for c in p["callouts"] if c["title"] == "Grew") and any(c["say"] == "Only the colour matters." for c in p["callouts"]), p.get("callouts"))
        built = os.path.join(work, "kinds", "page.built.html"); check("the page says what measured it", "test.py" in open(built).read() and d.get("notMeasuredHere") == [{"version": "now", "measuredBy": "test.py"}], d.get("notMeasuredHere"))
        d, p = drawn("by name", one(dict(name="The arm", whereBefore=A, whereAfter=C, measurements={"Thickness": {"from": "6 mm", "to": "9 mm"}}), dict(name="The hole", whereBefore=B)), '<diff-view of="now" id="v"></diff-view><p>It is <diff-value about="The arm" show="Thickness"></diff-value> thick.</p><diff-closeup about="The hole"></diff-closeup>'); check("a value and a close-up take a change by its name", p.get("values") == ["6 mm→9 mm"] and len(p["windows"]) == 1 and d["notShown"] == [], (d.get("error"), p.get("values"), d.get("notShown")))
        d, p = drawn("cropped", one(dict(name="The arm", whereBefore=B, whereAfter=B, kind="changed"), dict(name="The new bit", whereAfter=A)), '<diff-view of="was" crop="The new bit" pad="30" width="200" box="The new bit"></diff-view><diff-view of="now" crop="The new bit" pad="30" width="200" box="The new bit"></diff-view><diff-view of="now" box></diff-view>'); check("a picture is cropped and boxed by the name of a change, with no box where there was nothing yet", p.get("boxes") == [0, 1, 2] and p["views"][0][2] - p["views"][0][0] == p["views"][1][2] - p["views"][1][0], (d.get("error"), p.get("boxes"), p.get("views")))
        V = '<diff-view of="now"></diff-view>'
        for what, changes, says in [("a list that is not JSON", "{nope", "not JSON"), ("a list that is only a list", "[]", "needs a file like this"), ("nothing said about who measured", {"changes": []}, "Add `measuredBy`"), ("a change with no place", one(dict(name="X")), "needs a place"), ("a place off the picture", one(dict(name="X", whereAfter=dict(A, left=5000))), "500 by 400 pixels"), ("a place that is a list", one(dict(name="X", whereAfter=[1, 2, 3, 4])), "left, top, width and height"), ("a word that is not a kind", one(dict(name="X", whereAfter=A, kind="wobbled")), "changed, new, gone or moved"), ("a setting that is not there", one(dict(name="X", whereAfter=A, was=A)), "no setting called was"), ("a from with no to", one(dict(name="X", whereBefore=A, whereAfter=C, measurements={"Height": {"from": 1}})), "`from` and `to`")]:
            d, p = drawn(what, changes, V); check("says what is wrong: " + what, says in d.get("error", ""), d.get("error") or "no error")
        d, p = draw(work, "html with a list", '<script type="application/json"></script><diff-version id="then" src="was.html"></diff-version>\n<diff-version id="later" src="now.html" changes="x.json"></diff-version>\n<diff-view of="later"></diff-view>', files=False); check("says which list is missing", "No such file: x.json" in d.get("error", ""), d.get("error"))
    if case("together"):
        words = '<style>body{font:15px/21px Arial;padding:20px;width:300px}.cost{display:inline-block;width:20px;height:20px;line-height:20px;border-radius:50%%;background:#111;color:#fff;text-align:center;overflow:hidden}</style><span class="cost">%s</span><p class="a">Heal %s at the start of <b>your</b> turn.</p>%s<p class="c">The end.</p>%s'
        d, p = draw(work, "together", '<diff-view of="now" id="b" marks="together"></diff-view>', {"was": words % (5, 4, '<p class="gone">Draw a card.</p>', ""), "now": words % (6, 2, "", '<p class="new">Discard one.</p>')}); shown = p.get("together") or {}
        check("old and new stand together on one copy, in order", shown.get("text") == "5 6 Heal 4 2 at the start of your turn. Draw a card. The end. Discard one." and shown.get("was") == ["5", "4", "Draw a card."] and shown.get("now") == ["6", "2", "Discard one."], (d.get("error"), shown)); check("a circle made for one number makes room for two", shown.get("cost", 0) > 28, shown); check("and nothing is listed as left out", d.get("notShown") == [], d.get("notShown"))
        for what, page, says in [("together on the earlier version", '<diff-view of="was" marks="together"></diff-view>', "of the later version")]: d, p = draw(work, what, page); check("says what is wrong: " + what, says in d.get("error", ""), d.get("error") or "no error")
    if case("box"):
        d, p = draw(work, "box", '<diff-view of="now" id="b" box></diff-view><diff-view of="now" id="c" box="button"></diff-view><diff-view of="now" id="d" box=".nope"></diff-view>'); check("a box goes round what changed", p["boxes"][0] >= 1 and p["boxes"][1] == 1, p["boxes"]); check("or round what is picked, and one that matches nothing is said", p["boxes"][2] == 0 and any("matches nothing" in one for one in d["problems"]), d["problems"])
    if case("by thing"):
        day = '<style>*{box-sizing:border-box;margin:0}body{font:%s Arial;padding:%s;width:300px;background:#fff}h1{font-size:%s}h2{font-size:%s}.days{display:flex;gap:%s}.day{flex:1;border-radius:%s;padding:%s;border:%s solid #333}.on{background:%s;color:#fff}.sum{font-size:%s;margin:%s 0}button{border-radius:%s;padding:%s;background:%s;color:#fff;border:0}.pic{height:%s}</style><h1>Book a wheel</h1><div class="pic" role="img" aria-label="A bowl"></div><h2>Pick a day</h2><div class="days"><div class="day">Thu</div><div class="day on">Fri</div><div class="day">Sat</div></div><h2>Pick a time</h2><p class="time">Three in the afternoon</p><div class="sum"><span>1 person</span> <span>$95</span></div><button>Book it</button>'
        A = ("16px/24px", "28px", "40px", "28px", "14px", "18px", "16px", "2px", "#333", "20px", "30px", "18px", "22px", "#a33", "120px"); B = ("15px/22px", "24px", "32px", "21px", "8px", "10px", "8px", "1px", "#a33", "17px", "20px", "10px", "14px", "#722", "90px")
        d, p = draw(work, "by thing", COLUMN % (300, '') + '<div style="display:flex;gap:60px"><diff-view of="now" id="b"></diff-view><diff-callouts on="b" style="width:300px"></diff-callouts></div>', {"was": day % A, "now": day % B}); titles = [c["title"] for c in p["callouts"]]
        check("a restyle is told by thing, down the page", titles[:2] == ["The whole page", "Book a wheel heading"] and {"A bowl image", "Both headings", "Under “Pick a day”", "“1 person” and “$95”", "Book it button"} <= set(titles) and len(titles) <= 10, titles); check("and no value is lost by it", d["notShown"] == [], d["notShown"])
        rows = "".join(next((c["rows"] for c in p["callouts"] if c["title"] == "Under “Pick a day”"), [])); check("what only one of several did is said of that one", "“Fri” background" in rows and "Radius18" in rows, rows)
        folder = os.path.join(work, "by-thing"); made = json.loads(subprocess.run(["sh", os.path.join(ROOT, "skills/diff-anything/scripts/compare.sh"), os.path.join(folder, "was.html"), os.path.join(folder, "now.html"), "--width", "300", "--theme", "none", "--json"], capture_output=True, text=True).stdout); check("the before and after does the same by itself", made["drawn"] <= 10 and len(made["notes"]) > 12, (made["drawn"], len(made["notes"])))
    if case("linked"):
        folder = os.path.join(work, "linked"); os.makedirs(os.path.join(folder, "css/more")); os.makedirs(os.path.join(folder, "img")); dot = bytes.fromhex("89504e470d0a1a0a0000000d4948445200000001000000010806000000") ; open(os.path.join(folder, "img/a b.png"), "wb").write(dot); open(os.path.join(folder, "secret.txt"), "w").write("not for show")
        open(os.path.join(folder, "css/site.css"), "w").write("@import 'more/base.css';@import url(\"more/print.css\") print;.a{background:url(../img/a%20b.png)}.b{background:url(https://example.com/x.png)}.c{background:url('../secret.txt')}"); open(os.path.join(folder, "css/more/base.css"), "w").write("body{color:#123456}"); open(os.path.join(folder, "css/more/print.css"), "w").write("p{color:red}")
        page = "<!doctype html><link rel='stylesheet' href=\"css/site.css?v=2\"><link rel=\"stylesheet\" href=\"https://example.com/w.css\"><link rel=\"icon\" href=\"img/a b.png\"><p class=\"a\">It's 'here'</p><img alt=\"x\" src='img/a b.png'><img src=\"gone.png\">\n"; open(os.path.join(folder, "p.html"), "w").write(page)
        made = subprocess.run(["sh", os.path.join(ROOT, "skills/diff-anything/scripts/inline.sh"), os.path.join(folder, "p.html")], capture_output=True, text=True); out = made.stdout
        check("linked styles, what they import, and pictures are put in", "body{color:#123456}" in out and "@media print {p{color:red}}" in out and out.count("data:image/png;base64,iVBOR") == 2, out); check("the web is left alone, and so is the text", 'href="https://example.com/w.css"' in out and "url(https://example.com/x.png)" in out and "It's 'here'" in out and out.endswith("\n"), out); check("only what a page shows is put in", "not for show" not in out and "bm90IGZvciBzaG93" not in out, out); check("a file that is not there is said", "Not found, so not shown: gone.png" in made.stderr and 'src="gone.png"' in out, made.stderr)
        stub = os.path.join(folder, "bin"); os.makedirs(stub); open(os.path.join(stub, "awk"), "w").write("#!/bin/sh\nexit 2\n"); os.chmod(os.path.join(stub, "awk"), 0o755); broken = subprocess.run(["sh", os.path.join(ROOT, "skills/diff-anything/scripts/inline.sh"), os.path.join(folder, "p.html")], capture_output=True, text=True, env=dict(os.environ, PATH=stub + ":" + os.environ["PATH"])); check("where it can't be done, the page comes through as it was, and that is said", broken.stdout == page and "could not be put in" in broken.stderr and broken.returncode == 0, broken.stderr)
        plain = "<p>Nothing linked \\ here</p>"; open(os.path.join(folder, "q.html"), "w").write(plain); check("a page that links to nothing comes through to the byte", subprocess.run(["sh", os.path.join(ROOT, "skills/diff-anything/scripts/inline.sh"), os.path.join(folder, "q.html")], capture_output=True, text=True).stdout == plain, "")
    if case("closeup only"):
        d, p = draw(work, "closeup only", PAIR % (COLUMN % (300, '<diff-callout on="b" about="button" show="none" closeup>The button.</diff-callout>'))); check("a callout with no values can still have its close-up", not d.get("error") and d["problems"] == [] and len(p["windows"]) == 1 and p["callouts"][0]["rows"] == [], (d.get("error"), d.get("problems"), p.get("windows"), p.get("callouts")))
    if case("mistakes"):
        for what, page, says in [("a version that is not there", '<diff-view of="nwo"></diff-view>', "The versions are was, now"), ("a selector that matches nothing", '<diff-view of="now" id="b"></diff-view><diff-callout on="b" about=".nope">Hi</diff-callout>', "matches nothing"), ("a view that is not there", '<diff-callouts on="x"></diff-callouts>', "not the id of a diff-view"), ("a setting that does not exist", '<diff-view of="now" scale="2"></diff-view>', "has no setting called scale"), ("a part that does not exist", '<diff-view of="now"></diff-view><diff-arrow></diff-arrow>', "is not a part"),
                                 ("a value that did not change", '<diff-value about="h2" show="Weight"></diff-value>', "What changed: "), ("nothing changed there", '<diff-value about=".hint"></diff-value>', "did not change"), ("a mark that does not exist", '<diff-view of="now" marks="arrows"></diff-view>', "The marks are"), ("a selector that is not CSS", '<diff-view of="now" crop="..x"></diff-view>', "not a CSS selector")]:
            d, p = draw(work, what, page); check("says what is wrong: " + what, says in d.get("error", ""), d.get("error") or "no error")
        d, p = draw(work, "two at once", '<diff-view of="nwo"></diff-view><diff-callouts on="x"></diff-callouts>'); check("says everything that is wrong at once", d.get("error", "").count("\n") >= 1, d.get("error"))
        d, p = draw(work, "missing file", "", None); folder = os.path.join(work, "missing-file"); os.remove(os.path.join(folder, "now.html")); made = subprocess.run(["sh", SCRIPT, os.path.join(folder, "page.html"), "--theme", "none"], capture_output=True, text=True); check("says which file is missing", made.returncode and "No such file: now.html" in made.stderr, made.stderr)
        d, p = draw(work, "overlap", '<div style="position:relative;padding:20px"><diff-view of="now" id="b"></diff-view><diff-callout on="b" about="button" style="position:absolute;left:60px;top:60px;width:150px"></diff-callout></div>'); check("says when a callout lies over a view", any("lies over" in x or "runs into" in x for x in d["problems"]), d["problems"])
    return results


def main():
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""; work = tempfile.mkdtemp(prefix="diff-anything-page-"); results = cases(work, only); shutil.rmtree(work, ignore_errors=True)
    for name, ok, why in results: print(("  ok    " if ok else "  MISS  ") + name + ("" if ok else ": " + str(why)[:900]))
    held = sum(ok for _, ok, _ in results); print(f"{held} of {len(results)}"); sys.exit(0 if held == len(results) else 1)


if __name__ == "__main__": main()
