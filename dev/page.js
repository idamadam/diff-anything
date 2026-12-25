// The parts of a diff as tags, for a page somebody else lays out. dev/build-template.mjs puts the look, the engine
// and the shared parts in and writes ../skills/diff-anything/kit.js.
(function () {
  if (!globalThis.DiffAnything) return;
  const look = document.createElement("style"); look.textContent = "/*DIFF-ANYTHING-CSS*/"; document.head.prepend(look);
  const start = async () => {
  // The parts' own measures: how far under a callout's top its line meets it, the room between two callouts, how far
  // a line keeps from words, and the size of a close-up.
  const PAD = 32, LEVEL = 9.5, SPACE = 16, CLEAR = 5, WINDOW = 160, PANE = 80;
/*DIFF-ANYTHING-PARTS*/
/*DIFF-ANYTHING-EFFECTS*/
/*DIFF-ANYTHING-DRESS*/
  const settings = { margin: 268, gap: 20 };
  // The pair a close-up is being made for: the shared parts read it from here.
  let board = null;
  const root = document.documentElement, SVG = "http://www.w3.org/2000/svg";
  const element = (tag, className, text) => { const node = document.createElement(tag); if (className) node.className = className; if (text !== undefined) node.textContent = text; return node; };
  const make = (name, set = {}) => { const node = document.createElementNS(SVG, name); for (const [key, value] of Object.entries(set)) node.setAttribute(key, value); return node; };
  const all = (selector, inside = document) => [...inside.querySelectorAll(selector)];
  // Everything wrong is said at once, by the tag it is wrong on, so it can be put right in one go.
  const wrong = [], problems = [], claimed = [], broke = [];
  const tagOf = (node) => "<" + node.tagName.toLowerCase() + [...node.attributes].filter(({ name }) => name !== "style").map(({ name, value }) => " " + name + (value ? '="' + value + '"' : "")).join("") + ">";
  const fail = (node, why) => { wrong.push(tagOf(node) + " " + why); return null; };
  const ALLOWED = {
    "diff-version": ["id", "src", "from", "width", "height", "changes"], "diff-view": ["id", "of", "against", "marks", "crop", "pad", "alone", "width", "height", "frame"],
    "diff-callouts": ["on", "show", "only", "except", "component", "closeups", "codes"], "diff-callout": ["on", "about", "was", "name", "show", "closeup", "codes"],
    "diff-closeup": ["of", "against", "about", "show", "width"], "diff-value": ["of", "against", "about", "show", "from", "to", "codes"],
  };
  const plainAttribute = (name) => /^(class|style|id|title|lang|dir|role|hidden)$|^(data|aria)-/.test(name);
  for (const [tag, allowed] of Object.entries(ALLOWED)) for (const node of all(tag)) for (const { name } of node.attributes) if (!allowed.includes(name) && !plainAttribute(name)) fail(node, "has no setting called " + name + ". It takes " + allowed.join(", ") + ".");
  for (const node of all("*")) if (/^DIFF-/.test(node.tagName) && !ALLOWED[node.tagName.toLowerCase()]) fail(node, "is not a part. The parts are " + Object.keys(ALLOWED).join(", ") + ".");

  // ---- versions: the thing at a moment. Each comes from another: the one named in `from`, else the first.
  const back = String.fromCharCode(92), versions = new Map(), numberOf = (node, name) => { const given = node.getAttribute(name); if (given === null) return null; const value = Number(given); if (!(value > 0)) fail(node, name + " must be a number of pixels."); return value > 0 ? value : null; };
  for (const node of all("diff-version")) {
    const slot = node.querySelector("script:not([data-changes])"), html = slot ? slot.textContent.replace(new RegExp("<" + back + back + "/(script)", "gi"), "</$1").trim() : node.innerHTML.trim();
    if (!node.id) { fail(node, "needs an id."); continue; } if (versions.has(node.id)) { fail(node, "has the same id as another version."); continue; }
    if (!html) { fail(node, "is empty. " + (node.hasAttribute("src") ? "scripts/page.sh puts the file in it: open the page that writes, not this one." : "Put the HTML in a <script type=\"text/plain\"> inside it, or name a file in src.")); continue; }
    versions.set(node.id, { id: node.id, node, html: html + "<style>html{scrollbar-width:none;scroll-behavior:auto!important}</style>", from: node.getAttribute("from"), width: numberOf(node, "width") || 640, height: numberOf(node, "height") });
  }
  // A version can be a picture of anything, with a list of what changed on it that somebody else worked out.
  for (const version of versions.values()) {
    const picture = /^<img src="([^"]+)"[^>]*>/.exec(version.html); if (!picture) continue;
    const image = new Image(); if (!(await new Promise((done) => { image.onload = () => done(true); image.onerror = () => done(false); image.src = picture[1]; }))) { fail(version.node, "is a picture that could not be opened."); continue; }
    if (!version.node.hasAttribute("width")) version.width = image.naturalWidth; version.picture = { src: picture[1], wide: image.naturalWidth, high: image.naturalHeight, scale: version.width / image.naturalWidth, height: image.naturalHeight * version.width / image.naturalWidth }; version.html += "<style>html,body{margin:0;position:relative}body>img:first-child{display:block;width:100%}.given{position:absolute;pointer-events:none}</style>";
  }
  // The kind of a change is worked out from its places, so there is no word to guess. A word that is given anyway is
  // taken for what it means.
  const KINDS = { changed: "changed", new: "new|added|add|inserted|created|appeared", gone: "gone|removed|remove|deleted|missing|disappeared", moved: "moved|move|shifted|repositioned" }, kindOf = (word) => { const said = String(word).trim().toLowerCase(); return Object.keys(KINDS).find((kind) => kind === said || KINDS[kind].split("|").includes(said)) || (/^(re-?colou?red|re-?sized|re-?worded|re-?placed|edited|modified|updated|altered|change)$/.test(said) ? "changed" : null); };
  const LEADS = { changed: "Changed", new: "New", gone: "Gone", moved: "Moved" }, FIELDS = ["name", "whereBefore", "whereAfter", "measurements", "comment", "kind", "hint", "round", "marks"], givenBy = [], foundHere = new Set();
  // How each is marked, in the picture's own pixels. read-pictures.sh works these out: the same few marks HTML gets.
  const marksIn = (change, was, now, bad) => {
    if (!change.marks) return null; const read = (side, of) => (Array.isArray(change.marks[side]) ? change.marks[side] : []).map((mark) => {
      const edges = ["left", "top", "width", "height"]; if (!mark || !["words", "thing", "space", "was"].includes(mark.as) || !edges.every((edge) => Number.isFinite(mark[edge]))) return bad(" has a mark that can't be drawn. read-pictures.sh writes `marks`: leave them as they are, or take them out."), null;
      const scale = of.picture.scale; return { as: mark.as, at: edges.map((edge) => mark[edge] * scale), round: (Number(mark.round) || 0) * scale, says: mark.says ? String(mark.says) : "", from: Array.isArray(mark.from) ? mark.from.map((value) => Number(value) * was.picture.scale) : null };
    }).filter(Boolean); return { before: read("before", was), after: read("after", now) };
  };
  // The first picture of a page to start from is drawn before anybody has named anything: the hints stand in.
  const settingsNode = document.getElementById("diff-anything-settings"), starting = Boolean(settingsNode && JSON.parse(settingsNode.textContent).start);
  const EXAMPLE = '{ "name": "The arm", "whereBefore": { "left": 40, "top": 60, "width": 80, "height": 20 }, "whereAfter": { "left": 40, "top": 60, "width": 80, "height": 30 }, "measurements": { "Thickness": { "from": "6 mm", "to": "9 mm" } } }';
  for (const version of versions.values()) {
    if (!version.node.hasAttribute("changes")) continue; const slot = version.node.querySelector("script[data-changes]"), bad = (why) => fail(version.node, why);
    if (!slot) { bad("names a file of changes that is not in the page. scripts/page.sh puts it there: open the page that writes, not this one."); continue; }
    let list; try { list = JSON.parse(slot.textContent); } catch (error) { bad("has changes that are not JSON: " + error.message); continue; }
    const was = versions.get(version.from || [...versions.keys()][0]);
    if (!was || was === version) { bad("has changes, but nothing they are from. They go on the later version."); continue; }
    if (!version.picture || !was.picture) { bad("has changes from a file, which is for pictures. For HTML leave `changes` out: the page measures it."); continue; }
    if (!list || !Array.isArray(list.changes)) { bad("needs a file like this: { \"measuredBy\": \"compare.py\", \"changes\": [" + EXAMPLE + "] }"); continue; }
    if (!String(list.measuredBy || "").trim()) bad("does not say what measured the changes. Add `measuredBy`: the name of the script, or “by eye”.");
    version.given = list.changes.map((change, index) => {
      const which = "change " + (index + 1) + (change && change.name ? " (" + change.name + ")" : ""); if (!change || typeof change !== "object") return bad(which + " is not an object. One looks like this: " + EXAMPLE);
      for (const field of Object.keys(change)) if (!FIELDS.includes(field)) bad(which + " has no setting called " + field + ". It takes " + FIELDS.slice(0, 6).join(", ") + ".");
      // A name comes from looking. Nobody should have to read "something changed".
      if (starting && !String(change.name || "").trim()) change.name = String(change.hint || "changed").replace(/^./, (letter) => letter.toUpperCase());
      if (!String(change.name || "").trim()) bad(which + " has no name." + (change.hint ? " It is “" + change.hint + "”." : "") + " Look at the picture and say what it is, or where it is if you can't tell.");
      const place = (field, of) => {
        const at = change[field]; if (at === undefined || at === null) return null; const edges = ["left", "top", "width", "height"];
        if (Array.isArray(at) || typeof at !== "object" || !edges.every((edge) => Number.isFinite(at[edge]))) return bad(which + " needs numbers for left, top, width and height in " + field + ", in the picture's own pixels.");
        const [w, h] = [of.picture.wide, of.picture.high]; if (at.width <= 0 || at.height <= 0 || at.left + at.width <= 0 || at.top + at.height <= 0 || at.left >= w || at.top >= h || at.width > w + 1 || at.height > h + 1) return bad(which + " is outside its picture: " + field + " is " + edges.map((edge) => edge + " " + at[edge]).join(", ") + ", and " + of.id + " is " + w + " by " + h + " pixels.");
        return edges.map((edge) => at[edge] * of.picture.scale);
      };
      const then = place("whereBefore", was), now = place("whereAfter", version); if (!then && !now) { if (!change.whereBefore && !change.whereAfter) bad(which + " needs a place: whereBefore, whereAfter or both."); return null; }
      const kind = change.kind === undefined ? (!now ? "gone" : !then ? "new" : Math.abs(then[0] - now[0]) + Math.abs(then[1] - now[1]) > 2 ? "moved" : "changed") : kindOf(change.kind); if (!kind) bad(which + " is of kind “" + change.kind + "”. It can be changed, new, gone or moved, and it can be left out.");
      const text = (value) => String(value).trim(), details = Object.entries(change.measurements || {}).map(([property, value]) => {
        if (value && typeof value === "object") { const from = value.from === undefined ? value.before : value.from, to = value.to === undefined ? value.after : value.to; if (from === undefined || to === undefined) return bad(which + " needs `from` and `to` for " + property + ", or one value."); return { property, before: text(from), after: text(to), ...([from, to].every((one) => /^#[0-9a-f]{3,8}$/i.test(text(one))) ? { color: true } : {}) }; }
        return { property: property + " " + text(value) };
      }).filter(Boolean);
      return { n: index + 1, kind, name: String(change.name || ""), comment: change.comment ? String(change.comment) : details.length || (change.whereBefore && change.whereAfter && !change.marks) ? "" : kind === "new" ? "Added" : kind === "gone" ? "Removed" : "", round: (Number(change.round) || 0) * version.picture.scale, marks: marksIn(change, was, version, (why) => bad(which + why)), then: then || now, now: now || then, details };
    }).filter(Boolean);
    givenBy.push({ version: version.id, measuredBy: String(list.measuredBy || "") }); if (version.given.every((change) => change.marks) || /^Diff Anything, from the pictures$/.test(String(list.measuredBy || "").trim())) foundHere.add(version.id);
    for (const [one, key] of [[was, "then"], [version, "now"]]) one.html += version.given.map((change) => { const [x, y, w, h] = change[key]; return '<i class="given" id="change-' + version.id + "-" + change.n + '" data-name="' + change.name.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;") + '" style="left:' + x + "px;top:" + y + "px;width:" + w + "px;height:" + h + 'px"></i>'; }).join("");
  }
  const ids = [...versions.keys()], listed = () => (ids.length ? "The versions are " + ids.join(", ") + "." : "The page has no versions.");
  for (const version of versions.values()) if (version.from && !versions.has(version.from)) fail(version.node, "comes from a version that is not here. " + listed());
  const comesFrom = (id) => { const version = versions.get(id); return version.from || (id === ids[0] ? null : ids[0]); };
  // What a version is compared with when nobody says: what it came from. For the first, the only one that came from it.
  const partner = (id) => { const after = ids.filter((other) => comesFrom(other) === id); return after.length === 1 && !versions.get(id).from ? after[0] : comesFrom(id); };
  const pairOf = (node) => {
    let of = node.getAttribute("of");
    if (!of) { const near = node.closest("diff-callouts, diff-callout"), on = near && (near.getAttribute("on") || (near.parentElement.closest("diff-callouts") || near).getAttribute("on")), view = on && document.getElementById(on); of = view ? view.getAttribute("of") : ids.length === 2 ? ids[1] : null; }
    if (!of) return fail(node, "needs `of`, the version it is about. " + listed());
    if (!versions.has(of)) return fail(node, "is of a version that is not here. " + listed());
    const given = node.getAttribute("against"), against = given === "none" ? null : given || partner(of);
    if (against && !versions.has(against)) return fail(node, "is against a version that is not here. " + listed());
    if (against === of) return fail(node, "compares a version with itself.");
    // The earlier one is the before: what the other came from, else the one written first.
    const older = !against ? null : comesFrom(of) === against ? against : comesFrom(against) === of ? of : ids.indexOf(of) < ids.indexOf(against) ? of : against;
    return { of, against, before: older, after: older === of ? against : of };
  };

  // ---- the renderings
  const bench = element("div"); bench.style.cssText = "position:absolute;left:0;top:0;width:0;height:0;overflow:hidden;visibility:hidden"; bench.setAttribute("aria-hidden", "true"); document.body.append(bench);
  const pathTo = (node) => { const steps = []; for (let up = node; up && up !== up.ownerDocument.body; up = up.parentElement) steps.unshift([...up.parentElement.children].indexOf(up)); return steps; };
  const heightOf = (frame) => {
    const view = frame.contentWindow, inner = view.document, style = view.getComputedStyle(inner.body), end = inner.body.getBoundingClientRect().bottom + (parseFloat(style.marginBottom) || 0);
    if (/hidden|clip/.test(style.overflowY) && style.height !== "auto" && end < frame.offsetHeight) return Math.ceil(end);
    let low = 0; for (const node of all("*", inner.body)) { const box = node.getBoundingClientRect(); if (box.width <= 0 || box.height <= 0 || view.getComputedStyle(node).position === "fixed") continue; let bottom = box.bottom; for (let up = node.parentElement; up && up !== inner.body; up = up.parentElement) if (/hidden|clip|auto|scroll/.test(view.getComputedStyle(up).overflowY)) bottom = Math.min(bottom, up.getBoundingClientRect().bottom); low = Math.max(low, bottom); }
    return Math.ceil(Math.max(20, end < frame.offsetHeight - 1 || end <= low + 60 ? Math.max(end, low) : low + 24));
  };
  const load = async (frame, html) => {
    const ready = new Promise((done) => { const loaded = () => { if (frame.contentWindow.location.href !== "about:srcdoc") return; frame.removeEventListener("load", loaded); done(); }; frame.addEventListener("load", loaded); });
    frame.srcdoc = html; await ready; await DiffAnything.settle(frame.contentWindow);
  };
  const open = async (id, into, alone) => {
    const version = versions.get(id), frame = element("iframe"); frame.tabIndex = -1; frame.title = id; frame.style.border = "0"; frame.style.width = version.width + "px"; frame.style.height = (version.height || 640) + "px"; into.append(frame);
    let html = version.html; await load(frame, html);
    if (alone) {
      const node = frame.contentWindow.document.querySelector(alone);
      if (node) {
        const at = "body" + pathTo(node).map((index) => ">:nth-child(" + (index + 1) + ")").join(""), ground = "rgb(" + (groundOf(node.parentElement) || [255, 255, 255]).slice(0, 3).join(",") + ")";
        html += "<style>html,body{background:" + ground + "!important}body *{visibility:hidden!important}" + at + "," + at + " *{visibility:visible!important}</style>"; await load(frame, html);
      }
    }
    const wide = frame.contentWindow.document.documentElement.scrollWidth; if (wide > version.width + 1) problems.push("Version " + id + " is " + wide + " wide and is shown at " + version.width + ", so its right side is cut off.");
    frame.fullHeight = heightOf(frame); if (!version.height) { frame.style.height = frame.fullHeight + "px"; await DiffAnything.settle(frame.contentWindow); }
    if (!alone) version.size = { width: version.width, height: Math.min(frame.fullHeight, frame.offsetHeight) };
    return { frame, html };
  };
  const compare = async ({ before, after }, own, side, alone) => {
    const opened = { before: side === "before" ? own : await open(before, bench, alone), after: side === "after" ? own : await open(after, bench, alone) }, frames = { before: opened.before.frame, after: opened.after.frame };
    const [b, a] = [frames.before.contentWindow, frames.after.contentWindow], recorded = { before: DiffAnything.record(b), after: DiffAnything.record(a) };
    const given = versions.get(after).given; if (given && comesFrom(after) === before) {
      const find = (frame, n) => frame.contentWindow.document.getElementById("change-" + after + "-" + n), changes = given.map((change) => {
        const own = "given" + change.n; recorded.before.elements.set(own, find(frames.before, change.n)); recorded.after.elements.set(own, find(frames.after, change.n));
        return { n: change.n, kind: "given", what: change.kind, label: change.name, details: change.details, beforeId: own, afterId: own, before: { name: change.name }, after: { name: change.name }, unmarked: true };
      });
      const notes = given.map((change) => ({ kind: "changed", title: change.name, rows: change.details.map((detail) => ({ ...detail })), changes: [change.n], say: change.comment, calm: { lead: LEADS[change.kind], where: change.name, phrases: change.details.map((detail) => detail.property) } })), result = { total: changes.length, consequences: 0, changes, notes };
      return { before, after, side, frames, recorded, result, changes, given: true, renderings: { before: opened.before.html, after: opened.after.html }, windows: [], byNumber: new Map(changes.map((change) => [change.n, change])) };
    }
    const result = DiffAnything.diff(recorded.before, recorded.after, { width: a.innerWidth, height: a.innerHeight });
    const both = { before: new Set(), after: new Set() }; try { for (const [was, now] of pairUp({ frames, recorded })) if (was.outerHTML === now.outerHTML) { both.before.add(was); both.after.add(now); } } catch (error) {}
    const same = new Set(result.changes.filter((change) => (change.kind === "removed" && both.before.has(recorded.before.elements.get(change.beforeId))) || (change.kind === "added" && both.after.has(recorded.after.elements.get(change.afterId)))).map((change) => change.n));
    if (same.size) { result.changes = result.changes.filter((change) => !same.has(change.n)); result.notes = result.notes.map((note) => ({ ...note, changes: note.changes.filter((n) => !same.has(n)) })).filter((note) => note.changes.length); result.total = result.changes.filter((change) => !change.consequence).length; }
    calm(result, recorded);
    for (const note of result.notes) if (note.calm && note.calm.lead === "Reworded") note.reworded = true;
    // A value shared by many is a note called after the property, with none on its row.
    for (const note of result.notes) note.rows.filter((row) => !row.text).forEach((row, at) => { if (!row.property) row.property = (note.calm && note.calm.phrases[at]) || note.title; });
    quietWhole(result, recorded, frames);
    // On its own a thing is called by its own words, not by those of the row it was taken from.
    if (alone) { const now = a.document.querySelector(alone), own = now && now.textContent.trim().replace(/\s+/g, " "); if (own && own.length < 32) for (const note of result.notes) if (note.calm && note.changes.length === 1 && recorded.after.elements.get((result.changes.find((change) => change.n === note.changes[0]) || {}).afterId) === now) note.calm.where = own + (/^BUTTON$/.test(now.tagName) || /(^|[-_ ])(btn|button)/i.test(now.className) ? " button" : ""); }
    for (const change of result.changes) change.unmarked = true;
    return { before, after, side, frames, recorded, result, changes: result.changes, renderings: { before: opened.before.html, after: opened.after.html }, windows: [], byNumber: new Map(result.changes.map((change) => [change.n, change])) };
  };
  const drawWords = (pair, side, scale) => {
    const other = side === "before" ? "after" : "before";
    DiffAnything.draw(pair.frames[side].contentWindow, pair.result, side, pair.recorded[side], pair.recorded[other], { tags: false, outlines: false, scale, words: "whole" });
    const quiet = pair.frames[side].contentWindow.document.createElement("style"); quiet.textContent = "#critter-change-islands .critter-wash { border-color: transparent !important; background: none !important; }"; pair.frames[side].contentWindow.document.head.append(quiet);
  };
  // The comparison behind a close-up or a value, made once for each two versions and drawn on, so its words are marked.
  const pairs = new Map(), known = (which) => { const key = which.before + " " + which.after; if (!pairs.has(key)) pairs.set(key, compare(which).then((pair) => { if (!pair.given) { drawWords(pair, "before", 1); drawWords(pair, "after", 1); } return pair; })); return pairs.get(key); };

  // ---- what has been said, so that what has not can be listed. By change and property.
  const said = new Map(), tidy = (name) => String(name || "").toLowerCase().replace(/colour/g, "color"), keyOf = (pair) => pair.before + " " + pair.after;
  const tell = (pair, n, property) => { const key = keyOf(pair); if (!said.has(key)) said.set(key, new Set()); said.get(key).add(n + "|" + (property === true ? "*" : tidy(property))); };
  const told = (pair, n, property) => { const set = said.get(keyOf(pair)); return Boolean(set) && (set.has(n + "|*") || set.has(n + "|" + tidy(property))); };
  const seenPairs = new Map(), meetPair = (pair) => { if (!seenPairs.has(keyOf(pair))) seenPairs.set(keyOf(pair), pair); };
  const nodeOf = (pair, change, side) => pair.recorded[side].elements.get(side === "before" ? change.beforeId : change.afterId);
  const query = (tag, where, selector) => { const given = where.querySelector(".given") ? all(".given", where) : [], names = selector.split(/\s*,\s*/), named = given.filter((node) => node.dataset.name === selector || names.includes(node.dataset.name)); if (named.length) return named; try { return all(selector, where); } catch (error) { fail(tag, "“" + selector + "” is not a CSS selector."); return null; } };
  // The changes on what a selector picks out, on either side.
  const changesOn = (pair, tag, about) => {
    const [now, was] = ["after", "before"].map((side) => query(tag, pair.frames[side].contentWindow.document, about)); if (!now) return null;
    if (!now.length && !was.length) return fail(tag, "matches nothing in " + pair.after + " or " + pair.before + ".");
    return pair.changes.filter((change) => !change.consequence && (now.includes(nodeOf(pair, change, "after")) || was.includes(nodeOf(pair, change, "before"))));
  };
  const wanted = (show) => (show === null || show === undefined ? null : show.split(",").map((name) => tidy(name.trim())).filter(Boolean));

  // Two texts as one: what stayed, struck what went, underlined what came. Long ones keep a few words either side.
  const runsOf = DiffAnything.wordRuns;
  const inWords = (from, to) => {
    const runs = runsOf(from, to), node = element("span", "words");
    runs.forEach(({ kind, words }, at) => {
      if (at) node.append(" ");
      if (kind !== "same") { node.append(element(kind, "", words.join(" "))); return; }
      const [first, last] = [at === 0, at === runs.length - 1], keep = first || last ? 4 : 8;
      node.append(words.length <= keep + 1 ? words.join(" ") : first ? "…" + words.slice(-4).join(" ") : last ? words.slice(0, 4).join(" ") + "…" : words.slice(0, 4).join(" ") + " … " + words.slice(-4).join(" "));
    });
    return node;
  };
  const wordsOf = (pair, change) => { const [was, now] = ["before", "after"].map((side) => nodeOf(pair, change, side)); return inWords(was ? was.textContent : "", now ? now.textContent : ""); };

  // Old and new on one copy of the thing: what went is struck where it was, and what came stands right after it. For
  // somebody who has the old one in front of them. The words are put in the page itself, so it makes room for them.
  const weave = (pair, pen) => {
    const inner = pair.frames.after.contentWindow.document, view = inner.defaultView, css = inner.createElement("style"), [gone, came] = ["--removed", "--added"].map((name) => getComputedStyle(pair.frames.after).getPropertyValue(name).trim());
    css.textContent = ["was", "now"].map((kind) => { const tone = kind === "was" ? gone : came, line = kind === "was" ? "line-through" : "underline"; return "[data-diff-word=" + kind + "]{all:unset;padding:.02em .14em!important;border-radius:.16em!important;color:color-mix(in srgb," + tone + " 84%,#000)!important;background:color-mix(in srgb," + tone + " 15%,transparent)!important;text-decoration:" + line + " max(1.5px,.075em) " + tone + "!important;text-underline-offset:.18em!important;-webkit-box-decoration-break:clone;box-decoration-break:clone}[data-diff-word=" + kind + "][data-dark]{color:" + (kind === "was" ? "rgba(255,255,255,.82)" : "#fff") + "!important;background:" + (kind === "was" ? "rgba(0,0,0,.16)" : "rgba(255,255,255,.2)") + "!important;text-decoration-color:currentcolor!important}"; }).join("");
    // Written on by hand, as in a family cookbook: one ink, no boxes.
    if (pen) css.textContent = "[data-diff-word]{all:unset}[data-diff-word=was]{opacity:.62;text-decoration:line-through max(1.5px,.07em) " + came + "!important}[data-diff-word=now]{color:" + came + "!important;font-weight:600!important;font-style:italic!important}[data-diff-word][data-dark]{color:#fff!important;text-decoration-color:currentcolor!important}";
    inner.head.append(css);
    const flat = (text) => text.replace(/\s+/g, " ").trim(), done = new Set(), ground = (node) => { const own = groundOf(node); return own && light(own) <= 0.5; };
    const word = (kind, text, dark) => { const node = inner.createElement("span"); node.dataset.diffWord = kind; if (dark) node.dataset.dark = ""; node.textContent = text; return node; };
    const swap = (node, from) => { const dark = ground(node.parentElement), to = node.data, parts = []; runsOf(from, to).forEach(({ kind, words }, at) => { if (at) parts.push(" "); parts.push(kind === "same" ? words.join(" ") : word(kind === "del" ? "was" : "now", words.join(" "), dark)); }); node.replaceWith(/^\s/.test(to) ? " " : "", ...parts, /\s$/.test(to) ? " " : ""); };
    const parts = (node) => [...node.childNodes].filter((child) => child.nodeType === 1 ? !/^(STYLE|SCRIPT)$/i.test(child.tagName) : child.nodeType === 3 && child.data.trim());
    const all = (node, kind) => { const walker = inner.createTreeWalker(node, 4), texts = []; for (let at = walker.nextNode(); at; at = walker.nextNode()) if (at.data.trim() && !at.parentElement.closest("style, script, [data-diff-word]")) texts.push(at); for (const at of texts) at.replaceWith(word(kind, flat(at.data), ground(at.parentElement))); };
    const into = (was, now) => {
      if (done.has(now) || flat(was.textContent) === flat(now.textContent)) return; done.add(now); const [a, b] = [parts(was), parts(now)];
      if (a.length === b.length && a.every((one, at) => one.nodeType === b[at].nodeType)) { a.forEach((one, at) => { if (one.nodeType === 1) into(one, b[at]); else if (flat(one.data) !== flat(b[at].data)) swap(b[at], one.data); }); return; }
      // Built another way: the old words whole, then the new.
      const old = flat(was.textContent); all(now, "now"); if (old) now.prepend(word("was", old, ground(now)), " ");
    };
    const spill = (node) => Math.max(node.scrollWidth - node.clientWidth, node.scrollHeight - node.clientHeight), twin = new Map(pairUp(pair)), told = [], sized = new Map();
    for (const change of pair.changes) { const now = nodeOf(pair, change, "after"); if (now && change.details.some((detail) => detail.property === "Text")) sized.set(now, { wide: now.offsetWidth, tall: now.offsetHeight, over: spill(now) }); }
    for (const change of pair.changes) {
      const [was, now] = ["before", "after"].map((side) => nodeOf(pair, change, side));
      if (was && now && change.details.some((detail) => detail.property === "Text")) { into(was, now); told.push([change.n, "Text", now]); }
      else if (now && !was && change.kind === "added") { if (![...done].some((one) => one !== now && one.contains(now))) all(now, "now"); done.add(now); told.push([change.n, true, now]); }
    }
    // What is gone goes back where it was, struck.
    // The words right beside it that have no tag of their own, as in "Seeded rye" and then a label.
    const loose = (node, way) => { let text = ""; for (let near = node[way]; near && near.nodeType !== 1; near = near[way]) if (near.nodeType === 3) text = way === "previousSibling" ? near.data + text : text + near.data; return flat(text); };
    const putBack = (was, copy, prev, home) => {
      const gap = (way, end) => { const near = was[way]; return near && near.nodeType === 3 && end.test(near.data) && near.data.trim() ? " " : ""; }, put = (at, how) => at[how](...(how === "prepend" ? [copy, gap("nextSibling", /^\s/)] : [gap("previousSibling", /\s$/), copy]).filter(Boolean));
      const before = twin.get(prev), said = loose(was, "previousSibling"), plain = () => (before ? before.after(copy) : put(home, "prepend")); if (!said || !home || (before && before.parentElement !== home)) { plain(); return; }
      const run = []; for (let near = before ? before.nextSibling : home.firstChild; near && (near.nodeType !== 1 || near.dataset.diffWord !== undefined); near = near.nextSibling) if (near.textContent.trim()) run.push(near); if (!run.length) { plain(); return; }
      // Words on both sides of it: between the two, where they can still be told apart.
      const [first] = run, lead = first.data ? first.data.length - first.data.trimStart().length : 0; if (loose(was, "nextSibling") && first.nodeType === 3 && first.data.slice(lead).startsWith(said + " ")) { first.splitText(lead + said.length); put(first, "after"); return; }
      put(run[run.length - 1], "after");
    };
    const lost = pair.changes.filter((change) => change.kind === "removed").map((change) => ({ change, was: nodeOf(pair, change, "before") })).filter(({ was }) => was);
    for (const { change, was } of lost) {
      if (lost.some((other) => other.was !== was && other.was.contains(was))) continue;
      let prev = was.previousElementSibling; while (prev && !(twin.get(prev) || prev.dataset.wovenAs)) prev = prev.previousElementSibling;
      const copy = inner.importNode(was, true); copy.removeAttribute("id"); for (const one of copy.querySelectorAll("[id]")) one.removeAttribute("id"); const home = twin.get(was.parentElement) || (was.parentElement === was.ownerDocument.body ? inner.body : null); if (!home && !(prev && twin.get(prev))) continue; putBack(was, copy, prev, home);
      all(copy, "was"); twin.set(was, copy);
    }
    for (const { change, was } of lost) { const outer = lost.find((one) => one.was.contains(was) && twin.has(one.was)); if (outer) told.push([change.n, true, twin.get(outer.was)]); }
    // A thing made to hold one number, such as a price in a circle, is let out to hold two.
    for (const [node, { wide, tall, over }] of sized) { if (!node.isConnected || spill(node) <= Math.max(over, 0) + 3 || view.getComputedStyle(node).display === "inline") continue; const round = /%/.test(view.getComputedStyle(node).borderTopLeftRadius); Object.assign(node.style, { boxSizing: "border-box", width: "max-content", minWidth: wide + "px", maxWidth: "none", whiteSpace: "nowrap", paddingInline: ".45em" }); if (round) { node.style.borderRadius = tall + "px"; continue; }
      // Where that would run out of what it is in, it takes another line instead.
      const up = node.parentElement, room = up.getBoundingClientRect(), edge = room.right - (parseFloat(view.getComputedStyle(up).paddingRight) || 0) - (parseFloat(view.getComputedStyle(up).borderRightWidth) || 0); if (node.getBoundingClientRect().right > edge + 1.5 && wide <= room.width) Object.assign(node.style, { width: wide + "px", minWidth: "", whiteSpace: "normal", paddingInline: "", height: "auto", minHeight: tall + "px", overflow: "visible", textOverflow: "clip" }); }
    // Two values where there was one can run up against the words before them, as in a row with a label and a price. The
    // old one gives way a little.
    for (const old of inner.querySelectorAll("[data-diff-word=was]")) {
      const at = old.getBoundingClientRect(), home = old.parentElement, row = home && home.parentElement; if (!row || row === inner.body || old.getClientRects().length > 1) continue; let close = false;
      const walker = inner.createTreeWalker(row, 4); for (let text = walker.nextNode(); text && !close; text = walker.nextNode()) { if (!text.data.trim() || home.contains(text) || text.parentElement.closest("style, script")) continue; const range = inner.createRange(); range.selectNodeContents(text); close = [...range.getClientRects()].some((one) => one.right <= at.left + 2 && one.right > at.left - 6 && Math.min(one.bottom, at.bottom) - Math.max(one.top, at.top) > at.height / 2); }
      if (close) old.style.fontSize = ".84em";
    }
    return told;
  };

  // ---- marks on a picture. The same few HTML gets, drawn over the dots: words that came or went, a whole thing that
  // did, space, and what is gone put back faded. None of this is reached by a version that is HTML.
  const dotsOf = (id) => {
    const { picture } = versions.get(id); if (picture.dots !== undefined) return picture.dots;
    try { const canvas = document.createElement("canvas"), image = new Image(); image.src = picture.src; canvas.width = picture.wide; canvas.height = picture.high; const pen = canvas.getContext("2d", { willReadFrequently: true }); pen.fillStyle = "#fff"; pen.fillRect(0, 0, canvas.width, canvas.height); pen.drawImage(image, 0, 0); const { data } = pen.getImageData(0, 0, canvas.width, canvas.height), { wide, high, scale } = picture; picture.dots = { at: (x, y) => { const k = (Math.max(0, Math.min(high - 1, Math.floor(y / scale))) * wide + Math.max(0, Math.min(wide - 1, Math.floor(x / scale)))) * 4; return [data[k], data[k + 1], data[k + 2]]; }, step: scale }; }
    catch { picture.dots = null; }
    return picture.dots;
  };
  // Whether what a place is on is dark, from the dots just outside it.
  const onDark = (id, [x, y, w, h], line = 0.45) => { const dots = dotsOf(id); if (!dots) return false; const seen = []; for (let step = 0; step <= 12; step += 1) seen.push(light(dots.at(x + w * step / 12, y - 2)), light(dots.at(x + w * step / 12, y + h + 2))); return seen.sort((a, b) => a - b)[13] < line; };
  const jumps = (dots, x1, y1, x2, y2) => { let count = 0, last = null; const long = Math.max(Math.abs(x2 - x1), Math.abs(y2 - y1)), steps = Math.max(1, Math.round(long / dots.step)); for (let step = 0; step <= steps; step += 1) { const dot = dots.at(x1 + (x2 - x1) * step / steps, y1 + (y2 - y1) * step / steps); if (last && Math.max(...dot.map((part, index) => Math.abs(part - last[index]))) > 26) count += 1; last = dot; } return count; };
  // `to` puts a place on the picture where it is on the layer: left, top and how much larger.
  const paintMark = (over, { pair, side, mark, to: [x, y, zoom] }) => {
    const layer = over.appendChild(make("g", { class: "mark", "data-as": mark.as }));
    const [l, t, w, h] = [(mark.at[0] - x) * zoom, (mark.at[1] - y) * zoom, mark.at[2] * zoom, mark.at[3] * zoom], went = side === "before" || mark.as === "was", dark = onDark(side === "before" ? pair.before : pair.after, mark.at), name = went ? "removed" : "added", ink = dark ? (went ? "#ffc9c9" : "#7ff0dc") : "var(--" + name + ")", tint = "color-mix(in srgb, " + ink + " " + (dark ? 24 : went ? 13 : 14) + "%, transparent)";
    if (mark.as === "space") {
      layer.append(make("rect", { x: l, y: t, width: w, height: h, fill: dark ? "#fff" : "var(--shape)", "fill-opacity": dark ? 0.32 : 0.24 }));
      if (h >= 10 && w >= mark.says.length * 7) { const words = make("text", { x: l + w / 2, y: t + h / 2, "text-anchor": "middle", "dominant-baseline": "central", fill: dark ? "#fff" : "var(--shape-ink)" }); if (h < 12) words.style.fontSize = "9px"; words.textContent = mark.says; layer.append(words); } return;
    }
    if (mark.as === "words") {
      const up = h * 0.22, down = h * 0.24, box = { x: l - 2 * zoom, y: t - up, width: w + 4 * zoom, height: h + up + down }, thick = Math.max(1, Math.min(2.5, 1.3 * zoom));
      layer.append(make("rect", { ...box, rx: 2 * zoom, fill: tint }), make("rect", { x: box.x, y: went ? t + h * 0.52 - thick / 2 : box.y + box.height - thick, width: box.width, height: thick, fill: ink })); return;
    }
    // A thing gets the shape it has, a little larger all round. Without one it gets soft corners.
    const own = mark.round > 0, out = (own ? 3 : 5) * Math.min(1.4, zoom), radius = own ? mark.round * zoom + out : Math.min(8, (h + out * 2) / 2);
    if (mark.as === "was" && mark.from) {
      const { picture, width } = versions.get(pair.before), id = "was" + (paintMark.count = (paintMark.count || 0) + 1), clip = make("clipPath", { id }); clip.append(make("rect", { x: l, y: t, width: w, height: h, rx: mark.round * zoom }));
      layer.append(clip, make("image", { href: picture.src, x: l - mark.from[0] * zoom, y: t - mark.from[1] * zoom, width: width * zoom, height: picture.height * zoom, opacity: 0.6, "clip-path": "url(#" + id + ")", preserveAspectRatio: "none" }));
    }
    layer.append(make("rect", { x: l - out, y: t - out, width: w + out * 2, height: h + out * 2, rx: radius, fill: tint }));
  };
  // What there is to draw on one side for one change. `all` is for a place no line gets to: it is marked even where only a colour changed.
  const marksFor = (pair, change, side, { words, space, all: every }) => {
    const own = change.marks ? change.marks[side] : [], drawn = own.filter((mark) => (mark.as === "space" ? space : words)); if (drawn.length || !every) return drawn;
    if (own.length) return own; if (change.kind === "new" && side === "before") return []; return [{ as: "thing", at: side === "before" ? change.then : change.now, round: change.round }];
  };
  const markPicture = (view) => {
    const { pair, side, box, scale } = view, given = versions.get(pair.after).given;
    const old = view.shell.querySelector(".marks"); if (old) old.remove(); const layer = make("svg", { class: "marks", "aria-hidden": "true" });
    for (const change of given) for (const mark of marksFor(pair, change, side, { words: view.marks.includes("words"), space: view.marks.includes("space"), all: (view.unreached || []).includes(change.n) })) { const [x, y, w, h] = mark.at; if (x < box.x + box.width && x + w > box.x && y < box.y + box.height && y + h > box.y) paintMark(layer, { pair, side, mark, to: [box.x, box.y, scale] }); }
    if (layer.childNodes.length) view.shell.append(layer);
  };

  // ---- views
  const views = [];
  // All at once: a page can hold many. They keep the order they are written in.
  const drawView = async (node) => {
    const which = pairOf(node); if (!which) return;
    const crop = node.getAttribute("crop"), alone = node.hasAttribute("alone") ? crop : null; if (node.hasAttribute("alone") && !/[a-z.#\[*]/i.test(crop || "")) { fail(node, "needs `crop` with a selector to say what is shown alone."); return; }
    const marks = (node.getAttribute("marks") || "words").split(",").map((name) => name.trim()); for (const mark of marks) if (!["words", "together", "pen", "space", "none"].includes(mark)) fail(node, "has no mark called " + mark + ". The marks are words, together, pen, space and none.");
    const shell = element("div", "shell"); node.append(shell);
    const own = await open(which.of, shell, alone), frame = own.frame, side = which.of === which.before ? "before" : "after";
    const pair = which.against ? await compare(which, own, side, alone) : null; if (pair) meetPair(pair);
    if (marks.includes("pen") && !marks.includes("together")) marks.push("together"); const together = marks.includes("together"); if (together && (!pair || side === "before")) { fail(node, "shows old and new together, so it has to be of the later version, with an earlier one to compare it with."); return; }
    if (together && pair.given) { fail(node, "is a picture, and words can't be put into one. Use `box` to show the spot, and callouts for what it was."); return; }
    let woven = []; if (together) { woven = weave(pair, marks.includes("pen")); frame.style.height = "10px"; frame.fullHeight = heightOf(frame); frame.style.height = (versions.get(which.of).height || frame.fullHeight) + "px"; await DiffAnything.settle(frame.contentWindow); if (!marks.includes("words")) marks.push("words"); }
    // A part of it: the same size of window on both sides, so the two can be compared, round where the thing is on each.
    const inner = frame.contentWindow.document, frameWidth = frame.offsetWidth, full = Math.min(frame.fullHeight, frame.offsetHeight); let box = { x: 0, y: 0, width: frameWidth, height: full }, scale = (numberOf(node, "width") || frameWidth) / frameWidth;
    // An area as four numbers, in the picture's own pixels, or the page's.
    const area = crop && /^\s*-?[\d.]+(\s*,\s*-?[\d.]+){3}\s*$/.test(crop) ? crop.split(",").map(Number) : null;
    if (area) {
      const { picture } = versions.get(which.of), [x, y, w, h] = area.map((value) => value * (picture ? picture.scale : 1)), pad = Number(node.getAttribute("pad")) || 0;
      if (!(w > 0 && h > 0) || x >= frameWidth || y >= full || x + w <= 0 || y + h <= 0) { fail(node, "crops to an area that is not on " + which.of + ". It is left, top, width, height, and " + which.of + " is " + (picture ? picture.wide + " by " + picture.high : frameWidth + " by " + full) + "."); return; }
      const [l, t] = [Math.max(0, x - pad), Math.max(0, y - pad)]; box = { x: l, y: t, width: Math.min(frameWidth, x + w + pad) - l, height: Math.min(full, y + h + pad) - t }; scale = (numberOf(node, "width") || box.width) / box.width;
    }
    else if (crop) {
      const found = query(node, inner, crop); if (!found) return; if (!found.length) { fail(node, "crops to “" + crop + "”, which matches nothing in " + which.of + "."); return; }
      const mine = found[0].getBoundingClientRect(), twin = pair && pair.frames[side === "before" ? "after" : "before"].contentWindow.document.querySelector(crop), theirs = twin ? twin.getBoundingClientRect() : mine, pad = node.hasAttribute("pad") ? Number(node.getAttribute("pad")) || 0 : alone ? 18 : 16;
      const [w, h] = [Math.max(mine.width, theirs.width) + pad * 2, Math.max(mine.height, theirs.height) + pad * 2], width = numberOf(node, "width") || w; scale = Math.min(width / w, alone ? 2 : 1.5);
      const seen = width / scale; box = { x: mine.left + mine.width / 2 - seen / 2, y: mine.top + mine.height / 2 - h / 2, width: seen, height: h };
      if (!alone) { box.x = seen >= frameWidth ? 0 : Math.max(0, Math.min(frameWidth - seen, box.x)); box.width = Math.min(seen, frameWidth); box.height = Math.min(h, full); box.y = Math.max(0, Math.min(full - box.height, box.y)); }
    }
    const most = numberOf(node, "height"); if (most && box.height * scale > most) { const middle = crop ? box.y + box.height / 2 : 0; box.height = most / scale; if (crop) box.y = Math.max(0, middle - box.height / 2); }
    const ground = groundOf(inner.body); if (ground) shell.style.background = frame.style.background = "rgb(" + ground.slice(0, 3).join(",") + ")";
    show(frame, box, scale);
    const view = { node, id: node.id, of: which.of, side, pair, frame, shell, scale, box, marks: marks.includes("none") ? [] : marks, dots: [] }; node.view = view;
    // Only what is in the part that is shown has been shown.
    for (const [n, property, at] of woven) if (at.isConnected && overlaps(view, at)) tell(pair, n, property);
    if (pair && !pair.given && !together && view.marks.includes("words")) { drawWords(pair, side, scale); for (const change of pair.changes) if (inView(view, change)) for (const detail of change.details) if (detail.property === "Text") tell(pair, change.n, "Text"); for (const change of pair.changes) if ((change.kind === "added" || change.kind === "removed") && inView(view, change)) tell(pair, change.n, true); }
    if (pair && pair.given) { for (const change of versions.get(pair.after).given) { const about = pair.byNumber.get(change.n); if (inView(view, about) && marksFor(pair, change, side, { words: view.marks.includes("words"), space: view.marks.includes("space") }).some((mark) => mark.as !== "space")) tell(pair, change.n, true); } }
    else if (pair && view.marks.includes("space")) markSpace(view);
  };
  await Promise.all(all("diff-view").map(drawView)); views.push(...all("diff-view").map((node) => node.view).filter(Boolean));
  // Whether a changed thing can be seen in what is shown of its version.
  function inView(view, change) {
    const node = nodeOf(view.pair, change, view.side); return !!node && node.isConnected && node.getBoundingClientRect().width > 0 && overlaps(view, node);
  }
  function overlaps(view, node) {
    const at = node.getBoundingClientRect(), { x, y, width, height } = view.box; return at.right > x + 2 && at.left < x + width - 2 && at.bottom > y + 2 && at.top < y + height - 2;
  }
  const inViewNode = (view, node) => { const at = node.getBoundingClientRect(), { x, y, width, height } = view.box; return at.left >= x - 1 && at.right <= x + width + 1 && at.top >= y - 1 && at.bottom <= y + height + 1; };
  const nodeAt = (frame, path) => path.reduce((node, index) => node && node.children[index], frame.contentWindow.document.body);
  // Moves what a view shows to a thing on it, scrolling where the version is shorter than its page.
  function lookAt(view, node) {
    const inner = view.frame.contentWindow, { box } = view; let at = node.getBoundingClientRect(); if (at.bottom > view.frame.offsetHeight || at.top < 0) { inner.scrollTo(0, inner.scrollY + at.top - Math.max(0, (box.height - at.height) / 2)); at = node.getBoundingClientRect(); }
    box.y = Math.max(0, Math.min(view.frame.offsetHeight - box.height, at.top + at.height / 2 - box.height / 2)); box.x = Math.max(0, Math.min(Math.max(view.frame.offsetWidth, at.right + 8) - box.width, box.x + (at.right > box.x + box.width ? at.right + 8 - box.x - box.width : 0)));
    show(view.frame, box, view.scale); const layer = view.shell.querySelector(".marks"); if (layer) { layer.remove(); if (view.marks.includes("space")) markSpace(view); }
  }
  // Padding, gaps and margins that changed, shaded where they are, with how much there is now or was then.
  function markSpace(view) {
    const { pair, side, box, scale } = view, layer = make("svg", { class: "marks", "aria-hidden": "true" }), EDGES = ["Top", "Right", "Bottom", "Left"], named = new Set(), px = (value) => parseFloat(value) || 0;
    const strip = (from, x, y, w, h, value, key, within) => {
      if (w <= 0.2 || h <= 0.2) return;
      const [l, t, width, height] = [(x - box.x) * scale, (y - box.y) * scale, w * scale, h * scale]; if (l > box.width * scale || t > box.height * scale || l + width < 0 || t + height < 0) return;
      const ground = groundOf(from), dark = ground && light(ground) <= 0.6, vivid = ground && !dark && Math.max(...ground.slice(0, 3)) - Math.min(...ground.slice(0, 3)) > 90, shade = make("rect", { x: l, y: t, width, height, fill: dark || vivid ? "#fff" : "var(--shape)", "fill-opacity": vivid ? 0.5 : dark ? 0.32 : 0.24 }); if (within) shade.setAttribute("clip-path", "url(#" + within + ")"); layer.append(shade);
      const letters = String(Number(value.toFixed(1))).length * 6 + 4; if (named.has(key) || height < 10 || width < letters) return; named.add(key);
      const words = make("text", { x: Math.max(8, Math.min(box.width * scale - 8, l + width / 2)), y: t + height / 2, "text-anchor": "middle", "dominant-baseline": "central", fill: dark ? "#fff" : "var(--shape-ink)" }); if (Math.min(width, height) < 12) words.style.fontSize = "9px"; words.textContent = String(Number(value.toFixed(1))); layer.append(words);
    };
    const kinds = new Map(), count = new Map(); for (const change of pair.changes) if (!change.consequence && inView(view, change)) { const of = "|" + change.details.filter((detail) => /^(Padding|Margin|Gap|Row gap|Column gap)$/.test(detail.property)).map((detail) => detail.property + detail.before + detail.after).join(); count.set(of, (count.get(of) || 0) + 1); }
    for (const change of pair.changes) {
      if (change.consequence || !inView(view, change)) continue;
      const [was, now] = ["before", "after"].map((one) => nodeOf(pair, change, one)); if (!was || !now) continue;
      const own = side === "before" ? was : now, [old, fresh] = [was, now].map((node) => node.ownerDocument.defaultView.getComputedStyle(node)), mine = side === "before" ? old : fresh, at = own.getBoundingClientRect(), has = (...names) => change.details.some((detail) => names.includes(detail.property) && !detail.follows), key = (what) => what + "|" + change.details.filter((detail) => /^(Padding|Margin|Gap|Row gap|Column gap)$/.test(detail.property)).map((detail) => detail.property + detail.before + detail.after).join(), alike = key("");
      // More than a few alike: shading every one says the same thing over and over, so the first stands for them.
      kinds.set(alike, (kinds.get(alike) || 0) + 1); const enough = (count.get(alike) || 0) > 3 && kinds.get(alike) > 1;
      if (has("Padding") && !enough && !((count.get(alike) || 0) > 3 && Math.max(...EDGES.map((edge) => px(mine["padding" + edge]))) * scale < 14)) {
        const line = EDGES.map((edge) => px(mine["border" + edge + "Width"])), pad = EDGES.map((edge) => px(mine["padding" + edge])), moved = EDGES.map((edge) => Math.abs(px(old["padding" + edge]) - px(fresh["padding" + edge])) > 0.4);
        const [x, y, w, h] = [at.left + line[3], at.top + line[0], at.width - line[1] - line[3], at.height - line[0] - line[2]], id = "round" + (markSpace.count = (markSpace.count || 0) + 1), round = Math.max(0, Math.min(/%/.test(mine.borderTopLeftRadius) ? w : px(mine.borderTopLeftRadius) - line[0], w / 2, h / 2)) * scale;
        const clip = make("clipPath", { id }); clip.append(make("rect", { x: (x - box.x) * scale, y: (y - box.y) * scale, width: w * scale, height: h * scale, rx: round })); layer.append(clip);
        if (moved[0]) strip(own, x, y, w, pad[0], pad[0], key("top"), id); if (moved[2]) strip(own, x, y + h - pad[2], w, pad[2], pad[2], pad[2] === pad[0] && moved[0] ? key("top") : key("bottom"), id);
        const [top, low] = [moved[0] ? pad[0] : 0, moved[2] ? pad[2] : 0];
        if (moved[3]) strip(own, x, y + top, pad[3], h - top - low, pad[3], pad[3] === pad[0] && moved[0] ? key("top") : key("left"), id); if (moved[1]) strip(own, x + w - pad[1], y + top, pad[1], h - top - low, pad[1], pad[1] === pad[3] && moved[3] ? (pad[3] === pad[0] && moved[0] ? key("top") : key("left")) : key("right"), id);
        tell(pair, change.n, "Padding");
      }
      if (has("Gap", "Row gap", "Column gap")) {
        const kids = [...own.children].map((kid) => kid.getBoundingClientRect()).filter((kid) => kid.width > 0 && kid.height > 0), rows = [];
        for (const kid of kids) { const row = rows.find((one) => kid.top < one.bottom - 1 && kid.bottom > one.top + 1); if (row) { row.top = Math.min(row.top, kid.top); row.bottom = Math.max(row.bottom, kid.bottom); row.kids.push(kid); } else rows.push({ top: kid.top, bottom: kid.bottom, kids: [kid] }); }
        const [left, right] = [Math.min(...kids.map((kid) => kid.left)), Math.max(...kids.map((kid) => kid.right))], [gapRow, gapColumn] = [px(mine.rowGap), px(mine.columnGap)];
        // Only what the gap itself makes: where a margin adds to it the space is more than the number.
        rows.forEach((row, index) => { const next = rows[index + 1]; if (next && gapRow && next.top - row.bottom > 0.5) strip(own, left, row.bottom, right - left, Math.min(gapRow, next.top - row.bottom), gapRow, key("rows")); row.kids.sort((one, two) => one.left - two.left).forEach((kid, at) => { const beside = row.kids[at + 1]; if (beside && gapColumn && beside.left - kid.right > 0.5) strip(own, kid.right, row.top, Math.min(gapColumn, beside.left - kid.right), row.bottom - row.top, gapColumn, key(gapColumn === gapRow && rows.length > 1 ? "rows" : "columns")); }); });
        for (const name of ["Gap", "Row gap", "Column gap"]) tell(pair, change.n, name);
      }
      if (has("Margin")) {
        const out = EDGES.map((edge) => px(mine["margin" + edge])); EDGES.forEach((edge, index) => { if (Math.abs(px(old["margin" + edge]) - px(fresh["margin" + edge])) <= 0.4 || out[index] <= 0) return; const deep = out[index]; strip(own.parentElement, index === 1 ? at.right : index === 3 ? at.left - deep : at.left, index === 0 ? at.top - deep : index === 2 ? at.bottom : at.top, index % 2 ? deep : at.width, index % 2 ? at.height : deep, deep, key("margin" + edge)); });
        tell(pair, change.n, "Margin");
      }
    }
    if (layer.childNodes.length) view.shell.append(layer);
  }

  // ---- values and callouts
  const valueNode = (pair, change, detail, codes) => {
    if (detail.property === "Text") return wordsOf(pair, change);
    const node = element("span"); if (detail.before === undefined || detail.after === undefined) { node.textContent = detail.property; return node; }
    [detail.before, detail.after].forEach((raw, index) => { if (index) node.append(element("span", "arrow", "→")); const colour = detail.color && DiffAnything.colourOf(raw); if (colour) { const swatch = element("span", "swatch"); swatch.style.background = colour === "none" ? "transparent" : colour; swatch.title = colour; node.append(swatch); if (codes) node.append(element("span", "code", colour)); } else node.append(pair.given ? String(raw) : DiffAnything.tidyValue(detail, raw)); });
    return node;
  };
  const measuredOn = (pair, tag, about, show) => {
    const size = show && /^\s*(height|width)\s*$/i.exec(show);
    if (size) {
      const axis = size[1].toLowerCase(), [was, now] = ["before", "after"].map((side) => query(tag, pair.frames[side].contentWindow.document, about)); if (!was || !now) return null; if (!was.length || !now.length) return fail(tag, "matches nothing in " + (was.length ? pair.after : pair.before) + ".");
      const [before, after] = [was[0], now[0]].map((node) => String(Math.round(node.getBoundingClientRect()[axis]))); if (before === after) return fail(tag, "asks for " + show + ", which is " + before + " on both.");
      const change = pair.changes.find((one) => nodeOf(pair, one, "after") === now[0]) || { n: -1, details: [] }, property = axis[0].toUpperCase() + axis.slice(1); return { change, details: [{ property, before, after }], found: [change] };
    }
    const found = changesOn(pair, tag, about); if (!found) return null; if (!found.length) return fail(tag, "is about something that did not change.");
    const want = wanted(show); if (!want) return { change: found[0], details: found[0].details.filter((detail) => !detail.follows), found };
    for (const change of found) { const details = change.details.filter((detail) => want.includes(tidy(detail.property)) || (want.includes("words") && detail.property === "Text")); if (details.length) return { change, details, found }; }
    return fail(tag, "asks for " + show + ", which did not change there. What changed: " + [...new Set(found.flatMap((change) => change.details.map((detail) => detail.property)))].join(", ") + ".");
  };
  // Every comparison a value or a close-up needs, made together.
  { const before = wrong.length, needed = all("diff-value:not([from]):not([to]), diff-closeup").map((node) => pairOf(node)).filter((which) => which && which.against); wrong.length = before; await Promise.all(needed.map(known)); }
  for (const node of all("diff-value")) {
    if (node.hasAttribute("from") || node.hasAttribute("to")) {
      if (node.closest("diff-callout")) continue;
      const label = node.textContent.trim(), [from, to] = ["from", "to"].map((name) => node.getAttribute(name) || "none"); node.textContent = label ? label + " " : ""; node.append(from, element("span", "arrow", "→"), to); claimed.push({ about: label || node.parentElement.textContent.trim().slice(0, 40), value: label, from, to }); continue;
    }
    if (!node.getAttribute("about")) { fail(node, "needs `about`, a CSS selector, or `from` and `to` for a value of your own."); continue; }
    const which = pairOf(node); if (!which) continue; if (!which.against) { fail(node, "has nothing to compare " + which.of + " with."); continue; }
    const pair = await known(which), found = measuredOn(pair, node, node.getAttribute("about"), node.getAttribute("show")); if (!found) continue; meetPair(pair);
    const detail = found.details[0]; if (!detail) { fail(node, "is about something that was only added, removed or moved: it has no value."); continue; }
    const bare = tidy(node.getAttribute("show")) === "words";
    node.textContent = ""; node.append(valueNode(pair, found.change, detail, node.hasAttribute("codes"))); if (bare) { const line = node.querySelector(".words"), kept = all("del, ins", line); line.replaceChildren(...kept.flatMap((one, at) => (at ? [" ", one] : [one]))); } tell(pair, found.change.n, detail.property);
    // The same value on several alike things is said once for all of them.
    for (const other of pair.changes) if (other.details.some((one) => one.property === detail.property && String(one.before) === String(detail.before) && String(one.after) === String(detail.after))) tell(pair, other.n, detail.property);
  }

  const callouts = [], viewFor = (node) => { const id = node.getAttribute("on") || (node.parentElement.closest("diff-callouts") && node.parentElement.closest("diff-callouts").getAttribute("on")); if (!id) return fail(node, "needs `on`, the id of a diff-view."); const at = document.getElementById(id); if (!at || !at.matches("diff-view")) return fail(node, "is on “" + id + "”, which is not the id of a diff-view."); return at.view || null; };
  const copyRows = (pair, node, note) => { let at = 0; const rows = note.rows.filter((row) => row.text); for (const line of all(".note-row.copy", node)) { const change = note.changes.map((n) => pair.byNumber.get(n)).filter((one) => one && one.details.some((detail) => detail.property === "Text"))[at++]; if (change) line.replaceChildren(wordsOf(pair, change)); } if (note.reworded && rows.length) all(".note-detail > span", node).forEach((one) => one.remove()); };
  // The same spot on two pictures, enlarged alike. What moved or went leaves a dashed line round where it was.
  const tooLarge = [], pictured = (pair, n, room, least) => {
    const change = versions.get(pair.after).given.find((one) => one.n === n), sides = [["before", change.then, pair.before], ["after", change.now, pair.after]].map(([side, at, id]) => { const { picture, width } = versions.get(id); return picture ? { side, id, picture, width, at } : null; }); if (sides.some((side) => !side)) return null;
    const far = change.kind === "moved" && Math.abs(sides[0].at[0] - sides[1].at[0]) + Math.abs(sides[0].at[1] - sides[1].at[1]) < Math.max(...sides.map(({ at }) => Math.max(at[2], at[3]))) * 5, both = [Math.min(sides[0].at[0], sides[1].at[0]), Math.min(sides[0].at[1], sides[1].at[1])], reach = [Math.max(...sides.map(({ at }) => at[0] + at[2])), Math.max(...sides.map(({ at }) => at[1] + at[3]))];
    if (far) for (const side of sides) side.look = [both[0], both[1], reach[0] - both[0], reach[1] - both[1]];
    // Something new has nothing to show on the before but the place it went into, and that only means something with
    // what stands round it. The same the other way for something gone.
    const only = change.kind === "new" || change.kind === "gone"; if (only) for (const side of sides) { const [x, y, width, height] = side.at, above = Math.max(30, Math.min(60, height * 1.7)), below = Math.max(16, Math.min(40, height * 0.9)), beside = Math.max(12, Math.min(40, width * 0.12)); side.look = [x - beside, y - above, width + beside * 2, height + above + below]; }
    const [w, h] = [2, 3].map((index) => Math.max(...sides.map((side) => (side.look || side.at)[index]))), stacked = w > h * 2.6, wide = stacked ? room : (room - 1) / 2, tall = only && stacked ? Math.max(56, Math.min(150, wide * h / w)) : stacked ? Math.max(40, Math.min(84, wide * h / w * 1.9)) : Math.max(72, Math.min(116, wide * 0.8)), zoom = only ? Math.min(wide / w, tall / h, 3) : Math.min(wide / (w * 1.3), tall / (h * 1.45), 4), read = versions.get(pair.after).given.some((one) => one.marks);
    // Much smaller than it is on the picture beside it, it is no close-up. That one was left out is said in the data.
    if (least && zoom < least * 0.55 && !(change.marks && [...change.marks.before, ...change.marks.after].some((mark) => mark.as === "space" || mark.as === "words"))) { tooLarge.push(change.name); return null; }
    if (read) return framed(pair, change, sides, { room, stacked, wide, tall, zoom });
    const node = element("div", "window given-window" + (stacked ? " stacked" : "")); node.style.cssText = "display:grid;gap:1px;width:" + room + "px;" + (stacked ? "" : "grid-template-columns:1fr 1fr;") + "background:var(--rule);overflow:hidden";
    for (const side of sides) {
      const [x, y, width, height] = side.look || side.at, pane = element("div"), fit = (middle, seen, whole) => (seen >= whole ? (whole - seen) / 2 : Math.max(0, Math.min(whole - seen, middle - seen / 2))), left = fit(x + width / 2, wide / zoom, side.width), top = fit(y + height / 2, tall / zoom, side.picture.height);
      pane.style.cssText = "position:relative;overflow:hidden;height:" + tall + "px;background:url(\"" + side.picture.src + "\") " + -left * zoom + "px " + -top * zoom + "px / " + side.width * zoom + "px " + side.picture.height * zoom + "px no-repeat";
      const ring = side.side === "after" ? (/gone|moved/.test(change.kind) ? sides[0].at : change.kind === "new" ? side.at : null) : null;
      if (ring) { const mark = element("div"); mark.style.cssText = "position:absolute;box-sizing:border-box;border:1.5px dashed " + (onDark(side.id, ring, 0.75) ? "#fff;filter:drop-shadow(0 0 1px rgba(0,0,0,.75))" : "#55555f") + ";border-radius:5px;left:" + ((ring[0] - left) * zoom - 4) + "px;top:" + ((ring[1] - top) * zoom - 4) + "px;width:" + (ring[2] * zoom + 8) + "px;height:" + (ring[3] * zoom + 8) + "px"; pane.append(mark); }
      node.append(pane);
    }
    return node;
  };
  // A close-up of a screenshot. Dots only stretch so far before they blur, so it is enlarged less, and its edges fall
  // where they cut through nothing if there is such a place near. Where there is none, it fades out.
  const framed = (pair, change, sides, { room, stacked, wide, tall, zoom }) => {
    // Space can be as wide as the page. One end of it says it all.
    if (change.marks && [...change.marks.before, ...change.marks.after].some((mark) => mark.as === "space")) { for (const side of sides) side.at = [side.at[0], side.at[1], Math.min(side.at[2], 170), side.at[3]]; zoom = Math.max(zoom, Math.min(1.3, tall / (Math.max(...sides.map((side) => side.at[3])) + 24))); }
    // A long sentence would come out tiny. Its close-up goes to where the first changed words are.
    if (zoom < 0.95 && change.marks) {
      const first = ["before", "after"].map((side) => change.marks[side].find((mark) => mark.as === "words")), some = first[1] || first[0];
      if (some) { const span = wide / 1.25, both = first.map((mark) => mark || some), left = Math.min(...both.map((mark) => mark.at[0])), together = Math.max(...both.map((mark) => mark.at[0] + mark.at[2])) - left <= span - 24; sides.forEach((side, index) => { const mark = both[index], from = together ? left : mark.at[0], [x, , w] = side.at; side.at = [Math.max(x, Math.min(from - 12, x + w - span + 12)), mark.at[1], Math.min(w, span - 24), mark.at[3]]; side.look = null; }); zoom = 1.25; }
    }
    const last = sides[1], dots = sides.map((side) => dotsOf(side.id)), most = Math.max(1, 1.7 / last.picture.scale), start = Math.min(zoom, most), size = [2, 3].map((index) => Math.max(...sides.map((side) => side.at[index])));
    // Where the middle of it is, from the thing's own corner. What stands round it can give way, the thing itself can't.
    const aim = [0, 1].map((index) => { const { at, look } = last; return look ? look[index] + look[index + 2] / 2 - at[index] : size[index] / 2; }), travel = [0, 1].map((index) => (last.look && change.kind === "moved" ? sides.map((side) => side.look[index] - side.at[index]) : [0, 0]));
    const inside = (value, seen, all) => (seen >= all ? (all - seen) / 2 : Math.max(0, Math.min(all - seen, value))), from = (index, way, value) => sides[index].at[way] + (last.look && change.kind === "moved" ? travel[way][index] - travel[way][1] : 0) + value;
    const cut = (left, top, seen, deep) => sides.map((side, index) => { const [w, h] = [side.width, side.picture.height], [x, y] = [inside(from(index, 0, left), seen, w), inside(from(index, 1, top), deep, h)], line = (x1, y1, x2, y2) => (dots[index] && (x1 === x2 ? x1 > 1 && x1 < w - 1 : y1 > 1 && y1 < h - 1) ? jumps(dots[index], x1, y1, x2, y2) : 0), [far, low] = [x + seen, y + deep], near = 5 / start;
      // A border or two running off the edge is no harm: words cut through are.
      const words = (few, ...lines) => { const most = Math.max(...lines); return most > few ? most : 0; }; return [words(2, line(x, y, x, low), line(x + near, y, x + near, low)), words(2, line(far, y, far, low), line(far - near, y, far - near, low)), words(4, line(x, y, far, y), line(x, y + near, far, y + near)), words(4, line(x, low, far, low), line(x, low - near, far, low - near))]; });
    let best = null; const spare = 9 / start, reach = [0, 1].map((way) => (change.kind === "moved" ? Math.abs(sides[0].at[way] - sides[1].at[way]) : 0));
    for (const part of [1, 0.92, 0.84, 0.76]) for (const high of [1, 0.88, 1.12, 0.76, 1.24, 0.64, 0.54]) {
      const z = start * part, [seen, deep] = [wide / z, Math.round(tall * high) / z]; if (deep < size[1] + reach[1] + spare * 2 && high < 1.24) continue; if (seen < Math.min(size[0] + reach[0] + spare * 2, wide / start)) continue;
      const [midX, midY] = [aim[0] - seen / 2, aim[1] - deep / 2], [lowX, lowY] = [Math.min(midX, size[0] + spare - seen), Math.min(midY, size[1] + spare - deep)], [highX, highY] = [Math.max(midX, -spare), Math.max(midY, -spare)];
      const steps = (middle, low, high, by) => { const all = [0]; for (let d = by; d < 400 && (middle - d >= low || middle + d <= high); d += by) { if (middle - d >= low) all.push(-d); if (middle + d <= high) all.push(d); } return all; };
      for (const sx of change.kind === "moved" ? [0] : steps(midX, lowX, highX, 4)) for (const sy of change.kind === "moved" ? [0] : steps(midY, lowY, highY, 2)) {
        const off = Math.abs(sx) * 0.5 + Math.abs(sy) + (1 - part) * 50 + Math.abs(1 - high) * 22; if (best && off >= best.cost) continue;
        const lost = cut(midX + sx, midY + sy, seen, deep), cost = off + lost.flat().reduce((sum, one) => sum + (one ? 26 + Math.min(10, one) : 0), 0); if (!best || cost < best.cost) best = { cost, z, seen, deep, left: midX + sx, top: midY + sy, lost };
      }
    }
    if (!best) { const [seen, deep] = [wide / start, tall / start]; best = { z: start, seen, deep, left: aim[0] - seen / 2, top: aim[1] - deep / 2, lost: [[0, 0, 0, 0], [0, 0, 0, 0]] }; }
    const { z, seen, deep } = best, high = Math.round(deep * z), node = element("div", "window given-window" + (stacked ? " stacked" : "")); node.style.cssText = "display:grid;gap:1px;width:" + room + "px;" + (stacked ? "" : "grid-template-columns:1fr 1fr;") + "background:var(--rule);overflow:hidden";
    sides.forEach((side, index) => {
      const left = inside(from(index, 0, best.left), seen, side.width), top = inside(from(index, 1, best.top), deep, side.picture.height), pane = element("div"), ground = "rgb(" + (dots[index] ? dots[index].at(...[Math.max(2, left + 3), Math.max(2, top + 3)]) : [255, 255, 255]).join(",") + ")";
      pane.style.cssText = "position:relative;overflow:hidden;height:" + high + "px;background:" + ground + " url(\"" + side.picture.src + "\") " + -left * z + "px " + -top * z + "px / " + side.width * z + "px " + side.picture.height * z + "px no-repeat";
      const layer = make("svg", { class: "marks", "aria-hidden": "true" }); for (const one of versions.get(pair.after).given) for (const mark of marksFor(pair, one, side.side, { words: true, space: true })) if (mark.as !== "was") paintMark(layer, { pair, side: side.side, mark, to: [left, top, z] });
      // Where it was: a thin broken line, of the shape it had.
      if (side.side === "after" && /gone|moved/.test(change.kind)) { const spot = change.kind === "gone" ? change.now : change.then, round = change.round || (change.marks && change.marks.before[0] ? change.marks.before[0].round : 0); layer.append(make("rect", { x: (spot[0] - left) * z - 1, y: (spot[1] - top) * z - 1, width: spot[2] * z + 2, height: spot[3] * z + 2, rx: round ? round * z + 1 : 4, fill: "none", stroke: onDark(side.id, spot) ? "#fff" : "var(--dot)", "stroke-width": 1.25, "stroke-dasharray": "3 3" })); }
      if (layer.childNodes.length) pane.append(layer);
      ["right", "left", "bottom", "top"].forEach((way, edge) => { if (!best.lost[index][edge] || !dots[index]) return; const along = new Map(); for (let step = 0; step <= 40; step += 1) { const dot = "rgb(" + dots[index].at(edge < 2 ? left + (edge ? seen - 1 : 1) : left + seen * step / 40, edge < 2 ? top + deep * step / 40 : top + (edge === 3 ? deep - 1 : 1)).join(",") + ")"; along.set(dot, (along.get(dot) || 0) + 1); } const ground = [...along].sort((a, b) => b[1] - a[1])[0][0]; const fade = element("div"), across = edge < 2; fade.style.cssText = "position:absolute;" + (across ? "top:0;bottom:0;width:22px;" + (edge ? "right:0" : "left:0") : "left:0;right:0;height:14px;" + (edge === 3 ? "bottom:0" : "top:0")) + ";background:linear-gradient(to " + way + "," + ground + "," + ground.replace("rgb", "rgba").replace(")", ",0)") + ")"; pane.append(fade); });
      node.append(pane);
    });
    return node;
  };
  const besideText = [], enlarge = (view, note, n, node, always, want) => {
    if (view.pair.given) { besideText.push(async () => { const made = pictured(view.pair, n, Math.min(270, Math.floor(node.parentElement.getBoundingClientRect().width)), view.scale); if (made) { made.style.marginTop = "8px"; node.append(made); } }); return; }
    board = view.pair; const real = pairs.get(keyOf(view.pair)); if (!always && (!shapeOnly(note) || (view.marks.includes("space") && note.rows.every((row) => /^(Padding|Margin|Gap|Row gap|Column gap)$/.test(row.property))))) return;
    besideText.push(async () => { board = await (real || known(view.pair)); 
      // Beside the words where there is room for it, narrower if it must be, else under them.
      const free = node.parentElement.getBoundingClientRect().width, span = (() => { const copy = node.cloneNode(true); copy.style.cssText = "position:absolute;visibility:hidden;width:max-content"; node.parentElement.append(copy); const wide = Math.ceil(copy.getBoundingClientRect().width); copy.remove(); return wide; })(), left = Math.floor(free - span - 14), beside = left >= 104, room = beside ? Math.min(WINDOW, left) : Math.min(200, Math.floor(free));
      const made = closeUp({ ...note, roomy: true, closeUp: always ? n : note.closeUp }, want && want.length ? new Map([[n, { ...board.byNumber.get(n), details: board.byNumber.get(n).details.filter((detail) => want.includes(tidy(detail.property))) }]]) : board.byNumber, board.frames, n, room); if (!made) { if (always) problems.push("No close-up could be made of " + (note.calm ? note.calm.where : "change " + n) + "."); return; } const text = element("div", "note-text"); text.append(...node.childNodes); if (beside) node.classList.add("with-window"); else made.node.style.marginTop = "8px"; node.append(text, made.node); await fillWindows([made], board.renderings); });
  };
  // One callout: how it reads, and what its line goes to.
  const place = (node, view, column, about, note, extra = {}) => { const made = noteNode(note); node.append(made); callouts.push({ node, made, view, column, about, ...extra }); return made; };
  // Everything said about one thing. A value it shares with others is grouped in a note of theirs: here it is all together.
  const noteOn = (pair, change) => {
    const about = pair.result.notes.filter((note) => note.changes.includes(change.n)).sort((a, b) => a.changes.length - b.changes.length); if (about.length < 2) return about[0];
    const phrased = about.map((note) => { let at = 0; return note.rows.map((row) => ({ row, phrase: row.text ? null : (note.calm && note.calm.phrases[at++]) || row.property })); }).flat();
    return { ...about[0], calm: { ...about[0].calm, lead: "Changed", phrases: phrased.filter(({ row }) => !row.text).map(({ phrase }) => phrase) }, rows: phrased.map(({ row }) => row), changes: [change.n], reworded: about.every((note) => note.reworded), of: about };
  };
  // Where it was, for something that is now somewhere else: `was` on a callout names the place on the old one. By
  // itself it is the same thing there. On a picture, what moved far says so itself.
  const oldOf = (view) => views.find((other) => other !== view && other.side === "before" && other.pair && keyOf(other.pair) === keyOf(view.pair));
  const cameFrom = (node, view, change) => {
    const said = node.getAttribute("was"); if (said === "none" || !view.pair || view.side !== "after") return null; const old = oldOf(view), given = change && view.pair.given && change.what === "moved";
    if (said === null && !(given && old)) return null;
    if (!old) return fail(node, "says where it was, so the old one has to be on the page too, next to this one.");
    const spot = said ? (query(node, old.frame.contentWindow.document, said) || [])[0] : change && nodeOf(view.pair, change, "before");
    if (!spot) return said === null ? null : fail(node, said ? "says it was at “" + said + "”, which matches nothing in " + old.of + "." : "says it was somewhere else, but it is new. Name the place it was with was=\"...\".");
    if (!overlaps(old, spot)) return said === null ? null : fail(node, "says it was at a place the view of " + old.of + " does not show.");
    // A few pixels are not a move anybody has to be shown.
    if (said === null) { const [a, b] = [spot, nodeOf(view.pair, change, "after")].map((one) => one.getBoundingClientRect()); if (Math.hypot(a.left - b.left, a.top - b.top) < Math.max(60, a.height * 1.5)) return null; }
    return { view: old, node: spot };
  };
  const byHand = new Map(), onBroke = [];
  for (const node of all("diff-callout")) {
    const view = viewFor(node); if (!view) continue; const column = node.parentElement.closest("diff-callouts"), about = node.getAttribute("about"); if (!about) { fail(node, "needs `about`, a CSS selector for what it points at in " + view.of + "."); continue; }
    const inner = view.frame.contentWindow.document, matched = query(node, inner, about); if (!matched) continue; if (!matched.length) { fail(node, "is about “" + about + "”, which matches nothing in " + view.of + "."); continue; }
    const given = all("diff-value", node).filter((value) => value.hasAttribute("from") || value.hasAttribute("to")).map((value) => { const row = { property: value.textContent.trim(), before: value.getAttribute("from") || "none", after: value.getAttribute("to") || "none" }; value.remove(); return row; });
    const words = [...node.childNodes].filter((child) => child.nodeType === 1 || child.textContent.trim()), asked = node.getAttribute("show"), whole = asked === "all", quiet = asked === null && words.length > 0 && !(column && column.getAttribute("show") === "broke"), none = asked === "none" || quiet, show = whole ? null : asked, pair = view.pair;
    // Several things can answer to one selector. The one meant is the one the view shows.
    const seen = matched.filter((one) => overlaps(view, one)), every = pair ? changesOn(pair, node, about) || [] : [], near = every.filter((change) => { const at = nodeOf(pair, change, view.side); return at && overlaps(view, at); }), found = near.length ? near : seen.length ? every.filter((change) => !nodeOf(pair, change, view.side)) : every, want = wanted(show); let change = found[0] || null, note = change && noteOn(pair, change);
    if (want && !none) { const hit = measuredOn(pair, node, about, show); if (!hit) continue; change = hit.change; note = noteOn(pair, change); }
    // In a column of what broke, it names and explains the finding on that thing.
    if (column && column.getAttribute("show") === "broke") { onBroke.push({ node, view, column, matched, words, name: node.getAttribute("name"), used: false }); continue; }
    if (!change && !words.length && !given.length && !node.getAttribute("name")) { fail(node, "is about something that did not change, so it needs words of its own."); continue; }
    // With words of your own that is all it says, and what was measured there is in the data. `show` puts it back.
    const texts = change && note && change.details.some((detail) => detail.property === "Text") && !note.rows.some((row) => row.text) ? [{ property: "Text", text: true, before: "…", after: "…" }] : [];
    let rows = note && note.calm ? [...texts, ...note.rows.filter((row) => row.text), ...note.rows.filter((row) => !row.text)] : [], phrases = note && note.calm ? note.rows.filter((row) => !row.text).map((row, at) => note.calm.phrases[at] || row.property) : [];
    const plain = rows.filter((row) => !row.text), keep = (row) => !want || want.includes(tidy(row.property)) || (row.text && (want.includes("text") || want.includes("words")));
    phrases = phrases.filter((phrase, at) => keep(plain[at])); rows = rows.filter(keep); if (none) { rows = []; phrases = []; }
    phrases.push(...given.map((row) => row.property)); rows = [...rows, ...given]; for (const row of given) claimed.push({ about: node.getAttribute("name") || about, value: row.property, from: row.before, to: row.after });
    const target = change && nodeOf(pair, change, view.side) || seen[0] || matched[0], called = node.getAttribute("name"), full = { kind: "changed", calm: { lead: rows.some((row) => !row.text) ? "Changed" : "", where: called !== null ? called : note && note.calm && !none ? note.calm.where : "", phrases }, rows, changes: note ? note.changes : [], reworded: rows.length > 0 && rows.every((row) => row.text) };
    node.textContent = ""; const made = place(node, view, column, target, full, { from: cameFrom(node, view, change) }); if (!rows.length) all(".note-detail", made).forEach((one) => one.remove()); else if (rows.every((row) => row.text)) all(".note-detail > span:not(.note-rows)", made).forEach((one) => one.remove()); if (!full.calm.where) all(".note-title", made).forEach((one) => one.remove());
    if (pair && change) { const line = all(".note-row.copy", made)[0]; if (line) line.replaceChildren(wordsOf(pair, change)); }
    if (words.length) { const say = element("div", "note-say"); say.append(...words); made.append(say); }
    if (pair && pair.given && change) { all(".note-detail > span:not(.note-rows)", made).forEach((one) => one.remove()); if (!words.length && note.say) made.append(element("div", "note-say", note.say)); }
    if (change) { view.byHand = view.byHand || new Set(); for (const n of note.changes) for (const row of rows) { tell(pair, n, row.text ? "Text" : row.property); view.byHand.add(n + "|" + tidy(row.property)); } if (!byHand.has(view)) byHand.set(view, new Set()); for (const one of note.of ? note.of.filter((one) => one.changes.length === 1) : [note]) byHand.get(view).add(one); if (note.kind !== "changed") tell(pair, change.n, true); if (node.hasAttribute("closeup")) enlarge(view, none ? { ...full, rows: note.rows } : full, change.n, made, true, none ? null : want); }
    else if (node.hasAttribute("closeup")) fail(node, "has nothing to enlarge: what it is about did not change.");
  }
  const components = all("diff-callouts[component]").map((node) => node.getAttribute("component"));
  const changedSomewhere = (selector) => views.some((view) => view.pair && pairUp(view.pair).some(([was, now]) => { try { return now.matches(selector); } catch (error) { return false; } }) && view.pair.changes.some((change) => { const now = nodeOf(view.pair, change, "after"); return now && !change.consequence && now.closest(selector); }));
  for (const node of all("diff-callouts")) {
    const view = viewFor(node); if (!view) continue; const show = node.getAttribute("show") || "changes", pair = view.pair; if (!["changes", "broke", "written"].includes(show)) { fail(node, "can show changes, broke or written."); continue; } if (show === "written") continue;
    if (!pair) { fail(node, "is on a view that is not compared with anything."); continue; }
    const inner = view.frame.contentWindow.document, pick = (name) => (node.hasAttribute(name) ? query(node, inner, node.getAttribute(name)) : null), only = pick("only"), except = pick("except"), allowed = (about) => (!only || only.includes(about)) && !(except && except.includes(about));
    if (show === "broke") {
      const component = node.getAttribute("component"); if (component && !query(node, inner, component)) continue;
      const facts = effects(pair, component, component && changedSomewhere(component));
      broke.push({ view: view.id || view.of, version: view.of, needsALook: facts.some((fact) => fact.needsALook), found: facts.map(({ kind, name, rows, needsALook, about, by }) => ({ kind, name, ...(by ? { tooLongBy: by } : {}), count: Math.max(1, about.length), needsALook, ...(rows[0].before !== undefined ? { values: rows.map((row) => row.property + " " + row.before + " → " + row.after) } : {}) })) });
      // Where only part of a place is shown, it is the part where something broke, on both sides.
      const worst = facts.find((fact) => fact.needsALook && fact.about.length); if (worst && !view.node.hasAttribute("crop")) { const { was, now } = worst.about[0]; const twins = views.filter((other) => other !== view && other.side === "before" && other.pair && keyOf(other.pair) === keyOf(pair) && !other.node.hasAttribute("crop") && was).map((other) => [other, nodeAt(other.frame, pathTo(was))]).filter(([, node]) => node), both = [[view, now], ...twins]; if (both.some(([one, node]) => !inViewNode(one, node))) for (const [one, node] of both) lookAt(one, node); }
      for (const fact of facts.filter((fact) => fact.needsALook)) { const about = fact.about.find((one) => allowed(one.now)); if (!about) continue; const mine = onBroke.find((one) => one.column === node && !one.used && one.matched.some((node) => fact.about.some(({ now }) => now === node || now.contains(node) || node.contains(now)))), made = mine ? mine.node : element("diff-callout"); if (mine) { mine.used = true; made.textContent = ""; } node.append(made);
        const inside = place(made, view, node, about.now, { kind: "changed", calm: { lead: "Changed", where: (mine && mine.name) || fact.name, phrases: fact.rows.map((row) => row.property) }, rows: fact.rows }); if (mine && mine.words.length) { const say = element("div", "note-say"); say.append(...mine.words); inside.append(say); } }
      for (const one of onBroke.filter((one) => one.column === node && !one.used)) fail(one.node, "is in a column of what broke, and nothing broke there. " + (facts.length ? "What did: " + facts.map((fact) => fact.name).join(", ") + "." : "Nothing did on this view."));
      continue;
    }
    const free = pair.result.notes.filter((note) => {
      if ((byHand.get(view) || new Set()).has(note) || (view.side === "before" ? note.kind !== "removed" : note.kind === "removed")) return false;
      if ((note.reworded || note.silent) && view.marks.includes("words")) return false;
      return note.changes.some((n) => { const change = pair.byNumber.get(n); return change && inView(view, change) && allowed(nodeOf(pair, change, view.side)); });
    });
    for (const note of pair.given || node.getAttribute("closeups") === "all" ? free : pair.result.gather(free, (n, property) => (view.byHand || new Set()).has(n + "|" + tidy(property)))) {
      const seen = note.changes.map((n) => pair.byNumber.get(n)).filter((change) => change && inView(view, change) && allowed(nodeOf(pair, change, view.side))); if (!seen.length) continue;
      const made = element("diff-callout"); node.append(made); const inside = place(made, view, node, nodeOf(pair, seen[0], view.side), note, { others: seen.map((change) => nodeOf(pair, change, view.side)), from: seen.length === 1 ? cameFrom(made, view, seen[0]) : null }); copyRows(pair, inside, note);
      if (pair.given) all(".note-detail > span:not(.note-rows)", inside).forEach((one) => one.remove());
      for (const n of note.changes) { if (note.kind !== "changed" || !note.rows.length) tell(pair, n, true); for (const row of note.rows) tell(pair, n, row.text ? "Text" : row.property); }
      for (const one of note.inner || []) for (const n of one.changes || []) tell(pair, n, true);
      if (node.getAttribute("closeups") === "none") continue; if (node.getAttribute("closeups") === "all" || node.getBoundingClientRect().width >= 330) enlarge(view, note, seen[0].n, inside, node.getAttribute("closeups") === "all");
    }
  }
  for (const node of all("diff-closeup")) {
    if (!node.getAttribute("about")) { fail(node, "needs `about`, a CSS selector."); continue; }
    const which = pairOf(node); if (!which) continue; if (!which.against) { fail(node, "has nothing to compare " + which.of + " with."); continue; }
    const pair = await known(which), found = measuredOn(pair, node, node.getAttribute("about"), node.getAttribute("show")); if (!found) continue; meetPair(pair);
    besideText.push(async () => {
      if (pair.given) { const made = pictured(pair, found.change.n, numberOf(node, "width") || 240); if (made) { node.append(made); tell(pair, found.change.n, true); } return; }
      board = pair; const { change, details } = found, note = { kind: "changed", rows: details, changes: [change.n], closeUp: change.n, roomy: true }, made = closeUp(note, new Map([[change.n, { ...change, details }]]), pair.frames, change.n, numberOf(node, "width") || WINDOW);
      if (!made) { problems.push(tagOf(node) + " could not be made: there is nothing on both sides to put next to each other."); return; }
      node.append(made.node); await fillWindows([made], pair.renderings); if (!made.node.isConnected) { problems.push(tagOf(node) + " came out different from its version, so it was left out."); return; }
      for (const detail of details) tell(pair, change.n, detail.property);
    });
  }
  if (wrong.length) throw new Error(wrong.join("\n"));
  let themed = null; const theme = document.getElementById("diff-anything-theme");
  if (theme && views.length) { themed = await dress(JSON.parse(theme.textContent), views[0].frame.contentWindow); look.textContent += ":root{" + root.style.cssText + "}"; root.removeAttribute("style"); }
  for (const job of besideText) await job();
  for (const view of views) if (view.pair && view.pair.given) markPicture(view);
  // Close-ups in one column share an edge, as near the words as the longest line lets them be.
  for (const column of all("diff-callouts")) { const texts = all(".note-text", column); if (texts.length > 1) { const wide = Math.max(...texts.map((text) => Math.ceil(text.getBoundingClientRect().width))); for (const text of texts) text.style.minWidth = wide + "px"; } }

  // Numbers from outside are said to be: whoever looks at the picture can tell them from ones measured here.
  // What read-pictures.sh found itself needs no such note.
  const elsewhere = givenBy.filter((one) => !foundHere.has(one.version)); if (elsewhere.length) { const by = element("p", "given-by", "Measured by " + [...new Set(elsewhere.map((one) => one.measuredBy))].join(" and ")); by.style.cssText = "grid-column:1/-1;flex-basis:100%;margin:28px 0 0;font:400 12px/16px var(--sans);color:var(--ink-3)"; document.body.append(by); }

  // ---- where callouts go. In a column beside the view each is level with its place; anywhere else they stay put.
  const boxOf = (node) => {
    const view = node.ownerDocument.defaultView, style = view.getComputedStyle(node), clear = (colour) => /^transparent$|, 0\)$/.test(colour), box = node.getBoundingClientRect();
    if (node.ownerSVGElement || /^(BUTTON|INPUT|SELECT|TEXTAREA)$/.test(node.tagName) || style.boxShadow !== "none" || !clear(style.backgroundColor) || style.backgroundImage !== "none" || ["Top", "Right", "Bottom", "Left"].some((edge) => parseFloat(style["border" + edge + "Width"]) > 0) || ![...node.childNodes].some((child) => (child.nodeType === 3 || (child.dataset && child.dataset.diffWord)) && child.textContent.trim())) return box;
    const range = node.ownerDocument.createRange(); range.selectNodeContents(node); const words = range.getBoundingClientRect(); if (!words.width) return box; const cut = /hidden|clip/.test(style.overflowX) && words.right > box.right + 1; return cut ? { left: words.left, right: box.right, top: words.top, bottom: Math.min(words.bottom, box.bottom), width: box.right - words.left, height: Math.min(words.bottom, box.bottom) - words.top } : words;
  };
  const rectOf = (view, node) => { const at = boxOf(node), outer = view.shell.getBoundingClientRect(), left = outer.left + view.shell.clientLeft - view.box.x * view.scale, top = outer.top + view.shell.clientTop - view.box.y * view.scale; return { left: left + at.left * view.scale, right: left + at.right * view.scale, top: top + at.top * view.scale, bottom: top + at.bottom * view.scale, shell: outer }; };
  // Where a callout's first line has its middle: what its line meets.
  const levelOf = (node) => { const line = parseFloat(getComputedStyle(node.querySelector(".note-title, .note-say, .note-detail") || node).lineHeight) / 2; return !line || Math.abs(line - LEVEL) < 0.6 ? LEVEL : line; };
  const sideOf = (box, shell) => (box.left >= shell.right - 1 ? "right" : box.right <= shell.left + 1 ? "left" : box.top >= shell.bottom - 1 ? "under" : box.bottom <= shell.top + 1 ? "over" : "on");
  // Where on a thing its line starts: level, over nothing but the ground it is on, and clear of the lines already there.
  const startOf = (item, side) => {
    const { view } = item; let best = null; const own = { [view.side]: view.frame }, record = (node) => ({ [view.side]: { elements: new Map([["x", node]]) } });
    (item.others && item.others.length ? item.others : [item.about]).forEach((node, order) => {
      const at = rectOf(view, node), tall = at.bottom - at.top, half = tall / 2, inner = boxOf(node), level = side === "right" || side === "left"; if (!overlaps(view, node)) return;
      const offsets = !level ? [0] : tall > 84 ? [14, 22, 30, 40, 52, half] : [half, half - 6, half + 6, half - 11, half + 11];
      offsets.forEach((offset, index) => {
        const y = level ? at.top + Math.max(3, Math.min(tall - 3, offset)) : side === "under" ? at.bottom : at.top, seen = y > at.shell.top + 4 && y < at.shell.bottom - 4; if (!seen && level) return;
        const row = inner.top + (y - at.top) / view.scale, middle = inner.left + inner.width / 2, x = item.x === undefined ? middle : Math.max(inner.left + 4, Math.min(inner.right - 4, inner.left + (item.x - at.left) / view.scale));
        const open = level ? clearWay(own, record(node), view.side, "x", view.scale, side === "right" ? inner.right : inner.left, row, side === "right" ? 1e6 : -1e6, row) : clearWay(own, record(node), view.side, "x", view.scale, x, side === "under" ? inner.bottom : inner.top, x, side === "under" ? 1e6 : -1e6);
        // On a picture the page only knows the dots, so the way out is clear when nothing much is drawn along it.
        const given = open && view.pair && view.pair.given && versions.get(view.pair.after).given.some((one) => one.marks) && dotsOf(view.of), blocked = given && level && [0, -3.5, 3.5].some((off) => jumps(given, side === "right" ? inner.right + 7 : inner.left - 7, row + off / view.scale, side === "right" ? view.box.x + view.box.width : view.box.x, row + off / view.scale) > 4);
        const near = level ? Math.min(9, ...view.dots.filter((dot) => dot.side === side).map((dot) => Math.abs(dot.y - y))) : 9, cost = (9 - near) * 12 + index + order * 3 + (open && !blocked ? 0 : 60);
        if (!best || cost < best.cost) best = { cost, open: open && !blocked, side, y, at, x: at.left + (x - inner.left) * view.scale };
      });
    });
    if (best && (side === "right" || side === "left")) view.dots.push(best); return best;
  };
  const columns = [...new Set(callouts.map((item) => item.column).filter(Boolean))];
  for (const column of columns) {
    const own = callouts.filter((item) => item.column === column), shell = own[0].view.shell.getBoundingClientRect(), box = column.getBoundingClientRect(), side = sideOf(box, shell); if (side !== "right" && side !== "left") continue;
    for (const item of own) { item.start = startOf(item, side); const level = levelOf(item.node); item.want = (item.start ? item.start.y : shell.top + level) - box.top - level; item.tall = item.node.offsetHeight; }
    // Callouts that would touch share the difference between them and keep their order.
    own.sort((a, b) => a.want - b.want); const blocks = [];
    for (const item of own) { let block = { items: [item], tall: item.tall, sum: item.want, at: item.want }; while (blocks.length && blocks[blocks.length - 1].at + blocks[blocks.length - 1].tall + SPACE > block.at) { const above = blocks.pop(), shift = above.tall + SPACE; block = { items: [...above.items, ...block.items], tall: shift + block.tall, sum: above.sum + block.sum - shift * block.items.length }; block.at = block.sum / block.items.length; } blocks.push(block); }
    let free = 0; for (const block of blocks) { let y = Math.max(free, block.at); for (const item of block.items) { Object.assign(item.node.style, { position: "absolute", left: 0, right: 0, top: y + "px", margin: 0 }); y += item.tall + SPACE; } free = y; }
    column.style.minHeight = free - SPACE + "px";
  }
  // Where no clean line gets to a spot on a picture, the spot is marked, so it can still be found.
  for (const view of views) if (view.pair && view.pair.given) { const lost = callouts.filter((item) => item.view === view && item.start && !item.start.open).map((item) => view.pair.changes.find((change) => nodeOf(view.pair, change, view.side) === item.about)).filter(Boolean); if (lost.length && versions.get(view.pair.after).given.some((one) => one.marks)) { view.unreached = lost.map((change) => change.n); markPicture(view); } }
  // ---- the lines
  // A path with its corners rounded.
  const cornered = (points) => {
    let d = "M" + points[0].join(" "); points.slice(1).forEach(([x, y], at) => {
      const [px, py] = points[at], next = points[at + 2]; if (!next) { d += "L" + x + " " + y; return; }
      const r = Math.min(6, Math.hypot(x - px, y - py) / 2, Math.hypot(next[0] - x, next[1] - y) / 2), back = Math.hypot(x - px, y - py) || 1, on = Math.hypot(next[0] - x, next[1] - y) || 1;
      d += "L" + (x - (x - px) / back * r) + " " + (y - (y - py) / back * r) + "Q" + x + " " + y + " " + (x + (next[0] - x) / on * r) + " " + (y + (next[1] - y) / on * r);
    });
    return d;
  };
  // How much is in the way of a level or an upright stretch, in the page's own pixels.
  const inTheWay = (view, x1, y1, x2, y2) => {
    const outer = view.shell.getBoundingClientRect(), into = (x, y) => [(x - outer.left - view.shell.clientLeft) / view.scale + view.box.x, (y - outer.top - view.shell.clientTop) / view.scale + view.box.y], [a, b] = [into(x1, y1), into(x2, y2)], dots = view.pair.given && dotsOf(view.of);
    if (dots) { const level = a[1] === b[1], near = 4 / view.scale; return Math.max(...[-near, 0, near].map((off) => jumps(dots, a[0] + (level ? 0 : off), a[1] + (level ? off : 0), b[0] + (level ? 0 : off), b[1] + (level ? off : 0)))) * 3; }
    const [l, r, t, u] = [Math.min(a[0], b[0]) - 2, Math.max(a[0], b[0]) + 2, Math.min(a[1], b[1]) - 2, Math.max(a[1], b[1]) + 2];
    return painted({ [view.side]: view.frame }, view.side).filter(({ box }) => box.right > l && box.left < r && box.bottom > t && box.top < u && !(box.left < l && box.right > r && box.top < t && box.bottom > u)).reduce((sum, { box, node }) => sum + (box.width > 200 && box.height > 60 ? 2 : 12), 0);
  };
  // The ways out of a spot to one side of its view: straight, or first a little under it or over it.
  const waysOut = (view, node, sign) => {
    const at = rectOf(view, node), { shell } = at, edge = sign > 0 ? shell.right : shell.left, side = sign > 0 ? at.right : at.left, middle = (at.top + at.bottom) / 2, ways = [];
    for (const off of [0, -5, 5]) { const y = middle + off; if (Math.abs(off) < (at.bottom - at.top) / 2 && y > shell.top + 3 && y < shell.bottom - 3) ways.push({ points: [[side + sign * 4, y], [edge, y]], cost: Math.abs(off) / 5 + (sign * (edge - side) > 9 ? inTheWay(view, side + sign * 7, y, edge - sign * 2, y) : 0) }); }
    const across = Math.max(at.left + 4, Math.min(at.right - 4, (at.left + at.right) / 2));
    for (const down of [1, -1]) for (const far of [15, 19, 25, 34]) {
      const x = across;
      const from = (down > 0 ? at.bottom : at.top) + down * 4, y = (down > 0 ? at.bottom : at.top) + down * far; if (y < shell.top + 3 || y > shell.bottom - 3) continue;
      ways.push({ points: [[x, from], [x, y], [edge, y]], cost: 5 + far / 6 + inTheWay(view, x, from + down * 3, x, y) + inTheWay(view, x, y, edge - sign * 2, y) });
      // Out of its side, then round what stands beside it.
      const clear = side + sign * 20, high = middle + down * (far + 2); if (sign * (edge - clear) > 12 && high > shell.top + 3 && high < shell.bottom - 3) ways.push({ points: [[side + sign * 4, middle], [clear, middle], [clear, high], [edge, high]], cost: 7 + far / 6 + inTheWay(view, side + sign * 7, middle, clear, middle) + inTheWay(view, clear, middle, clear, high) + inTheWay(view, clear, high, edge - sign * 2, high) });
    }
    return ways.sort((one, two) => one.cost - two.cost).slice(0, 10);
  };
  const svg = make("svg", { class: "page-lines", "aria-hidden": "true" }); document.body.append(svg); let missing = 0, unlined = 0, crowdedMoves = 0;
  const groups = new Map(); for (const item of callouts) { const key = item.column || item.node; if (!groups.has(key)) groups.set(key, []); groups.get(key).push(item); }
  for (const items of groups.values()) for (const item of items) {
    const head = (item.node.querySelector(".note-title, .note-say, .note-detail") || item.node).getBoundingClientRect(), range = document.createRange(); range.selectNodeContents(item.node.querySelector(".note-title, .note-say, .note-detail") || item.node); const words = range.getBoundingClientRect(), shell = item.view.shell.getBoundingClientRect(), side = sideOf(head, shell);
    if (side === "on") { problems.push("The callout “" + item.node.textContent.trim().slice(0, 40) + "” lies over its view."); missing += 1; continue; }
    if (side === "under" || side === "over") item.x = Math.max(words.left + 4, Math.min(words.right - 4, (rectOf(item.view, item.about).left + rectOf(item.view, item.about).right) / 2));
    const start = item.start || startOf(item, side); if (!start) { missing += 1; problems.push("The callout “" + (item.node.querySelector(".note-title") || item.node).textContent.trim().slice(0, 40) + "” is about something outside what its view shows. Widen the view's `crop`, or put the callout on a view that shows it."); continue; }
    const through = (x1, y1, x2, y2) => callouts.some((other) => other !== item && [other.node, ...all(".window", other.node)].some((node) => { const box = node.getBoundingClientRect(); for (let step = 0; step <= 40; step += 1) { const [x, y] = [x1 + (x2 - x1) * step / 40, y1 + (y2 - y1) * step / 40]; if (x > box.left - 2 && x < box.right + 2 && y > box.top + 1 && y < box.bottom - 1) return true; } return false; }));
    const put = (cx, cy, d) => svg.append(make("path", { d }), make("circle", { cx, cy, r: 2.5 }));
    if (side === "right" || side === "left") {
      if (item.start && item.start.y !== undefined) { const want = head.top + levelOf(item.node); if (Math.abs(want - start.y) < 9 && want > start.at.top + 2 && want < start.at.bottom - 2) start.y = want; }
      const sign = side === "right" ? 1 : -1, edge = side === "right" ? shell.right : shell.left, near = side === "right" ? item.node.getBoundingClientRect().left : item.node.getBoundingClientRect().right, y = Math.round(start.y) + 0.5, level = Math.round(head.top + levelOf(item.node)) + 0.5;
      round = !start.open && item.view.pair && item.view.pair.given ? waysOut(item.view, item.about, sign).find((way) => way.points.length > 2 && way.cost < 13) : null, dot = start.open ? (side === "right" ? start.at.right : start.at.left) + sign * 5 : edge + sign * 8, turn = edge + sign * 14, stop = near - sign * 8, run = Math.max(0, sign * (stop - turn) - 2), across = Math.min(Math.abs(level - y), run);
      if (round) {
        const points = round.points.map(([a, b]) => [Math.round(a) + 0.5, Math.round(b) + 0.5]), out = points[points.length - 1][1], far = Math.min(Math.abs(level - out), run), [first, second] = points, toward = [Math.sign(second[0] - first[0]), Math.sign(second[1] - first[1])];
        points[0] = [first[0] + toward[0] * 3.5, first[1] + toward[1] * 3.5]; points[points.length - 1] = [turn, out]; item.strain = Math.abs(level - out); item.rounded = true;
        put(...first, cornered(points) + (Math.abs(level - out) < 2 ? "" : "L" + (turn + sign * far) + " " + level) + "H" + stop); continue;
      }
      item.strain = Math.abs(level - y);
      put(dot, y, "M" + (dot + sign * 3.5) + " " + y + (Math.abs(level - y) < 2 ? "" : "H" + turn + "L" + (turn + sign * across) + " " + level) + "H" + stop);
    } else {
      const down = side === "under" ? 1 : -1, x = Math.round(start.x) + 0.5, end = Math.round(Math.max(words.left + 4, Math.min(words.right - 4, x))) + 0.5, from = start.open ? start.y + down * 5 : (side === "under" ? shell.bottom : shell.top) + down * 8, stop = side === "under" ? head.top - 5 : item.node.getBoundingClientRect().bottom + 5, turn = (side === "under" ? shell.bottom : shell.top) + down * 12;
      if (!start.open || through(end, turn, end, stop) || through(x, turn, end, turn)) { unlined += 1; continue; }
      put(x, from, "M" + x + " " + (from + down * 3.5) + (Math.abs(end - x) < 2 ? "" : "V" + turn + "L" + end + " " + (turn + down * Math.min(Math.abs(end - x), Math.max(0, down * (stop - turn))))) + "V" + stop);
    }
  }

  // ---- from where it was to where it is: a line between the two, down the space between them
  const moves = callouts.filter((item) => item.from), laid = [];
  const stretches = (points) => points.slice(1).map((point, at) => [points[at], point]);
  const meet = ([[a, b], [c, d]], [[e, f], [g, h]]) => {
    const [l, r, t, u] = [Math.min(a, c), Math.max(a, c), Math.min(b, d), Math.max(b, d)], [m, n, o, p] = [Math.min(e, g), Math.max(e, g), Math.min(f, h), Math.max(f, h)], along = (r - l > u - t) === (n - m > p - o), near = along ? 4 : 0;
    return r > m - near && l < n + near && u > o - near && t < p + near ? (along ? 40 : 14) : 0;
  };
  if (moves.length > 5) crowdedMoves = moves.length;
  for (const item of moves) {
    const [was, now] = [item.from.view.shell, item.view.shell].map((shell) => shell.getBoundingClientRect()), sign = now.left >= was.right ? 1 : was.left >= now.right ? -1 : 0, called = "“" + (item.node.querySelector(".note-title") || item.node).textContent.trim().slice(0, 40) + "”";
    const [low, high] = sign > 0 ? [was.right, now.left] : [now.right, was.left], need = 18 + moves.length * 7;
    if (!sign) { problems.push("The line from where " + called + " was has no way to get there. Put the old one next to the new one, not over or under it."); continue; }
    if (high - low < need) { problems.push("The old one and the new one are " + Math.round(high - low) + " apart, too close for the lines between them. Leave " + need + " or more."); break; }
    const outs = waysOut(item.from.view, item.from.node, sign), ins = waysOut(item.view, item.about, -sign), lanes = Array.from({ length: Math.floor((high - low - 18) / 7) + 1 }, (_, at) => low + 9 + at * 7); let best = null;
    for (const out of outs) for (const into of ins) for (const lane of lanes) {
      const base = out.cost + into.cost + Math.abs(lane - (low + high) / 2) / 14; if (best && base >= best.cost) continue;
      const [y1, y2] = [out.points[out.points.length - 1][1], into.points[into.points.length - 1][1]], points = [...out.points.slice(0, -1), [lane, y1], [lane, y2], ...into.points.slice(0, -1).reverse()], mine = stretches(points), cost = base + laid.reduce((sum, other) => sum + mine.reduce((all, one) => all + other.reduce((more, two) => more + meet(one, two), 0), 0), 0);
      if (!best || cost < best.cost) best = { cost, points };
    }
    if (!best) { problems.push("The line from where " + called + " was could not be drawn: one of its places is at the very edge of what is shown."); continue; }
    laid.push(stretches(best.points)); item.moved = true;
    const points = best.points.filter((point, at, all) => !at || Math.hypot(point[0] - all[at - 1][0], point[1] - all[at - 1][1]) > 0.5).map(([x, y]) => [Math.round(x) + 0.5, Math.round(y) + 0.5]);
    const d = cornered(points);
    const [ex, ey] = points[points.length - 1], [qx, qy] = points[points.length - 2], turn = Math.atan2(ey - qy, ex - qx), tip = (way, long) => (ex + Math.cos(turn + way) * long) + " " + (ey + Math.sin(turn + way) * long), head = "M" + tip(2.5, 7.5) + "L" + ex + " " + ey + "L" + tip(-2.5, 7.5), group = make("g", { class: "move" });
    group.append(make("path", { class: "under", d }), make("path", { class: "under", d: head }), make("path", { d }), make("path", { d: head }), make("circle", { cx: points[0][0], cy: points[0][1], r: 3 })); svg.append(group);
  }

  // ---- what a reader should know that the page does not say, and what is wrong with how it came out
  // What is worth a second look before this is sent: a fact in the words that changed, and words that got hard to read.
  const check = [...seenPairs.values()].filter((pair) => !pair.given).flatMap((pair) => secondLook(pair).map((one) => ({ before: pair.before, after: pair.after, ...one })));
  const notShown = [], plainValue = (value) => String(value).replace(/([0-9])px\b/g, "$1");
  for (const pair of seenPairs.values()) for (const note of pair.result.notes) {
    const rows = note.rows.length ? note.rows.filter((row) => !note.changes.some((n) => told(pair, n, row.text ? "Text" : row.property))) : note.changes.some((n) => told(pair, n, true) || (note.reworded && told(pair, n, "Text"))) ? [] : [{ property: note.calm ? note.calm.lead : note.kind }];
    for (const row of rows) {
      // One change to a component is the same in every place: said once on the page, it is said for all of them.
      if (row.before !== undefined && [...seenPairs.values()].some((other) => other !== pair && other.result.notes.some((one) => one.rows.some((its) => !its.text && its.property === row.property && plainValue(its.before) === plainValue(row.before) && plainValue(its.after) === plainValue(row.after)) && one.changes.some((n) => told(other, n, row.property))))) continue;
      notShown.push({ before: pair.before, after: pair.after, changes: note.changes, what: note.calm ? note.calm.where : note.title, property: row.text ? "Text" : row.property, ...(row.before !== undefined ? { from: String(row.before), to: String(row.after) } : {}) });
    }
  }
  // Too much for a person to take in. Not a fault in the page, so it is said apart from the problems.
  const crowded = crowdedMoves ? [crowdedMoves + " lines from old places to new ones. Past about five they are hard to follow. Keep the ones people will look for, and turn the rest off with was=\"none\"."] : [], perView = new Map(); for (const item of callouts) perView.set(item.view, (perView.get(item.view) || 0) + 1);
  const strained = (view) => callouts.filter((item) => item.view === view && item.strain > 70).length, tiny = new Map(); for (const [view, count] of perView) if (count > 14 || (count > 8 && strained(view) > 4)) crowded.push(count + " callouts on the view of " + view.of + ". Past about eight they are hard to follow. Show part of it with `crop`, or make two pages.");
  for (const view of views) {
    // How large the words that changed come out, on the page as it is.
    if (view.pair && !view.pair.given) {
      const sizes = view.pair.changes.filter((change) => inView(view, change) && !change.consequence).map((change) => nodeOf(view.pair, change, view.side)).filter((node) => [...node.childNodes].some((child) => child.textContent.trim() && (child.nodeType === 3 || (child.dataset && child.dataset.diffWord)))).map((node) => parseFloat(node.ownerDocument.defaultView.getComputedStyle(node).fontSize) * view.scale).sort((one, two) => one - two), middle = sizes[Math.floor(sizes.length / 2)];
      if (middle < 9) tiny.set(view.of, Math.round(middle));
    }
    const far = strained(view); if (far > 4 && (perView.get(view) || 0) <= 8) crowded.push(far + " callouts on the view of " + view.of + " have been pushed far from their places, so their lines tangle. Give each part its own view with `crop`, or say fewer things.");
  }
  if (tiny.size) crowded.push("The changed words come out at about " + Math.min(...tiny.values()) + " pixels on the view" + (tiny.size > 1 ? "s" : "") + " of " + [...tiny.keys()].join(" and ") + ", too small to read. Show the part that matters closer with `crop`, or make the view wider.");
  // A line that stops at the edge of its picture seems to point at whatever is in the way, so say which side is clear.
  const nameOf = (item) => "“" + (item.node.querySelector(".note-title") || item.node).textContent.trim().slice(0, 40) + "”";
  for (const [view, count] of perView) {
    const short = count > 4 ? [] : callouts.filter((item) => item.view === view && item.start && !item.start.open && !item.rounded), dots = view.dots, ways = { left: "to the left of it", right: "to the right of it", under: "under it", over: "above it" };
    for (const item of short) { const x = item.x; delete item.x; const clear = ["under", "left", "right", "over"].find((side) => { view.dots = []; const start = startOf(item, side); return start && start.open; }); item.x = x; view.dots = dots; if (clear) crowded.push("The line for " + nameOf(item) + " stops at the edge of the view of " + view.of + ", because something is in its way, and seems to point at that instead. The way is clear " + ways[clear] + ": put the callout there."); }
  }
  const numbered = callouts.filter((item) => /^\W*[0-9]+[.):]\s/.test((item.node.querySelector(".note-title") || item.node).textContent.trim())); if (numbered.length > 1) crowded.push(numbered.length + " callouts are numbered. The line already joins each one to its place, so take the numbers out, and put a close-up in the callout it belongs to with `closeup`.");
  for (const item of callouts) { const rows = all(".note-row", item.node).length; if (rows > 6) crowded.push("“" + (item.node.querySelector(".note-title") || item.node).textContent.trim().slice(0, 40) + "” lists " + rows + " values. Leave out what only follows from another with `show`."); }
  for (const view of views) if (view.marks.includes("space") && callouts.some((item) => item.view === view && all(".note-row .prop", item.node).some((node) => /^(Padding|Margin|Gap)/.test(node.textContent)))) crowded.push("Space on the view of " + view.of + " is both shaded and listed in a callout. Once is enough.");
  if (views.length > 16) crowded.push(views.length + " views on one page. Show the ones to act on and name the others in a sentence.");
  const solid = [...callouts.map((item) => ["The callout “" + item.node.textContent.trim().slice(0, 30) + "”", item.node]), ...views.map((view) => ["The view of " + view.of, view.shell]), ...all("diff-closeup .window").map((node) => ["The close-up of “" + node.parentElement.getAttribute("about") + "”", node])];
  for (let i = 0; i < solid.length; i += 1) for (let j = i + 1; j < solid.length; j += 1) { const [a, b] = [solid[i][1], solid[j][1]]; if (a.contains(b) || b.contains(a)) continue; const [p, q] = [a.getBoundingClientRect(), b.getBoundingClientRect()]; if (Math.min(p.right, q.right) - Math.max(p.left, q.left) > 2 && Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top) > 2) problems.push(solid[i][0] + " runs into " + solid[j][0].replace(/^The/, "the") + "."); }
  const page = { width: Math.ceil(document.body.getBoundingClientRect().right), height: Math.ceil(Math.max(document.body.getBoundingClientRect().bottom, root.getBoundingClientRect().height)) };
  for (const [what, node] of solid) { const box = node.getBoundingClientRect(); if (box.right > page.width + 1 || box.left < -1) problems.push(what + " runs off the page, which is " + page.width + " wide."); }
  const data = { ...(givenBy.length ? { notMeasuredHere: givenBy } : {}), ...(tooLarge.length ? { closeUpsNotShown: tooLarge.map((name) => ({ name, why: "It is so large that a close-up would show it smaller than the picture does." })) } : {}), comparisons: [...seenPairs.values()].map((pair) => ({ before: pair.before, after: pair.after, total: pair.result.total, consequences: pair.result.consequences, changes: pair.changes.map(({ beforeId, afterId, beforeRect, afterRect, unmarked, what, ...rest }) => (what ? { ...rest, kind: what } : rest)) })),
    sizes: Object.fromEntries([...versions.values()].filter((version) => version.size).map((version) => [version.id, version.size])), ...(broke.length ? { broke } : {}), check, notShown, ...(claimed.length ? { notMeasured: claimed } : {}), problems, crowded, drawn: { views: views.length, callouts: callouts.length, lines: callouts.length - missing - unlined, ...(moves.length ? { moved: moves.filter((item) => item.moved).length } : {}), closeUps: all(".window").length }, ...(themed ? { theme: themed } : {}), page };
  // For a page to start from: a line to paste for each thing that changed, pointing at the right place.
  if (starting) {
    const selectorOf = (node) => {
      const inner = node.ownerDocument, name = (one) => one.tagName.toLowerCase(), only = (selector) => { try { return all(selector, inner).length === 1; } catch (error) { return false; } }, safe = (word) => /^[a-z_][\w-]*$/i.test(word);
      if (node.id && safe(node.id) && only("#" + node.id)) return "#" + node.id;
      const classes = [...node.classList].filter(safe); for (const one of ["", ...classes.map((word) => "." + word)]) { if (one && only(one)) return one; if (only(name(node) + one)) return name(node) + one; }
      const parent = node.parentElement; if (!parent || node === inner.body) return "body"; const twins = [...parent.children].filter((other) => other.tagName === node.tagName); return selectorOf(parent) + " > " + name(node) + (twins.length > 1 ? ":nth-of-type(" + (twins.indexOf(node) + 1) + ")" : "");
    };
    const quote = (text) => String(text).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;"), lines = [];
    for (const view of views) if (view.pair && !view.pair.given && view.side === "after") for (const change of view.pair.changes) {
      const node = nodeOf(view.pair, change, "after"); if (change.consequence || !node || !inView(view, change) || lines.length >= 40) continue; const note = noteOn(view.pair, change), words = change.details.some((detail) => detail.property === "Text");
      const values = change.details.filter((detail) => detail.before !== undefined && !detail.follows && detail.property !== "Text").map((detail) => detail.property + " " + plainValue(detail.before) + " to " + plainValue(detail.after)), said = words && change.words ? ["words: “" + (change.words.removed || []).join(" … ") + "” to “" + (change.words.added || []).join(" … ") + "”"] : [];
      const called = (note && note.calm && note.calm.where) || change.label, measured = [...said, ...values].join("; ") || change.label; if (lines.some((line) => line.on === (view.id || view.of) && line.called === called && line.measured === measured)) continue;
      lines.push({ on: view.id || view.of, called, paste: '<diff-callout about="' + quote(selectorOf(node)) + '" name="' + quote(called) + '"></diff-callout>', measured });
    }
    // In a column of what a change broke, only what broke can be named.
    for (const node of all('diff-callouts[show="broke"]')) {
      const view = viewFor(node), id = view && (view.id || view.of); if (!view || !view.pair) continue; for (let at = lines.length - 1; at >= 0; at -= 1) if (lines[at].on === id) lines.splice(at, 1);
      for (const item of callouts.filter((item) => item.column === node)) lines.push({ on: id, paste: '<diff-callout about="' + quote(selectorOf(item.about)) + '" name="' + quote((item.node.querySelector(".note-title") || item.node).textContent.trim()) + '"></diff-callout>', measured: all(".note-row", item.node).map((row) => row.textContent.trim().replace(/\s+/g, " ")).join("; ") });
    }
    data.callouts = lines.map(({ called, ...line }) => line); for (const pair of data.comparisons) pair.changes = "Not listed here: compare.sh lists every one.";
  }
  const out = document.getElementById("diff-anything-result") || document.body.appendChild(Object.assign(element("script"), { type: "application/json", id: "diff-anything-result" })); window.diffAnythingResult = data; out.textContent = JSON.stringify(data, null, 2).replace(/<\//g, "<\\/");
  root.dataset.diffAnythingPage = page.width + "x" + page.height; root.dataset.diffAnything = "ready";
  };
  const go = () => start().catch((error) => {
    const out = document.getElementById("diff-anything-result") || document.body.appendChild(Object.assign(document.createElement("script"), { type: "application/json", id: "diff-anything-result" })); out.textContent = JSON.stringify({ error: error.message });
    const say = document.createElement("p"); say.id = "diff-anything-error"; say.textContent = error.message; document.body.prepend(say); document.documentElement.dataset.diffAnything = "failed"; if (!/^</.test(error.message)) console.error(error);
  });
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", go); else go();
})();
