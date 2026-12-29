// What is said to the agent, and what the agent says back: the list with its ! and = lines, the short lines that
// come in, the notes the page takes, and the check of the agent's words against what was measured. All of it runs in
// the page that list.sh makes, put there by it. Wordings were tried on small models: change them only with a new trial.
const Words = (() => {
  // A word character in any language, as \w is only for English.
  const W = "[\\p{L}\\p{N}_]", re = (source, flags = "") => new RegExp(source, "u" + flags), escaped = (text) => text.replace(/[.*+?^${}()|[\]\\\/]/g, "\\$&");
  const clean = (text) => String(text ?? "").replace(/\s+/g, " ").trim(), squash = (text) => String(text ?? "").replace(/\s+/g, "").toLowerCase(), unique = (list) => [...new Set(list)];
  const cut = (text, most = 36) => { const flat = clean(text), all = [...flat]; if (all.length <= most) return flat; const head = all.slice(0, most).join(""), at = head.lastIndexOf(" "); return (at < 0 ? head : head.slice(0, at)).replace(/[ ,.;:]+$/, "") + "..."; };
  const upper = (text) => text.slice(0, 1).toUpperCase() + text.slice(1), lower = (text) => text.slice(0, 1).toLowerCase() + text.slice(1), quoted = (text, most) => '"' + cut(text, most) + '"';
  const stop = (says) => { throw { stop: says }; };
  const letter = (at) => (at > 25 ? letter(Math.floor(at / 26) - 1) : "") + String.fromCharCode(97 + (at % 26));

  // Asked of the same thing for every change: each answer is kept, as the two pages stay as they are meanwhile.
  const answers = new WeakMap(), kept = (node, name, find) => { let own = answers.get(node); if (!own) answers.set(node, own = new Map()); if (!own.has(name)) own.set(name, find(node)); return own.get(name); };

  // ---- values in words
  const rgb = (text) => {
    const hex = /^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(text.trim()); if (hex) return [0, 2, 4].map((at) => parseInt(hex[1].slice(at, at + 2), 16)).concat(hex[2] ? parseInt(hex[2], 16) / 255 : 1);
    const plain = /^rgba?\(\s*([\d.]+)[ ,]+([\d.]+)[ ,]+([\d.]+)(?:[ ,/]+([\d.]+)(%?))?\s*\)$/.exec(text.trim()); return plain && [1, 2, 3].map((at) => Math.round(plain[at])).concat(plain[4] ? plain[4] / (plain[5] ? 100 : 1) : 1);
  };
  const light = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2], lit = (c) => light(c.slice(0, 3).map((part) => { const v = part / 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }));
  const hue = (colour) => {
    const [r, g, b] = colour.map((part) => part / 255), hi = Math.max(r, g, b), lo = Math.min(r, g, b), L = (hi + lo) / 2, d = hi - lo;
    if (L > 0.995) return "white"; if (L < 0.02) return "black";
    if (d < (L > 0.85 ? 0.04 : 0.07) || d / (1 - Math.abs(2 * L - 1) + 1e-9) < 0.2 || (L < 0.2 && d < 0.12)) return L > 0.93 ? "near-white" : L > 0.72 ? "light grey" : L > 0.35 ? "grey" : L > 0.2 ? "dark grey" : "near-black";
    const h = hi === r ? 60 * ((((g - b) / d) % 6 + 6) % 6) : hi === g ? 60 * ((b - r) / d + 2) : 60 * ((r - g) / d + 4);
    let name = [[14, "red"], [40, "orange"], [68, "yellow"], [160, "green"], [195, "teal"], [236, "blue"], [250, "indigo"], [290, "purple"], [340, "pink"], [361, "red"]].find(([top]) => h < top)[1]; if (name === "orange" && L < 0.4) name = "brown";
    return (L > 0.9 ? "very pale " : L > 0.8 ? "pale " : L < 0.28 ? "dark " : "") + name;
  };
  // What a colour is called, and the colour.
  const colour = (text, at = 0) => {
    if (!text || text === "none") return ["none", null];
    const parts = text.match(/rgba?\([^)]*\)|#[0-9a-fA-F]{6,8}/g); if (!parts) return [text, null];
    const c = rgb(parts[Math.min(at, parts.length - 1)]); if (!c) return [text, null]; if (c[3] === 0) return ["transparent", null];
    return [hue(c) + " #" + c.slice(0, 3).map((part) => part.toString(16).padStart(2, "0")).join("") + (c[3] === 1 ? "" : " at " + Math.round(c[3] * 100) + "%"), c];
  };
  // 1 for more or lighter, -1 for less or darker, 0 for neither.
  const direction = (row) => {
    if (row.color) { const [a, b] = [colour(row.before)[1], colour(row.after)[1]]; return !a || !b || Math.abs(light(a) - light(b)) < 1 ? 0 : light(b) > light(a) ? 1 : -1; }
    const [a, b] = [row.before, row.after].map((one) => /^-?[\d.]+(?=[a-z%]*$)/.exec(String(one || ""))); return !a || !b ? 0 : Math.sign(b[0] - a[0]);
  };
  const values = (row, side = 0) => {
    let { before: a, after: b } = row; if (row.text) return '"' + clean(a) + '" -> "' + clean(b) + '"';
    if (row.color) { const [[x, p], [y, q]] = [colour(a, side), colour(b, side)]; return x + " -> " + y + (p && q && x.split(" #")[0] === y.split(" #")[0] ? (light(q) > light(p) ? " (lighter)" : " (darker)") : ""); }
    const unit = /^-?[\d.]+(px|%|em|rem)$/.exec(String(b || "")); if (unit && /^-?[\d.]+$/.test(String(a || "")) && String(a) !== "0") a += unit[1];
    return (a || "none") + " -> " + (b || "none");
  };
  const FACT = re(`[^\\s“”"'\\(\\),;]*\\p{N}(?:[^\\s“”"'\\(\\);]*[\\p{L}\\p{N}_%])?|(?<!${W})(?:not|no|never|without|cannot|can't|won't|don't|mon|tues|wednes|thurs|fri|satur|sun)(?:day)?(?!${W})`, "gi");
  const UNIT = /^(second|minute|hour|night|day|weekday|week|month|year|working|business)s?$/i;
  // A number with what it counts: "5 days", not "5". Null where it counts something else than it did.
  const counted = (texts, fact) => { const all = texts.flatMap((text) => [...text.matchAll(re(`(?<![\\p{L}\\p{N}])${escaped(fact)}(?![\\p{L}\\p{N}])(?:\\s+(\\p{L}+))?`, "gi"))]); const one = all.find((m) => m[1] && UNIT.test(m[1])); return one ? one[0] : fact; };
  const facts = (texts) => texts.flatMap((text) => text.match(FACT) || []).filter((one) => !["mon", "sun", "fri"].includes(one.toLowerCase()));

  // ---- the groups: the page's own notes, each with a letter and the (change, property) pairs it speaks for
  const keysOf = (change) => unique((change.details || []).filter((one) => !one.follows).map((one) => one.property).concat(change.move ? ["Moved"] : []));
  const group = (data) => {
    const by = new Map(data.changes.map((change) => [change.n, change]));
    return data.notes.map((note, at) => {
      const pairs = {}, add = (n, property) => { if (!(pairs[n] ||= []).includes(property)) pairs[n].push(property); };
      for (const n of note.changes) {
        const change = by.get(n);
        for (const detail of change.details || []) for (const row of note.rows) {
          if ((row.text || row.property === "Copy rewritten") && detail.property === "Text") add(n, "Text");
          else if (detail.property === row.property || (!row.property && detail.before === row.before && detail.after === row.after) || (detail.property === "Shadow" && /^Shadow (added|removed)$/.test(row.property))) add(n, detail.property);
        }
        if (change.move && note.rows.some((row) => row.property === change.move.text)) add(n, "Moved");
        if (note.rows.some((row) => String(row.property).startsWith("Text on it"))) add(n, "Text on it");
      }
      return { id: letter(at), title: note.title, quote: note.quote, rows: note.rows, n: note.changes, pairs, warn: [], hint: [] };
    });
  };

  // ---- the page as it is laid out: places, look-alikes and the words that remain
  const LEFT_OUT = /^(script|style|title|template|noscript)$/i, ours = (node) => node.id === "critter-change-islands";
  const kids = (node) => kept(node, "said kids", () => [...node.children].filter((one) => !ours(one)));
  const bits = (node) => [...node.childNodes].filter((one) => one.nodeType === 3 || (one.nodeType === 1 && !ours(one)));
  const textOf = (node) => kept(node, "said text", () => (LEFT_OUT.test(node.localName) ? "" : bits(node).map((one) => (one.nodeType === 3 ? one.data : textOf(one))).join(" ")));
  const ownText = (node) => clean(bits(node).filter((one) => one.nodeType === 3).map((one) => one.data).join(" ")) || clean(textOf(node));
  const upFrom = (node) => { const out = []; for (let at = node.parentElement; at; at = at.parentElement) out.push(at); return out; };
  const first = (node) => (node.getAttribute("class") || "").split(/\s+/).filter(Boolean)[0] || "";
  const place = (node) => {
    if (/^t[dh]$/.test(node.localName)) {
      // The header over it, as it is drawn: a cell can be wider than one column.
      const table = node.closest("table"), head = table && table.rows[0], box = node.getBoundingClientRect(), middle = box.left + box.width / 2;
      const over = head && head !== node.parentElement && (head.closest("thead") || [...head.cells].some((cell) => cell.localName === "th")) && [...head.cells].find((cell) => { const one = cell.getBoundingClientRect(); return one.left <= middle && one.right >= middle; });
      if (over && clean(textOf(over))) return "column " + quoted(textOf(over));
      if (head === node.parentElement && clean(textOf(node))) return "column " + quoted(textOf(node));
    }
    const path = [node, ...upFrom(node)];
    for (const up of path.slice(1)) {
      const tag = up.localName;
      if (/^h[1-6]$/.test(tag)) return "the heading " + quoted(ownText(up));
      if (tag === "nav") return "the navigation"; if (tag === "aside") return "the sidebar"; if (tag === "footer") return "the footer"; if (tag === "body" || tag === "html") return null;
      // Only a heading that sits directly in this one, or alone in its top strip, names it.
      const heads = kept(up, "said heads", () => kids(up).flatMap((one, at) => {
        if (/^h[2-6]$/.test(one.localName)) return [[at, one]];
        return /^(header|div)$/.test(one.localName) && kids(one).length && /^h[2-6]$/.test(kids(one)[0].localName) && kids(one).length < 3 && one.querySelectorAll("*").length < 5 ? [[at, kids(one)[0]]] : [];
      }));
      if (!heads.length) continue;
      const at = kids(up).indexOf(path[path.indexOf(up) - 1]), over = heads.findLast(([one]) => one < (at < 0 ? kids(up).length - 1 : at));
      if (over) return quoted(ownText(over[1]));
    }
    return null;
  };

  // Both versions of a sentence in one: You can work from home up to [three -> two] days a week.
  const both = (was, now) => {
    const [a, b] = [was, now].map((text) => text.split(" ")), far = a.map(() => b.map(() => 0)), at = (i, j) => (i < a.length && j < b.length ? far[i][j] : 0);
    for (let i = a.length - 1; i >= 0; i--) for (let j = b.length - 1; j >= 0; j--) far[i][j] = a[i] === b[j] ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
    const out = []; let i = 0, j = 0, old = [], fresh = []; const flush = () => { if (old.length || fresh.length) out.push(!old.length ? "[added: " + fresh.join(" ") + "]" : !fresh.length ? "[gone: " + old.join(" ") + "]" : "[" + old.join(" ") + " -> " + fresh.join(" ") + "]"); old = []; fresh = []; };
    while (i < a.length || j < b.length) {
      // One word alike between two that are not is no reason to break off.
      const alike = i < a.length && j < b.length && a[i] === b[j], alone = alike && (old.length || fresh.length) && i + 1 < a.length && j + 1 < b.length && a[i + 1] !== b[j + 1];
      if (alike && !alone) { flush(); out.push(a[i]); i++; j++; } else if (alike) { old.push(a[i++]); fresh.push(b[j++]); } else if (j >= b.length || (i < a.length && at(i + 1, j) >= at(i, j + 1))) old.push(a[i++]); else fresh.push(b[j++]);
    }
    flush(); return out.join(" ");
  };
  // The short words just before a value, or beside a thing that has none: what a person would call it by. "Gate", "Boarding".
  const label = (node) => {
    const cell = node && node.closest("td, th"); if (cell) node = cell;
    const up = node && node.parentElement; if (!up) return null;
    if (/^t[dh]$/.test(node.localName)) { const cells = [...(up.cells || [])], [head] = cells; if (cells.every((one) => one.localName === "th")) return null; const same = up.parentElement ? kids(up.parentElement).filter((row) => row.cells && row.cells[0] && squash(textOf(row.cells[0])) === squash(textOf(head))).length : 1, more = same > 1 && cells[1] && cells[1] !== node ? " " + textOf(cells[1]) : ""; return head && head !== node && clean(textOf(head)) ? "row " + quoted(textOf(head) + more, 30) : null; }
    const all = kids(up).filter((one) => clean(textOf(one))), own = clean(textOf(node)), at = all.indexOf(node), same = (a, b) => a.localName === b.localName && first(a) === first(b);
    // One of a row of things alike, behind the word that names the row: in "Top". The one next to it is no name for it.
    if (at > 0 && own.length <= 24 && all.length > 2 && all.slice(1).every((one) => same(one, node)) && !same(all[0], node) && clean(textOf(all[0])).length <= 24) return "in " + quoted(textOf(all[0]), 24);
    if (all.length > 4 || (at > 0 && same(all[at - 1], node))) return null;
    if (!own) return all.length ? "for " + quoted(bits(all[0]).map((one) => (one.nodeType === 3 ? one.data : "")).join(" ").trim() || textOf(all[0]), 30) : null;
    if (own.length > 24 || at < 1 || kids(node).length) return null; const said = clean(textOf(all[at - 1])); return said.length <= 30 ? "beside " + quoted(said, 30) : null;
  };

  // A page of running text: there a value alone does not say which sentence it is in, so what is said of it has the words
  // round it and the heading it is under. Without them agents read both files whole, which costs far more.
  const LONG = 6000, MEMBERS = 12, MOST = 150;
  const headingsOf = (root) => { const over = new Map(); let last = null; for (const node of root.querySelectorAll("*")) { if (/^h[1-6]$/.test(node.localName)) last = node; else if (last) over.set(node, last); } return over; };
  // The sentence round each run of words that changed, `room` letters to either side.
  const around = (text, runs, room, brief) => {
    const spans = []; let from = 0; if (brief) for (const run of runs.map(clean).filter(Boolean)) text = text.replace(run, () => cut(run, 40)); if (brief) runs = runs.map((run) => cut(run, 40));
    for (const run of runs.map(clean).filter(Boolean)) { const at = text.indexOf(run, from); if (at < 0) continue; from = at + run.length; const last = spans.at(-1), one = [Math.max(0, at - room), Math.min(text.length, from + room)]; if (last && one[0] <= last[1]) last[1] = one[1]; else spans.push(one); }
    return spans.slice(0, 5).map(([a, b]) => { if (a) a = text.indexOf(" ", a) + 1; if (b < text.length) b = Math.max(a + 1, text.lastIndexOf(" ", b)); const part = text.slice(a, b), long = part.length > 4 * room + 120; return (a ? "..." : "") + (long ? cut(part, 2 * room + 100) : part) + (b < text.length && !long ? "..." : ""); }).join(" / ") + (spans.length > 5 ? " / and " + (spans.length - 5) + " more places in it" : "");
  };

  function look(data) {
    const board = document.getElementById("board"), groups = group(data), by = new Map(data.changes.map((change) => [change.n, change])), known = new Map((board.changes || []).map((change) => [change.n, change]));
    const element = (change, side) => { const own = known.get(change.n); return (own && board.recorded[side].elements.get(own[side + "Id"])) || null; };
    const page = board.frames.after.contentWindow.document, view = page.defaultView, all = [...page.body.querySelectorAll("*")].filter((node) => !node.closest("#critter-change-islands"));
    const seen = new Map(), shown = (node) => {
      if (!node || node.nodeType !== 1) return true; if (seen.has(node)) return seen.get(node);
      const own = !LEFT_OUT.test(node.localName) && view.getComputedStyle(node).display !== "none" && shown(node.parentElement); seen.set(node, own); return own;
    };
    const visible = (node) => shown(node) && view.getComputedStyle(node).visibility !== "hidden";
    const words = [page.body, ...all].filter(visible).flatMap((node) => [...bits(node).filter((one) => one.nodeType === 3).map((one) => clean(one.data)), ...(/^(input|textarea)$/.test(node.localName) && !/^(checkbox|radio|hidden)$/.test(node.type) ? [clean(node.value || node.getAttribute("placeholder"))] : [])]).filter(Boolean), text = words.join(" \n ");
    const long = text.length > LONG, old = board.frames.before.contentWindow.document.body, over = long ? new Map([...headingsOf(old), ...headingsOf(page.body)]) : null, room = !long ? 160 : groups.length <= 20 ? 50 : groups.length <= 40 ? 35 : 20;
    // A page under one heading: that it is in there says nothing.
    const whole_page = (node, spot) => over && !place(node) && new Set(over.values()).size === 1 && under(node) === spot;
    const under = (node) => { const head = over && node && over.get(node); return head ? quoted(ownText(head)) : null; };
    // Where the one thing with these words is, on either page: null when there is none, or more than one.
    const leaves = (root) => kept(root, "said leaves", () => { const by = new Map(); for (const node of root.querySelectorAll("*")) if (!kids(node).length) { const own = squash(textOf(node)); by.set(own, by.has(own) ? null : node); } return by; });
    const alone = (words, root) => leaves(root).get(squash(words)) || null;
    const spotOf = (node) => { const near = place(node) || under(node), own = label(node); return near ? "in " + near : own && !own.startsWith("beside") ? own : null; };
    const nodeOf = (change) => element(change, change.after ? "after" : "before");
    const owner = (n, properties) => groups.find((one) => (one.pairs[n] || []).some((property) => properties.includes(property))) || groups.find((one) => one.n.includes(n));

    // Warnings, each on the line it concerns.
    const faint = new Map(), loose = [], apart = [];
    for (const item of data.check || []) if (item.why.startsWith("Harder to read")) { const one = owner(item.n, ["Text color", "Background"]); if (one) faint.set(one, [...(faint.get(one) || []), item]); }
    for (const [one, items] of faint) {
      const span = (side) => { const sorted = items.map((item) => Number(item[side])).sort((a, b) => a - b); return sorted[0] === sorted.at(-1) ? String(sorted[0]) : sorted[0] + "-" + sorted.at(-1); };
      one.warn.push("harder to read: contrast " + span("from") + " -> " + span("to") + " (4.5 is the minimum), on " + unique(items.map((item) => item.what)).slice(0, 3).map((what) => quoted(what, 24)).join(", ") + (items.length > 3 ? " and more (" + items.length + " in all)" : ""));
    }
    for (const item of data.broke || []) {
      if (!clean(item.what).replace(/^[“”" ]+|[“”" ]+$/g, "")) continue;
      if (item.kind === "faint" && [...faint.values()].flat().some((other) => other.n === item.change)) continue;
      const line = quoted(item.what, 40) + ": " + item.says.replace(/→/g, "->"), one = item.change && owner(item.change, ["Text", "Font size", "Width", "Padding", "Font weight"]);
      // A change like the others, told as one: nothing here says whether it was meant.
      if (/^(unseen|outside)$/.test(item.kind)) { const fact = clean(item.what) + ": " + lower(item.says); if (one) one.hint.push(fact); else apart.push(fact); continue; }
      if (one) one.warn.push("it also broke something: " + line); else loose.push(line);
    }

    for (const [at, one] of groups.entries()) {
      const note = data.notes[at], changes = one.n.map((n) => by.get(n)), side = (change) => change.after || change.before, nodes = changes.map(nodeOf), many = changes.length;
      const texts = unique(changes.map((change) => clean(side(change).text)).filter(Boolean)), rows = note.rows, copy = rows.find((row) => row.text), name = note.title || "Text", rewritten = rows.some((row) => row.property === "Copy rewritten");
      let head = name + (many > 1 ? " x" + many : "");
      if (note.everywhere) {
        const used = unique(Object.values(one.pairs).flat()).sort(); head = name + " on " + (note.on || "").replace(/×/g, "x");
        if (name === "Colour" && used.length > 1) head += " (as " + used.map((property) => property.toLowerCase().replace(" color", "")).join(", ") + ")";
        // Shapes without words, such as the bars of a chart, are named by the words that go with them.
        const near = texts.length ? [] : unique(nodes.map(label).filter((words) => words && words.startsWith("for ")).map((words) => words.slice(4))); if (near.length) head += " (the " + (near.length === 1 ? "one" : near.length) + " that go" + (near.length === 1 ? "es" : "") + " with " + near.slice(0, 3).join(", ") + (near.length > 3 ? ", ..." : "") + ")";
      } else {
        if (texts.length && !copy && !rewritten && name !== "Column" && !(long && many > 1 && note.kind !== "changed")) { const said = texts.slice(0, 3).map((words) => quoted(words, 26)).join(", ") + (texts.length > 3 ? ", ..." : ""); head += " " + (many === 1 ? said : "(" + said + ")"); }
        if (note.inside) head += ", inside the " + note.inside.toLowerCase();
      }
      if (name === "Column" && texts.length) head = "Column " + quoted(texts[0], 26);
      const named = many === 1 && nodes[0] && ((copy && !long) || !texts.length || note.kind === "added" || note.kind === "removed" || changes.every((change) => change.move) || nodes[0].closest("td, th")) ? label(nodes[0]) : null; one.named = named;
      const spots = unique(nodes.map((node) => node && (place(node) || under(node)))), spot = spots.length === 1 && spots[0];
      if (spot && !["Sidebar", "Column"].includes(name) && squash(spot.replace(/^"|"$/g, "")) !== squash(texts.length === 1 ? texts[0] : "")) head += named && whole_page(nodes[0], spot) ? "" : ", in " + spot;
      if (named && !(spot && !whole_page(nodes[0], spot) && named.startsWith("in ")) && !(name === "Column")) head += ", " + named;
      // How many look-alikes did the same.
      let peers = null; one.some = null;
      if (nodes[0] && !copy && !rewritten && !note.everywhere && note.kind === "changed" && !changes.every((change) => keysOf(change).includes("Moved"))) {
        const [own] = nodes, up = own.parentElement, base = first(own), kind = (list) => unique(changes.map((change) => list(side(change)))).length;
        let alike = all.filter((node) => node.localName === own.localName && shown(node) && (base ? first(node) === base : !first(node) && node.parentElement && up && node.parentElement.localName === up.localName && first(node.parentElement) === first(up)));
        if (kind((it) => it.tag + "." + ((it.classes || [])[0] || "")) > 1) alike = kind((it) => it.tag) === 1 ? all.filter((node) => node.localName === own.localName && shown(node)) : [];
        if (alike.length > 1 && alike.length >= many) peers = alike.length;
        // Shapes in a drawing are not a set: that one of them changed says nothing. A switch has words beside it.
        if (peers > many && (own.ownerSVGElement || !clean(textOf(own.parentElement)))) peers = null; if (peers && many < peers) one.some = [many, peers];
        if (one.some && texts.length === 1 && many > 1 && alike.filter((node) => squash(textOf(node)) === squash(texts[0])).length === many) { head += " (every one with this text, " + many + " of " + peers + " in all)"; peers = null; }
      }
      one.peers = !peers ? "" : peers === many ? " (all " + peers + " like it)" : " (only " + many + " of " + peers + " like it)";
      // The values.
      const edge = rows.filter((row) => row.property === "Border").at(-1), corner = Math.max(0, ["top", "right", "bottom", "left"].indexOf(edge && edge.side)), gone = (row) => row.property === "Border" && [row.before, row.after].includes("0px"), bare = rows.some(gone);
      const said = rows.filter((row) => row.property !== "Copy rewritten" && !(bare && row.property === "Border color")).map((row) => {
        const property = [(row.property || "").toLowerCase().replace("color", "colour"), row.side || ""].filter(Boolean).join(" ");
        return row.text ? values(row) : row.before === undefined && row.after === undefined ? lower(clean(row.property)) : (property && !note.everywhere ? property + " " : "") + values(row, corner);
      });
      one.head = head; one.body = note.kind !== "changed" ? note.kind : said.join("; ") || "rewritten"; one.more = [];
      // Where it was put, so that nobody has to guess. What is placed by hand has no place in a row.
      if (note.kind === "added" && many === 1 && nodes[0] && nodes[0].parentElement && !/absolute|fixed/.test(nodes[0].ownerDocument.defaultView.getComputedStyle(nodes[0]).position)) {
        const row = kids(nodes[0].parentElement).filter((one) => clean(textOf(one))), at = row.indexOf(nodes[0]), next = at > 0 ? row[at - 1] : row[at + 1];
        if (at >= 0 && next && clean(textOf(next)).length <= 60) one.body += (at > 0 ? ", after " : ", first, before ") + quoted(textOf(next), 26);
      }
      if (long && many > 1 && note.kind !== "changed") {
        const all = changes.map((change, at) => "- " + (spots.length > 1 && (place(nodes[at]) || under(nodes[at])) ? "in " + (place(nodes[at]) || under(nodes[at])) + ": " : "") + quoted(side(change).text, 60 + room));
        if (all.length < MEMBERS + 3) one.more.push(...all); else one.more.push(...all.slice(0, MEMBERS), "- and " + (all.length - MEMBERS) + " more. compare.sh --json lists them all, with their numbers");
      }
      const change = changes[0], ran = change.words || {}, removed = ran.removed || [], added = ran.added || [];
      if (rewritten) one.more.push("was: " + cut(removed.join(" ... "), 420), "now: " + cut(added.join(" ... "), 420));
      if ((copy || rewritten) && change.words) {
        const [a, b] = [facts(removed), facts(added)], low = (list) => list.map((word) => word.toLowerCase()), minus = unique(a.filter((word) => !low(b).includes(word.toLowerCase()))), plus = unique(b.filter((word) => !low(a).includes(word.toLowerCase())));
        // A sentence said another way: what it still says is told, or it reads as new.
        const whole_was = facts([clean((change.before || {}).text)]), whole_now = low(facts([clean((change.after || {}).text)])), of_side = (side, fact) => counted([clean((change[side] || {}).text)], fact);
        if (many === 1 && (rewritten || removed.length > 1 || clean(removed[0]).split(" ").length > 3) && change.before && change.after) {
          one.both = unique(whole_was.filter((fact) => /\p{N}/u.test(fact) && whole_now.includes(fact.toLowerCase()) && of_side("before", fact).toLowerCase() === of_side("after", fact).toLowerCase()).map((fact) => of_side("after", fact)));
          const other = unique(whole_was.filter((fact) => /\p{N}/u.test(fact) && whole_now.includes(fact.toLowerCase()) && of_side("before", fact) !== of_side("after", fact) && [of_side("before", fact), of_side("after", fact)].every((words) => words !== fact)).map((fact) => of_side("before", fact) + " -> " + of_side("after", fact)));
          if (other.length) one.warn.push("facts changed: " + other.join(", "));
          if (one.both.length) one.hint.push("in both versions, so neither new nor changed: " + one.both.join(", "));
        }
        // Two times in one row that were in order, and are not now: it arrives before it leaves.
        const row_of = (node) => node && (node.closest("tr") || node.parentElement), clocks = (node) => { const all = node ? kids(node).map((one) => /^(\d{1,2}):(\d\d)$/.exec(clean(textOf(one)))).filter(Boolean).map((m) => [m[0], m[1] * 60 + +m[2]]) : []; return all; };
        const timed = many === 1 && /^\d{1,2}:\d\d$/.test(clean(change.after.text)), [first_two, now_two] = ["before", "after"].map((side) => (timed ? clocks(row_of(element(change, side))) : [])); if (many === 1 && first_two.length === now_two.length) for (let i = 1; i < now_two.length; i++) if ([now_two[i][0], now_two[i - 1][0]].includes(clean(change.after.text)) && now_two[i][1] < now_two[i - 1][1] && first_two[i][1] >= first_two[i - 1][1]) one.warn.push(now_two[i][0] + " now comes before the " + now_two[i - 1][0] + " to its left. In order until now, so it looks like a mistake");
        const said_in = (runs) => runs.join(" ").toLowerCase().match(/\p{L}{2,}/gu) || [], other_words = said_in(added);
        // "Up 1 point" -> "2 more than last week" is not 1 -> 2.
        if (minus.length && plus.length && squash(removed.join("")) === squash(change.before.text || "") && said_in(removed).length && other_words.length && !said_in(removed).some((word) => other_words.includes(word))) one.warn.push("another statement now, not the old one with a new number");
        else if (minus.length && plus.length) one.warn.push("facts changed: " + minus.join(", ") + " -> " + plus.join(", ")); else if (plus.length) one.hint.push("facts new in the words: " + plus.join(", ")); else if (minus.length) one.hint.push("facts gone from the words: " + minus.join(", "));
        // Things that changed places read as words that changed. Who went where, and who is gone, is worked out here.
        const [left, came] = [change.before.text, change.after.text].map(clean); let told = false;
        if (many === 1 && !rewritten && nodes[0] && left !== came && [left, came].every((words) => /\p{L}{3}/u.test(words) && words.split(" ").length < 5)) {
          const from = alone(came, old), to = alone(left, page.body), moved = from && alone(came, page.body) ? spotOf(from) : null, went = to && alone(left, old) ? spotOf(to) : null, here = spotOf(nodes[0]);
          if (moved || went) {
            const along = (spot, node) => { const row = label(node); return spot + (row ? ", " + row : ""); };
            told = true; one.body = [quoted(left, 60) + " out, " + quoted(came, 60) + " in", ...said.filter((words, at) => !rows[at].text)].join("; "); one.hint.push([went && quoted(left, 30) + (went === here ? " only moved along, still " + along(went, to) : " is now " + went), moved && quoted(came, 30) + (moved === here ? " only moved along, it was " + along(moved, from) : " came from " + moved.replace(/^in /, "")), !went && to && quoted(left, 30) + " is out of this place only, still " + along(spotOf(to), to), !from && quoted(came, 30) + " is new on the page"].filter(Boolean).join("; "));
            if (moved && !squash(text).includes(squash(left))) one.warn.push(quoted(left, 30) + " is gone: it now appears nowhere on the page. Ask with a ? line if that was meant");
          }
        }
        if (!told) if (!rewritten || clean(change.before.text).length < 30) for (const raw of removed) {
          const run = clean(raw).replace(/^[.,:;]+|[.,:;]+$/g, ""); if (run.length < 4 || run[0].toLowerCase() === run[0] || run.split(" ").length > 2 || /\d/.test(run)) continue;
          const word = re(`(?<!${W})${escaped(run)}`, "i"), still = added.some((words) => word.test(clean(words))) ? [] : unique(words.filter((words) => words.split(" ").length < 5 && word.test(words)));
          if (still.length) one.hint.push("the old word is still on the page: " + still.slice(0, 3).map((words) => quoted(words, 30)).join(", "));
        }
      }
      if (copy && !rewritten && nodes[0]) {
        // A word in bold is in the sentence of what it stands in.
        const whole = (node) => { while (node.parentElement && node.ownerDocument.defaultView.getComputedStyle(node).display === "inline" && bits(node.parentElement).some((one) => one.nodeType === 3 && clean(one.data))) node = node.parentElement; return node; };
        const [was, now] = ["before", "after"].map((side) => { const node = element(change, side); return node ? clean(textOf(whole(node))) : ""; }), after = around(now, added, room);
        // In a short page the sentence is said once, with the change inside: from the pieces alone agents made up others.
        const inside = [[was, copy.before], [now, copy.after]].some(([all, part]) => part && squash(all) !== squash(part)), one_line = inside && !long && many === 1 && was && now && was.length <= 240 && now.length <= 240 ? both(was, now) : "";
        if (one_line && !/^\[[^\]]*\]$/.test(one_line)) one.body = [one_line, ...said.filter((words, at) => !rows[at].text)].join("; ");
        // Where all of it is said already, there is nothing round it.
        else if (long || inside) one.where = after ? "now: " + after : "was: " + around(was, removed, room);
        one.spot = spot; one.brief = after ? "now: " + around(now, added, room, true) : "was: " + around(was, removed, room, true); one.same = long && many === 1 && !change.move && JSON.stringify([name, removed, added, rows]);
        // The words themselves are there to read.
        if (one.where) one.hint = one.hint.filter((words) => !/^facts (new in|gone from) the words/.test(words));
      }
      if (note.kind === "removed") {
        if (name === "Column") one.body += ', it held "' + texts.slice(1, 4).map((words) => cut(words, 20)).join('", "') + '"' + (texts.length > 4 ? ", ..." : "");
        if (texts.length && texts.every((words) => !re(`(?<!${W})${escaped(words)}(?!${W})`, "i").test(text))) one.warn.push(texts.length === 1 ? quoted(texts[0]) + " now appears nowhere on the page: ask with a ? line if that was meant" : "nothing it said appears anywhere on the page now: ask with a ? line if that was meant");
      }
      if (many === 1) for (const row of rows) if (gone(row) && ["top", "bottom", "left", "right"].includes(row.side)) {
        const end = ["top", "left"].includes(row.side) ? 0 : -1, at_end = (node) => node && node.parentElement && kids(node.parentElement).at(end) === node, [was, now] = [element(change, "before"), element(change, "after")];
        if (was && now && at_end(was) !== at_end(now)) one.hint.push("the border only follows the order: this one " + (at_end(was) ? "is not" : "is") + " " + (end === 0 ? "first" : "last") + " in its list now");
      }
    }
    // Two things that traded looks.
    const look = (it, a, b) => it.rows.filter((row) => row.color && row.property).map((row) => [row.property, row[a] || "", row[b] || ""].join("|")).sort().join("\n");
    const singles = groups.filter((it) => it.n.length === 1).map((it) => ({ it, mine: look(it, "before", "after"), back: look(it, "after", "before") }));
    for (const [at, { it: one, mine }] of singles.entries()) for (const { it: other, back } of mine ? singles.slice(0, at) : []) {
      if (mine !== back) continue;
      const called = (it) => { const own = clean((by.get(it.n[0]).after || {}).text); return own ? quoted(own, 24) : it.named ? "the one " + it.named : it.id; }; other.peers = "";
      one.hint.push(other.id + " and " + one.id + " traded colours exactly: what " + called(other) + " looked like, " + called(one) + " looks like now. One decision" + ([one, other].every((it) => !clean((by.get(it.n[0]).after || {}).text)) ? ". If they are switches, one went on and the other off" : ""));
    }
    for (const one of groups) {
      const ground = one.rows.find((row) => row.property === "Background");
      if (ground) {
        const [was, now] = ["before", "after"].map((side) => colour(ground[side])[0].split(" #")[0].replace("very ", "").replace("pale ", "").replace("dark ", ""));
        if (one.some && !one.warn.length && !one.hint.some((words) => words.includes("traded")) && was !== now) one.warn.push("only " + one.some[0] + " of " + one.some[1] + " like it changed colour, " + was + " to " + now + ". If the colour carries a meaning, that meaning changed");
        continue;
      }
      for (const row of one.rows) {
        if (!row.color || !(row.property || one.title || "").toLowerCase().replace("colour", "color").includes("border")) continue;
        const [a, b] = [colour(row.before)[1], colour(row.after)[1]]; if (!a || !b) continue; const [was, now] = [a, b].map((c) => 1.05 / (lit(c) + 0.05));
        if (now < was * 0.95 && now < 3) one.warn.push("the edge is fainter: contrast on white " + was.toFixed(1) + " -> " + now.toFixed(1) + " (3 is the minimum for a field or button edge)");
      }
    }
    for (const chart of data.charts || []) {
      const { before: a, after: b } = chart, sum = (list) => list.reduce((total, one) => total + one, 0), one = groups.find((it, at) => it.title === "Chart" || data.notes[at].inside === "Chart");
      if (a.length !== b.length || !a.length || !a.every(Boolean) || a.join() === b.join()) continue;
      const by = a.map((was, at) => b[at] / was), mid = [...by].sort((x, y) => x - y)[Math.floor(by.length / 2)], even = a.every((was, at) => Math.abs(b[at] - was * mid) <= Math.max(1.5, 0.03 * b[at])), list = (all) => "[" + all.join(", ") + "]";
      const says = "chart " + quoted(chart.name) + ": " + (even ? "every " + (chart.kind === "bars" ? "bar" : "point") + " " + (sum(b) > sum(a) ? "is taller" : "is shorter") + " by the same factor, x" + mid.toFixed(2) + ". The chart is drawn at another size; its data keeps the same shape" : "the " + chart.kind + " changed by different amounts, " + list(a) + " -> " + list(b) + ": the data itself may differ");
      if (one) (even ? one.hint : one.warn).push(says); else loose.push(says);
    }
    // A count of look-alikes says something only where nothing better explains the one that differs.
    const listed = (one) => [one.id + "  " + one.head + (one.hint.length ? "" : one.peers) + ": " + one.body, ...one.more, ...(one.where ? [one.where] : []), ...one.warn.map((words) => "! " + words), ...one.hint.map((words) => "= " + words)];
    // The same words changed the same way in several places: said once, with each place under it.
    const alike = new Map(); for (const one of groups) if (one.same) alike.set(one.same, [...(alike.get(one.same) || []), one]);
    const lines = groups.flatMap((one, order) => {
      const set = alike.get(one.same) || [one]; if (set[0] !== one || order >= MOST) return [];
      const own = set.length === 1 ? listed(one) : [set.map((it) => it.id).join(" ") + "  " + one.title + " x" + set.length + ", the same in each: " + one.body, ...set.map((it, at) => it.id + (it.spot ? " in " + it.spot : "") + ", " + (at ? it.brief : it.where)), ...unique(set.flatMap((it) => it.warn)).map((words) => "! " + words), ...unique(set.flatMap((it) => it.hint)).map((words) => "= " + words)];
      return own.map((line, at) => (at ? "     " + line : line));
    });
    if (groups.length > MOST) lines.push("... and " + (groups.length - MOST) + " more, " + groups[MOST].id + " to " + groups.at(-1).id + ". compare.sh --json lists them all, in this order, under notes");
    if (loose.length > MEMBERS) loose.push("and " + loose.splice(MEMBERS).length + " more like these. compare.sh --json lists them all, under check and broke");
    const heads = all.filter((node) => /^h[1-3]$/.test(node.localName) && shown(node)), top = heads.find((node) => node.localName === "h1"), title = page.querySelector("head > title");
    return { lines: [...lines, ...apart.map((words) => "= " + words)], loose, page: text, was: clean(textOf(old)), top: clean((top && textOf(top)) || (title && title.textContent)), parts: heads.filter((node) => node.localName !== "h1").map((node) => cut(ownText(node), 28)),
      groups: groups.map(({ id, title, quote, rows, n, pairs, warn, hint, both }) => ({ id, title, quote, rows, n, pairs, warn, hint, ...(both && both.length ? { both } : {}) })) };
  }

  // How the annotations came out: which run into each other, and every word of them.
  function laid(groups) {
    const boxes = [...document.querySelectorAll(".note-box")], words = (box) => { const out = [], walker = document.createTreeWalker(box, 4); for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.data.trim()) continue; const range = document.createRange(); range.selectNodeContents(node); out.push(...[...range.getClientRects()].filter((one) => one.width > 1 && one.height > 1)); } return out; };
    const at = boxes.map((box) => (box.closest(".window") ? [] : words(box))), clash = [];
    const called = (box) => { const n = (box.dataset.about || "").split(" ").map(Number), whole = groups.filter((one) => one.n.every((it) => n.includes(it))); return whole.length ? whole : groups.filter((one) => one.n.some((it) => n.includes(it))); };
    boxes.forEach((box, i) => boxes.slice(0, i).forEach((other, j) => { if (at[i].some((a) => at[j].some((b) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 3))) clash.push(...called(box), ...called(other)); }));
    // Not into each other, but past their own edge: into the next one, out of its tint, or off the picture.
    const runs = boxes.some((box, i) => { const own = box.getBoundingClientRect(), past = Math.max(own.right, ...at[i].map((one) => one.right)); return box.classList.contains("callout") && past > own.right + 2; });
    // Lines of somebody's own notes that stop at the edge, short of their thing.
    const short = [...document.querySelectorAll(".leaders circle")].filter((dot) => dot.dataset.open === "false" && boxes.some((box) => box.dataset.written === "true" && (box.dataset.about || "").split(" ").includes(dot.dataset.n))).length;
    return { runs, short, clash: groups.filter((one) => clash.includes(one)).map((one) => one.id), words: boxes.map((box) => box.textContent).join("\n") };
  }

  const shell = (path) => (/^[\p{L}\p{N}\/._+@%,~-]+$/u.test(path) ? path : "'" + path.replace(/'/g, "'\\''") + "'");
  // What was found, and how to say what it means.
  function found(data, seen, picture, small, how, note) {
    const count = seen.groups.length, ids = seen.groups.map((one) => one.id); if (!count) return "No visible difference.\n" + (data.truncated ? "The page is too large: some elements were not compared.\n" : "");
    const out = [count + " difference" + (count === 1 ? "" : "s") + (seen.top ? ' on "' + seen.top + '"' : "") + ". Picture, without your words yet: " + (small || picture)]; if (note) out.push(note);
    if (seen.parts.length) out.push("Parts of the page: " + seen.parts.slice(0, 8).join(", ") + (seen.parts.length > 8 ? ", ..." : ""));
    out.push("", ...seen.lines, ...seen.loose.map((words) => "! " + words));
    if (data.consequences) out.push("", "Not listed: " + data.consequences + " that only moved because of these.");
    if (data.truncated) out.push("", "The page is too large: some elements were not compared.");
    if ((seen.clash || []).length) out.push("", clash(seen.clash, picture, how));
    const warned = (seen.groups.find((one) => one.warn.length) || seen.groups.at(-1)).id, free = ids.filter((id) => id !== warned);
    return out.join("\n") + `

! = say something about it.  = is worked out for you; rely on it. ${seen.pictures ? "Nothing here can read a picture, or name what is on it: look at both, read what changed, and give each a title." : "The HTML files hold nothing more you need, and the picture shows only this."}

Now say what it means:
${how} ${shell(picture)} <<'END'
# HEADLINE: the whole change in one line, the most important thing first
${(free.length ? free : ids).slice(0, 2).join(" ")}: short title | what is different for the person using it
${warned}?: short title | what looks like a loss or a mistake, as a question, and what goes wrong if it is one
END
- Always write the # line: it is the title on the picture. If you ask something with ?, the # line says that first.
- One line per decision: join letters that are one decision (a b c:). Most changes are 2 to 4 lines.
- Name each thing that came, went or moved ("Lotte joins Tuesday", not "names reshuffled"). Say where it is or how big only as listed.
- Under 20 words each. The values are drawn for you, so leave them out.
- ?: is a check. It stands out on the picture, so use it 0 to 3 times: something lost, harder to read, broken, or done to
  only some of a set. "Does it still fit?" about everything is noise.
- You see what changed, never why. No reasons, no praise. Strikes, underlines and outlines on the picture are its own marks.
- A letter you skip keeps its values. \`hide x\` leaves x off.
${small ? "To check it after that, open " + small + "\nand not " + picture.split("/").at(-1) + ": it is the same picture for a quarter of the tokens.\n" : ""}`;
  }
  const clash = (ids, picture, how) => ids.join(" ") + ": these run into each other on the picture. " + how + " " + shell(picture) + " --stack draws before above after, with room for them";

  // ---- the agent's lines
  const REF = "(?:[a-z]{1,2}|\\d{1,4})", REFS = REF + "(?:(?:\\s*[,&+]\\s*|\\s+and\\s+|\\s+|\\s*-\\s*)" + REF + ")*", LINE = new RegExp("^\\[?(" + REFS + ")\\]?\\s*(\\?|:|\\)|=|—|–|\\||\\.(?=\\s))\\s*[:|]?\\s*(.*)$", "i");
  const span = (ids) => (ids.length ? ids[0] + (ids.length > 1 ? " to " + ids.at(-1) : "") : "none");
  function refs(text, known, where) {
    const { ids, numbers } = known, words = text.toLowerCase().replace(/\band\b/g, " ").replace(/\b([a-z]{1,2})\s*-\s*([a-z]{1,2})\b/g, (all, a, b) => (ids.includes(a) && ids.includes(b) ? ids.slice(ids.indexOf(a), ids.indexOf(b) + 1).join(" ") : all));
    return unique((words.match(new RegExp(REF, "g")) || []).map((one) => { if (ids.includes(one)) return one; if (/^\d/.test(one) && numbers.includes(Number(one))) return Number(one); return stop(where + ': there is no "' + one + '". The differences here are ' + span(ids) + "."); }));
  }
  // The letters at the start of a line whose rest says why: hide d, it only moved.
  function leading(text, known, where) {
    const all = (new RegExp("^\\[?(" + REFS + ")(?![a-z0-9])", "i").exec(text.trim()) || ["", text])[1], some = all.split(/[\s,&+]+/).filter((one) => one && one !== "and"), wrong = some.findIndex((one) => !/-/.test(one) && !known.ids.includes(one.toLowerCase()) && !known.numbers.includes(Number(one)));
    return refs(wrong > 0 ? some.slice(0, wrong).join(" ") : all, known, where);
  }
  // A sentence begins with a capital, unless its first word is a name of its own: iPhone, px, npm-run.
  const first_up = (text) => (/^[a-z]+(?=[\s,.:?!]|$)/.test(text) ? upper(text) : text);
  const empty = () => ({ headline: "", summary: "", items: [], hide: [], zoom: [], forget: [], clear: false, rest: "" });
  function parse(text, known) {
    const said = empty(); let last = null; const example = known.ids[0] || "a";
    text.replace(/^\uFEFF/, "").split(/\r?\n/).forEach((raw, at) => {
      const line = raw.trim(), where = "line " + (at + 1); if (!line) { last = null; return; } if (line.startsWith("```") || line === "END" || line === "EOF") return;
      let plain = line.replace(/^[-*•]\s+/, "").replace(/\*\*|`/g, "").trim(); const turned = /^\?\s*(?=\[?[a-z]{1,2}\b[^|]*:)/i.test(plain) ? plain.replace(/^\?\s*([^:|]*?)\s*:/, "$1?:") : plain; if (turned !== plain) plain = turned; let m = /^(#+|headline:|summary:|>)\s*(.*)$/i.exec(plain);
      if (m) {
        const body = m[2].trim().replace(/^headline:\s*/i, "").replace(/^(\?:?|check:)\s+(?=\S)/i, ""), kind = m[1].toLowerCase(); last = null;
        if (kind === "summary:" || kind === ">" || (kind[0] === "#" && said.headline)) said.summary = [said.summary, body].filter(Boolean).join(" ");
        else { const split = body.indexOf(" | "); said.headline = (split < 0 ? body : body.slice(0, split)).trim(); if (split >= 0 && body.slice(split + 3).trim()) said.summary = body.slice(split + 3).trim(); }
        return;
      }
      if (/^clear[.!]?$/i.test(plain)) { Object.assign(said, empty(), { clear: true }); last = null; return; }
      if ((m = /^(hide|zoom|clear)\b:?\s+(.*)$/i.exec(plain))) { const to = { hide: "hide", zoom: "zoom", clear: "forget" }[m[1].toLowerCase()]; said[to].push(...leading(m[2], known, where)); last = null; return; }
      m = LINE.exec(plain);
      // A sentence that ran on can start like a line: "by 4. Look again". Then it names nothing there is.
      if (m && last && !/[?:]/.test(m[2]) && !m[1].toLowerCase().split(/[\s,&+-]+/).every((one) => known.ids.includes(one) || known.numbers.includes(Number(one)))) m = null;
      if (m) {
        const check = m[2] === "?", body = m[3].trim(), split = /\s*\|\s*|\s+[—–]\s+/.exec(body);
        let [title, say] = split ? [body.slice(0, split.index), body.slice(split.index + split[0].length)] : body.length > 45 || /[.?]$/.test(body) ? ["", body] : [body, ""];
        if (!title && !say) stop(where + ': "' + line + '" says nothing. Write it as\n  ' + m[1] + ": short title | what it means");
        if (check && !(title + say).includes("?") && !/\b(check|confirm|verify|make sure|intended|meant)\b/i.test(title + say)) say = (say.replace(/[. ]+$/, "") + ". Was this intended?").replace(/^[. ]+/, "");
        last = { refs: refs(m[1], known, where), title: first_up(title.trim()), say: first_up(say.trim()), check }; said.items.push(last); return;
      }
      if (last) { last.say = (last.say + " " + plain).trim(); return; }
      stop(where + ': "' + cut(line, 60) + '" names no difference. Start it with the letters it is about:\n  ' + example + ": " + cut(line, 60) + "\nor with # if it is about the whole change.");
    });
    // A question is a check, whichever way it was written.
    for (const item of said.items) if (!item.check && /\?(?=\s|$)|\b(confirm|verify|check (that|whether|if|it|with|against))\b/i.test(item.say)) item.check = item.turned = true;
    if (!said.headline && !said.summary && !["items", "hide", "zoom", "forget"].some((key) => said[key].length) && !said.clear) stop("Nothing to draw. Send lines on stdin, such as\n  # the whole change in one line\n  " + example + ": short title | what it means");
    return said;
  }
  // A notes file as it always was, with letters where it names changes and "check": true for a check.
  function file(given, known) {
    const said = empty(), from = Array.isArray(given) ? { notes: given } : given; said.clear = true; said.headline = String(from.headline || ""); said.summary = String(from.summary || ""); said.rest = from.rest === "hide" ? "hide" : "";
    if (from.notes !== undefined && !Array.isArray(from.notes)) stop('"notes" is a list: {"notes": [{"changes": [' + (known.numbers[0] || 1) + '], "title": "...", "say": "..."}]}');
    for (const [at, note] of (from.notes || []).entries()) {
      const named = refs([].concat(note.changes ?? []).join(" "), known, "note " + (at + 1)); if (!named.length) stop("note " + (at + 1) + ' names no difference: "changes" takes letters (' + span(known.ids) + ') or numbers, such as "changes": ["' + known.ids[0] + '"]');
      if (note.hide === true) { said.hide.push(...named); continue; }
      const extra = note.title === "" ? { title: "" } : {}; for (const key of ["properties", "values", "closeUp"]) if (note[key] !== undefined) extra[key] = note[key];
      if (typeof extra.closeUp === "string") { const one = known.groups.find((it) => it.id === extra.closeUp.toLowerCase()); extra.closeUp = one ? one.n[0] : true; }
      said.items.push({ refs: named, ...(note.title !== undefined ? { title: String(note.title) } : {}), say: [note.say, note.ask].filter(Boolean).join(" "), check: note.check === true, ...(Object.keys(extra).length ? { extra } : {}) });
    }
    return said;
  }

  const speaks = (item) => Boolean(item.title || item.say || (item.extra && (item.extra.properties || item.extra.values !== undefined)));
  // Whether this item says something about a group: by its letter, or by the number of something in it.
  const about = (item, one) => item.refs.some((ref) => (typeof ref === "string" ? ref === one.id : one.n.includes(ref) && (!item.extra || !item.extra.properties || item.extra.properties.some((name) => (one.pairs[ref] || []).some((own) => own.toLowerCase() === String(name).toLowerCase().replace("colour", "color"))))));

  // Reads what came in, joins it to what was said before, and makes the notes the page takes. A later line replaces what
  // was said about its letters and nothing else.
  function read(text, state, plain) {
    const { groups } = state.look, known = { ids: groups.map((one) => one.id), numbers: state.data.changes.map((change) => change.n), groups }, was = state.said;
    if (!groups.length) stop("There are no differences to annotate.");
    const bare = text.replace(/^\uFEFF/, "").replace(/^\s*```\w*\s*$/gm, "").trim(); let said;
    if (!bare && plain && plain.again) said = empty();
    else if (/^(\{|\[\s*[{\]])/.test(bare)) { let given; try { given = JSON.parse(bare); } catch (error) { stop("The JSON does not parse: " + (plain && plain.wrong ? plain.wrong : error.message) + ". Plain lines work too:\n  a: short title | what it means"); } said = file(given, known); }
    else said = parse(text, known);
    let stayed = 0;
    if (was && !said.clear) {
      const now = new Set([...said.items.flatMap((item) => item.refs), ...said.hide, ...said.forget]), left = was.items.map((item) => ({ ...item, refs: item.refs.filter((ref) => !now.has(ref)) })).filter((item) => item.refs.length);
      stayed = bare ? left.length : 0; said.items = [...left, ...said.items]; const kept = new Set(said.items.flatMap((item) => item.refs));
      said.hide = unique([...was.hide.filter((ref) => !said.forget.includes(ref)), ...said.hide]).filter((ref) => !kept.has(ref)); said.zoom = unique([...was.zoom.filter((ref) => !said.forget.includes(ref)), ...said.zoom]); said.rest = said.rest || was.rest || "";
      if (!said.headline) { said.headline = was.headline; said.summary = said.summary || was.summary; }
    }
    const again = was && bare && !said.clear; delete said.clear; delete said.forget;
    if (state.look.pictures) for (const item of said.items) if (!item.title) stop(item.refs.join(" ") + ": needs a title. These are pictures, so nothing on them has a name:\n  " + item.refs.join(" ") + ": what it is | " + (item.say || "what is different"));
    // An edge that comes out the same once rounded is no question to put on a picture. What nobody spoke about is asked in the tool's own words. Hiding it is speaking about it.
    const asked = (said) => plain && plain.today ? [] : groups.filter((one) => said.rest !== "hide" && !said.hide.includes(one.id) && !said.items.some((item) => speaks(item) && about(item, one))).flatMap((one) => {
      const strong = one.warn.find((words) => !words.startsWith("facts") && !/contrast on white (\S+) -> \1 /.test(words)); if (!strong) return [];
      return [{ refs: [one.id], title: one.title || (one.quote ? "“" + one.quote + "”" : "This"), say: upper(strong.replace(/^it also broke something: /, "")) + ". Was this intended?", check: true, auto: true }];
    });
    // What the picture said already needs no second telling. With nothing new at all everything is said again.
    const auto = asked(said), key = (item) => JSON.stringify([item.refs, item.title || "", item.say, item.check]), before = new Set(again ? [...was.items, ...asked(was)].map(key) : []), old = [...said.items, ...auto].map((item, at) => at < stayed || before.has(key(item)));
    return { said, quiet: !bare, old, auto: auto.map((item) => item.refs[0]), items: [...said.items, ...auto], notes: { ...notes({ ...said, items: [...said.items, ...auto] }, state), ...(plain && plain.today ? {} : { once: [...said.items, ...auto].flatMap((item, at) => (item.refs.some((ref) => typeof ref === "string") ? [at] : [])) }) } };
  }

  function notes(said, state) {
    const { groups } = state.look, by = new Map(state.data.changes.map((change) => [change.n, change])), G = new Map(groups.map((one) => [one.id, one])), out = { notes: [] }; for (const key of ["headline", "summary"]) if (said[key]) out[key] = said[key];
    const numbers = (list) => unique(list.flatMap((ref) => (typeof ref === "number" ? [ref] : G.get(ref).n)));
    const zoomed = (list) => { const ref = said.zoom.find((one) => list.includes(one)); return ref === undefined ? undefined : numbers([ref])[0]; };
    const made = (item) => { const note = {}; if (item.title) note.title = item.title; if (item.say) note.say = item.auto ? item.say.replace(/ -> /g, " → ") : item.say; if (item.check) note.check = true; Object.assign(note, item.extra || {}); const zoom = zoomed(item.refs); if (zoom !== undefined && note.closeUp === undefined) note.closeUp = zoom; return note; };
    // Every note names whole groups: then every other group stays exactly as it was measured.
    if ([...said.items.flatMap((item) => item.refs), ...said.hide, ...said.zoom].every((ref) => typeof ref === "string") && !said.items.some((item) => item.extra && item.extra.properties)) {
      const at = (list) => list.map((id) => groups.indexOf(G.get(id)));
      for (const item of said.items) out.notes.push({ changes: numbers(item.refs), groups: at(item.refs), ...made(item) });
      for (const id of said.hide) out.notes.push({ changes: G.get(id).n, groups: at([id]), hide: true });
      for (const id of said.zoom) if (!said.items.some((item) => item.refs.includes(id)) && !said.hide.includes(id)) out.notes.push({ changes: [G.get(id).n[0]], groups: at([id]), closeUp: G.get(id).n[0] });
      if (said.rest) out.rest = said.rest; return out;
    }
    // Next to notes about single elements a group can only be said by its properties, as in any notes file.
    const cover = (list) => {
      const changes = numbers(list), pairs = new Set(), all = changes.flatMap((n) => keysOf(by.get(n)).map((key) => n + "|" + key));
      for (const ref of list) if (typeof ref === "number") for (const key of keysOf(by.get(ref))) pairs.add(ref + "|" + key); else for (const [n, keys] of Object.entries(G.get(ref).pairs)) for (const key of keys) pairs.add(n + "|" + key);
      return { changes, ...(all.every((pair) => pairs.has(pair)) || !pairs.size ? {} : { properties: unique([...pairs].map((pair) => pair.split("|")[1])).sort() }) };
    };
    for (const item of said.items) out.notes.push({ ...cover(item.refs), ...made(item) });
    if (said.hide.length) {
      // The page leaves out all or nothing, so what stays is written out with the name it had.
      out.rest = "hide"; const spoken = said.items.flatMap((item) => item.refs), hidden = numbers(said.hide);
      for (const one of groups) if (!said.hide.includes(one.id) && !spoken.includes(one.id) && !one.n.every((n) => hidden.includes(n) || spoken.includes(n))) { const zoom = zoomed([one.id]), title = (one.title || "") + (one.n.length > 1 ? " ×" + one.n.length : ""); out.notes.push({ ...cover([one.id]), ...(title ? { title } : {}), ...(zoom === undefined ? {} : { closeUp: zoom }) }); }
    } else for (const ref of said.zoom) if (!said.items.some((item) => item.refs.includes(ref))) out.notes.push({ changes: [numbers([ref])[0]], closeUp: true });
    if (said.rest) out.rest = said.rest; return out;
  }

  // ---- the agent's words against the measurements
  const UP = "larger|bigger|taller|wider|rounder|roomier|looser|increase[sd]?", DOWN = "smaller|shorter|narrower|tighter|sharper|squarer|denser|decrease[sd]?|reduced";
  const WHY = /\b(to (?:improve|enhance|increase|emphasi[sz]e|simplify|modernis?z?e|make (?:it|the|them)|better)|for (?:better|improved|clarity|consistency|a cleaner)|improv(?:es|ed|ing)|enhanc(?:es|ed|ing)|cleaner|more (?:modern|polished|professional))\b/i;
  function reread(said, state, old = []) {
    const { look: { groups, lines, loose, page } } = state, bad = [], shown = [...lines, ...loose].join("\n") + page + "\n" + (state.look.was || ""), known = squash(shown), nums = new Set((shown.replace(/,/g, "").match(/\d+(?:\.\d+)?/g) || []).map(Number));
    // A difference between the two sides of one value can be said too.
    const numbers = (text) => (clean(text).replace(/,/g, "").match(/\d+(?:\.\d+)?/g) || []).map(Number), written = state.data.changes.filter((change) => change.words).flatMap(({ words }) => { const [a, b] = [words.removed, words.added].map((runs) => numbers((runs || []).join(" ")).slice(0, 6)); return a.flatMap((x) => b.map((y) => Math.abs(x - y))); });
    nums.add(groups.length).add(state.data.changes.length); written.forEach((step) => step && nums.add(step));
    const steps = groups.flatMap((one) => one.rows).map((row) => { const [a, b] = [row.before, row.after].map((raw) => parseFloat((/^[\d.]+/.exec(String(raw || "0").trim()) || ["0"])[0]) || 0); return Math.abs(a - b); });
    const fair = (word) => { const v = Number(word.replace(/,/g, "").replace(/\.$/, "")); return (v <= 12 && Number.isInteger(v)) || nums.has(v) || known.includes(squash(word)) || steps.some((step) => step > 0 && Math.abs(step - v) < 0.06); };
    for (const [who, text, list] of [["the headline", said.headline, []], ["the summary", said.summary, []], ...said.items.filter((item, at) => !old[at]).map((item) => [item.refs.join(" "), (item.title || "") + " " + item.say, item.refs])]) {
      if (!state.look.pictures) for (const word of unique((text || "").match(re(`(?<![\\p{L}\\p{N}_#.])\\d[\\d,]*(?:\\.\\d+)?`, "g")) || [])) if (!fair(word)) bad.push(who + ': "' + word + '" is neither measured nor on the page');
      const rows = groups.filter((one) => list.includes(one.id)).flatMap((one) => one.rows), ways = (some) => unique(some.map(direction).filter(Boolean)), hues = ways(rows.filter((row) => row.color)), sizes = ways(rows.filter((row) => !row.color && !row.text));
      for (const [have, up, down, fits] of [[hues, "lighter|paler", "darker", rows.some((row) => row.property === "Text color") || !sizes.length], [sizes, UP, DOWN, true]]) for (const [way, wrong, right] of [[1, down, up], [-1, up, down]]) {
        const m = new RegExp("\\b(" + wrong + ")\\b", "i").exec(text || ""); if (fits && have.length === 1 && have[0] === way && m && !/\?/.test(text.slice(m.index)) && !new RegExp("\\b(" + right + ")\\b", "i").test(text)) bad.push(who + ': says "' + m[1] + '", but it was measured going the other way');
      }
      const why = WHY.exec(text || ""); if (why && !text.includes("?")) bad.push(who + ': "' + why[1] + '" is a reason or a verdict, which the files do not show. Say the effect, or ask');
    }
    return bad;
  }

  // The short names that came or went under these letters, where a note over several can lose them.
  const passed = (state, one, several) => {
    const { page, was = "" } = state.look, has = (text, words) => squash(text).includes(squash(words)), by = new Map(state.data.changes.map((change) => [change.n, change]));
    return one.n.flatMap((n) => { const { before, after } = by.get(n) || {}, [a, b] = [before, after].map((side) => clean((side || {}).text)), short = (text) => text && text.split(" ").length <= 4 && /\p{L}{3}/u.test(text); return a === b || (a && b && !several) ? [] : [...(short(b) && !has(was, b) ? [b] : []), ...(short(a) && !has(page, a) ? [a] : [])]; });
  };
  const SAID = /\b(label|text|word|words|wording|name|title|sentence)\b/i;
  const stems = (text) => (text || "").toLowerCase().match(/[\p{L}\p{N}]{4,}/gu)?.map((word) => word.slice(0, 5)) || [];

  // What the picture says now, and what is worth another line.
  function drawn(state, { said, auto, items, old = [], quiet = false }, laid, picture, small, how) {
    const { groups } = state.look, out = ["Drawn: " + picture], line = (item) => [item.title, item.say].filter(Boolean).join(" | "), kept = state.said && old.some(Boolean) ? items.filter((item, at) => old[at]) : [], same = Boolean(state.said) && !quiet && said.headline === state.said.headline && said.summary === state.said.summary;
    // The agent knows what it just wrote. Only what is on the picture without its asking is told.
    for (const item of items) if (item.auto && !kept.includes(item)) out.push("  added by the tool: ? " + line(item));
    if (kept.length || (same && said.headline)) out.push("  (kept from before: " + [...(same && said.headline ? ["the headline"] : []), ...kept.map((item) => item.refs.join(" "))].join(", ") + ")");
    const left = groups.filter((one) => !said.hide.includes(one.id) && !auto.includes(one.id) && !said.items.some((item) => speaks(item) && about(item, one)));
    if (left.length) out.push(said.rest === "hide" ? "  (left off: " + left.map((one) => one.id).join(" ") + ". Tell the person.)" : "  (values only: " + left.map((one) => one.id).join(" ") + ")"); if (said.hide.length) out.push("  (left off: " + said.hide.join(" ") + ". Tell the person.)");
    const bad = []; if (laid.clash.length) bad.push(clash(laid.clash, picture, how));
    const lost = items.filter((item) => item.say && !squash(laid.words).includes(squash(item.auto ? item.say.replace(/ -> /g, " → ") : item.say))); if (lost.length) bad.push(lost.map((item) => item.refs.join(" ")).join(", ") + ": no room for these words on the picture. Join letters, or hide what matters least");
    const told = quiet ? items.map(() => true) : old, fresh = auto.filter((id, at) => !told[said.items.length + at]); bad.push(...reread({ ...said, ...(same || quiet ? { headline: "", summary: "" } : {}) }, state, told)); if (fresh.length) bad.push(fresh.join(" ") + ": you said nothing about its !, so the tool asked for you. Fine to leave, or say it better");
    for (const [at, item] of said.items.entries()) {
      if (told[at]) continue;
      const who = item.refs.join(" "), count = item.say.split(/\s+/).filter(Boolean).length; if (count > 24) bad.push(who + ": " + count + " words. Under 20 gets read");
      if (item.turned) out.push("  (" + who + " asks something, so it is drawn as a check)");
    }
    if (!state.look.pictures) for (const [at, item] of said.items.entries()) {
      if (told[at]) continue;
      // New words inside a thing that also got rounder belong to the line about the words.
      const others = new Set(groups.filter((one) => !item.refs.includes(one.id)).flatMap((one) => passed(state, one, true)));
      const own = groups.filter((one) => item.refs.includes(one.id)), all = own.reduce((sum, one) => sum + one.n.length, 0), text = squash((item.title || "") + item.say), lost = all < 2 ? [] : unique(own.flatMap((one) => passed(state, one, own.length > 1))).filter((name) => !others.has(name) && !name.split(" ").some((word) => word.length > 2 && text.includes(squash(word))));
      if (lost.length) bad.push(item.refs.join(" ") + ": does not name " + lost.slice(0, 5).map((name) => quoted(name, 24)).join(", ") + ". Say what came and what went");
      const grew = /(?<!\b(?:no|any) )\b(longer|wider|bigger|larger|taller|narrower|smaller)\b/i.exec(item.title + " " + item.say); if (grew && own.length && own.every((one) => one.rows.length && one.rows.every((row) => row.text)) && !SAID.test(item.title + " " + item.say)) bad.push(item.refs.join(" ") + ': says "' + grew[1] + '", but only its words changed, not its size');
      // Said another way is not made shorter: the number is the same.
      const less = !grew && own.length === 1 && (own[0].both || []).length && !own[0].warn.some((words) => words.startsWith("facts changed")) && /(?<!\b(?:no|not|any) )\b(shorter|longer|sooner|faster|quicker|slower|cheaper|stricter)\b/i.exec(item.title + " " + item.say);
      if (less && !SAID.test(item.title + " " + item.say)) bad.push(item.refs.join(" ") + ': says "' + less[1] + '", but ' + own[0].both.join(" and ") + (own[0].both.length > 1 ? " are" : " is") + " the same in both versions. Say what else changed");
      // Letters written from memory land on the wrong thing: the words are then those of one nobody spoke about.
      const says = (one) => passed(state, one, true).find((name) => name.split(" ").every((word) => word.length < 3 || text.includes(squash(word)))), meant = own.length && !own.some(says) && left.find(says);
      if (meant) bad.push(item.refs.join(" ") + ": is about " + quoted(says(meant), 24) + ", and that is " + meant.id + ". Check your letters against the list");
    }
    // The words of the thing asked about, not of its place: "names change on Thursday" does not say that Jonas is gone.
    const asks = said.items.filter((item) => item.check), top = stems(said.headline + " " + said.summary), of = (item) => groups.filter((one) => item.refs.includes(one.id)), lost_of = (item) => of(item).flatMap((one) => [...one.warn.join(" ").matchAll(/“([^”]+)” is gone|"([^"]+)" is gone/g)].map((m) => m[1] || m[2]));
    if (said.headline && asks.length && !(same || quiet) && !asks.some((item) => { const gone = lost_of(item); return stems(gone.length ? gone.join(" ") : item.title + " " + of(item).map((one) => one.quote || "").join(" ")).some((stem) => top.includes(stem)); })) bad.push("the headline leaves out what you ask in " + asks[0].refs.join(" ") + "?. That matters most: # say it first");
    const checks = said.items.filter((item) => item.check).length; if (checks > 3 && told.some((one) => !one)) bad.push(checks + " checks. More than 3 and none stands out: keep what is a loss or looks like a mistake"); if (!said.headline && !state.said) bad.push("no headline yet: # the whole change in one line");
    return [...out, ...(bad.length ? ["Worth fixing. Send only the lines that change, once:", ...bad.slice(0, 6).map((words) => "  " + words)] : ["Done. Checked: nothing overlaps and all your words are there in full."]), ...(small ? ["To look at it, open " + small + ", not the full-size one"] : [])].join("\n") + "\n";
  }

  return { look, laid, found, read, drawn, letter, clean };
})();

// ---- in the page
// What list.sh and annotate.sh put in the page: where things are, what was measured before, and the lines that came
// in. What there is to say goes back into it, and screenshot.sh hands it to them.
window.diffAnythingWords = (() => {
  const slot = (id) => document.getElementById("diff-anything-" + id), root = document.documentElement;
  const set = Object.fromEntries(slot("words").textContent.trim().split("\n").map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]));
  const state = JSON.parse(slot("state").textContent) || null, text = slot("heard").textContent.replace(/^\n/, "").replace(/<\\\/(script)/gi, "</$1");
  // Neither may close the tag it is in.
  const write = (says, next) => { slot("said").textContent = says.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;"); if (next) slot("state").textContent = "\n" + JSON.stringify(next).replace(/[<>&\u2028\u2029]/g, (one) => "\\u" + one.charCodeAt(0).toString(16).padStart(4, "0")) + "\n"; };
  let heard = null, stopped = false;
  const listen = () => {
    try {
      let wrong = null; if (/^\s*(\{|\[\s*[{\]])/.test(text)) try { JSON.parse(text); } catch (error) { wrong = error.message; }
      heard = Words.read(text, state, { again: !text.trim(), wrong });
    } catch (error) { if (!error || !error.stop) throw error; stopped = true; write(error.stop); root.dataset.diffAnything = "unheard"; }
  };
  const style = (css) => document.head.append(Object.assign(document.createElement("style"), { textContent: css }));
  // Callouts whose values run on past their own edge, into the next: here those wrap.
  const ROOM = `
  .note-box.callout .note-rows .note-row, .note-box.callout .note-rows .note-row > .prop { min-width: 0; max-width: 100%; flex-shrink: 1; white-space: normal; }
  .note-box.callout .note-rows .note-row > .note-pair { flex: 0 1 auto; }`;
  // A check stands out before anything is read: a tint of its own round it, a question mark, and its line in the same colour.
  const CHECKS = `
  :root { --check: #b45309; --check-tint: #fff4e0; --check-edge: #f3d3a2; --check-paper: #fff; }
  :root[data-dark] { --check: #fbbf24; --check-tint: rgba(251, 191, 36, .14); --check-edge: rgba(251, 191, 36, .42); --check-paper: #1c1500; }
  .note-box[data-check] { z-index: 0; }
  .plain-list .note-box[data-check] { position: relative; }
  .note-box[data-check]::before { content: ""; position: absolute; z-index: -1; inset: -6px -7px -6px -8px; border-radius: min(8px, var(--radius)); background: var(--check-tint); box-shadow: inset 0 0 0 1px var(--check-edge); }
  .note-box[data-check] .note-title::before { content: "?"; display: inline-block; width: 16px; height: 16px; margin-right: 6px; border-radius: 50%; background: var(--check); color: var(--check-paper); font: 700 11.5px/16px var(--sans); text-align: center; vertical-align: top; margin-top: 1.5px; }
  .leaders path[data-check] { stroke: var(--check); }
  .leaders circle[data-check] { fill: var(--check); }`;
  const REACHED = `
  path.reached { stroke: var(--dot) !important; } path.reached[data-check] { stroke: var(--check) !important; } circle.reached { stroke: var(--paper); stroke-width: 1.5px; }`;
  // Opened again as it was listed, with nothing said yet, it stays as it is.
  if (state && (state.said || text.trim())) listen();
  style(ROOM + (heard ? CHECKS + REACHED : ""));

  // The engine's own notes name single changes. These name whole groups, so what is said takes the values of its groups
  // and nothing else, and every other group stays exactly as it was measured.
  const saying = ["title", "say", "ask", "properties", "values", "check", "hide"], silent = (item) => item.closeUp !== undefined && !saying.some((key) => item[key] !== undefined);
  // One element that two notes are about has each of its values in one of them: where its letter was named, or else the first.
  const once = (out, lettered, result) => {
    const by = new Map(result.changes.map((change) => [change.n, change])), taken = new Set(), notes = out.filter((note) => note.written);
    const cells = (note, row) => note.changes.filter((n) => row.text || row.before === undefined || (by.get(n).details || []).some((one) => one.property === row.property && one.before === row.before && one.after === row.after)).map((n) => [n, row.text ? "Text" : row.property, row.before, row.after].join("|"));
    for (const first of [true, false]) notes.forEach((note, at) => {
      if (Boolean(lettered[at]) !== first) return;
      note.rows = note.rows.filter((row) => { const own = cells(note, row), left = own.filter((cell) => !taken.has(cell)); own.forEach((cell) => taken.add(cell)); return left.length || !own.length; });
    });
  };
  // Two notes about things that changed alike: the values are in the first that has words of its own to go with them.
  const alike = (notes) => { const seen = new Set(); for (const note of notes) note.rows = note.rows.filter((row) => { if (row.text) return true; const key = JSON.stringify([row.property || note.title, row.side, row.before, row.after]), again = seen.has(key); seen.add(key); return !again || !(note.title || note.say); }); };
  const notes = (result, written, options) => {
    const known = new Set(result.changes.map((change) => change.n)), items = written.notes || [];
    if (!items.every((item) => item.groups)) {
      const out = DiffAnything.notes(result, written, options), said = items.filter((item) => !silent(item) && (item.changes || []).some((n) => known.has(Number(n))));
      out.filter((note) => note.written).forEach((note, at) => { if (said[at] && said[at].check) note.check = true; });
      if (written.once) { once(out, said.map((item) => written.once.includes(items.indexOf(item))), result); alike(out.filter((note) => note.written)); }
      return out;
    }
    const measured = result.notes, taken = new Set(), out = [];
    for (const given of items) {
      const own = given.groups.map((at) => now.get(at)), item = { ...given, groups: own, changes: silent(given) ? given.changes : [...new Set(own.flatMap((at) => measured[at].changes))] };
      // Only a choice of close-up, in no words: the group keeps the annotation it was measured to have.
      if (silent(item)) { for (const at of item.groups) measured[at].closeUp = item.closeUp; continue; }
      const groups = item.groups.map((at) => measured[at]), rows = [], titles = new Set(groups.map((group) => group.title)), kinds = new Set(groups.map((group) => group.kind));
      // Said about twice, its values are given once.
      for (const at of item.groups) if (!taken.has(at)) for (const row of measured[at].rows) {
        const named = row.property || (groups.length === 1 && item.title === undefined) ? row : { ...row, property: measured[at].title };
        if (!rows.some((other) => JSON.stringify(other) === JSON.stringify(named))) rows.push(named);
      }
      for (const at of item.groups) taken.add(at);
      if (item.hide) continue;
      const say = [item.say, item.ask].filter(Boolean).join(" ");
      out.push({ ...(groups.length === 1 && item.title === undefined ? groups[0] : {}),
        kind: kinds.size === 1 ? groups[0].kind : "changed",
        title: item.title !== undefined ? String(item.title) : titles.size === 1 ? groups[0].title : "",
        ...(say ? { say } : {}), ...(item.values === false && rows.length ? { unshown: rows.length } : {}), rows: item.values === false ? [] : rows,
        changes: item.changes, written: true, ...(item.check ? { check: true } : {}), ...(item.closeUp !== undefined ? { closeUp: item.closeUp } : {}) });
    }
    if (written.once) alike(out);
    return out.concat(written.rest === "hide" ? [] : measured.filter((group, at) => !taken.has(at)));
  };
  // The page is read more than once, and has to be the same each time. What changes over time is taken to its end, and
  // what scripts still do gets the time to come to rest: as long as something changes, up to two seconds.
  const still = async (views) => {
    for (const view of views) (view.document.head || view.document.documentElement).append(Object.assign(view.document.createElement("style"), { textContent: "*, *::before, *::after { transition: none !important; }" }));
    const wait = (time) => new Promise((done) => setTimeout(done, time)), seen = () => views.map((view) => [...view.document.querySelectorAll("*")].map((node) => { const box = node.getBoundingClientRect(); return [box.x, box.y, box.width, box.height].map(Math.round).join(); }).join("|")).join("\n");
    await wait(300); let last = seen(), calm = 0; for (let n = 0; n < 17 && calm < 2; n += 1) { await wait(100); const now = seen(); calm = now === last ? calm + 1 : 0; last = now; }
  };

  // A page that moves by itself can come out a little otherwise the second time. Then each group is looked for by what
  // it is, and by its place in the list only where that says the same.
  const print = (notes) => notes.map((note) => [note.title, note.kind, note.quote || "", note.changes, note.rows.map((row) => row.property || row.after)]);
  let now = null;
  const same = (result) => {
    if (!state || state.pictures) return true;
    const fresh = print(result.notes), left = new Set(fresh.keys()), found = new Map(), old = state.print;
    for (const parts of [[0, 1, 2, 3, 4], [0, 1, 2, 4], [0, 1, 3], [0, 1, 2]]) old.forEach((one, at) => {
      if (found.has(at)) return; const like = [...left].filter((other) => parts.every((part) => JSON.stringify(fresh[other][part]) === JSON.stringify(one[part])));
      const own = like.includes(at) ? at : like.length === 1 ? like[0] : -1; if (own >= 0) { found.set(at, own); left.delete(own); }
    });
    now = found; const items = (heard && heard.notes.notes) || [];
    return items.every((item) => (item.groups ? item.groups.every((at) => found.has(at)) : JSON.stringify(fresh) === JSON.stringify(old)));
  };

  // Called when the page is drawn: what the picture says now, and what is worth another line.
  const finish = (data) => {
    if (!state) {
      const seen = pictures ? { ...pictures.seen, ...Words.laid([]) } : ((look) => ({ ...look, ...Words.laid(look.groups) }))(Words.look(data));
      const { clash, runs, short, words, ...look } = seen;
      write(Words.found(data, seen, set.picture, set.small, set.how, set.note), { ...(pictures ? { pictures: true } : { print: print(data.notes) }), data: { changes: pictures ? pictures.changes : data.changes }, look }); return;
    }
    if (!heard) return write("Drawn: " + set.picture + "\nTo look at it, open " + set.small + ", not the full-size one\n");
    const laid = Words.laid(state.look.groups); write(Words.drawn(state, heard, laid, set.picture, set.small, set.how), { ...state, said: heard.said });
  };

  // ---- two pictures: what read-pictures.js found, listed by where it is, and drawn with the names the agent gives it
  const pictures = set.pictures ? (() => {
    const holder = document.querySelector("script[data-changes]"), list = JSON.parse(holder.textContent), all = list.changes, size = [list.size.width, list.size.height], safe = (words) => words.replace(/&/g, "&amp;").replace(/</g, "&lt;");
    const place = (at) => {
      const third = (middle, whole, names) => names[Math.min(2, Math.floor((middle / Math.max(1, whole)) * 3))], down = third(at.top + at.height / 2, size[1], ["top", "middle", "bottom"]), across = third(at.left + at.width / 2, size[0], ["left", "", "right"]);
      return (at.width > size[0] * 0.6 ? down : (down + " " + across).trim()) + ", " + Math.round(at.left) + " px from the left and " + Math.round(at.top) + " px down, " + Math.round(at.width) + " x " + Math.round(at.height);
    };
    const groups = [], lines = all.map((change, at) => {
      const id = Words.letter(at), hint = change.hint || "changed";
      // Nothing here can read, and a number that changed is easy to miss.
      const read = /looks different|new colour|new background|another size/.test(hint) ? " (compare every word and number in it, one by one: one can have changed along with the look)" : /other words/.test(hint) ? " (read every word and number there, in both)" : /new, /.test(hint) ? " (read what it says)" : "";
      const measured = Object.entries(change.measurements || {}).filter(([, value]) => value && typeof value === "object").map(([name, value]) => name.toLowerCase() + " " + (value.from ?? "none") + " -> " + (value.to ?? "none"));
      groups.push({ id, title: hint, rows: [], n: [at + 1], pairs: {}, warn: [], hint: [] });
      return id + "  " + place(change.whereAfter || change.whereBefore) + ": " + [hint + read, ...measured].join("; ");
    });
    const seen = { pictures: true, lines, loose: list.warnings || [], page: "", top: "", parts: [], groups };
    // One box round all of these. Apart, that box has other things in it, and a line to its edge would end at one of
    // those: it then goes to the one it can get to most easily, the furthest right.
    const spot = (boxes) => {
      const own = boxes.filter(Boolean); if (!own.length) return undefined;
      const left = Math.min(...own.map((one) => one.left)), top = Math.min(...own.map((one) => one.top)), whole = { left, top, width: Math.max(...own.map((one) => one.left + one.width)) - left, height: Math.max(...own.map((one) => one.top + one.height)) - top }, area = (one) => one.width * one.height;
      return area(whole) <= own.reduce((sum, one) => sum + area(one), 0) * 1.6 ? whole : own.reduce((best, one) => (one.left + one.width > best.left + best.width || (one.left + one.width === best.left + best.width && one.top < best.top) ? one : best));
    };
    const told = [], checks = [], taken = new Set(), name = (wanted) => { for (let n = 1; ; n += 1) { const one = n === 1 ? wanted : wanted + " (" + n + ")"; if (!told.some((change) => change.name === one)) return one; } };
    for (const note of heard ? heard.notes.notes : []) {
      const members = (note.changes || []).map((n) => n - 1).filter((at) => !taken.has(at)); if (note.title === undefined && !note.hide) continue;
      members.forEach((at) => taken.add(at)); if (note.hide || !members.length) continue;
      const its = members.map((at) => all[at]), one = JSON.parse(JSON.stringify(its[0]));
      if (its.length > 1) {
        for (const side of ["whereBefore", "whereAfter"]) { const box = spot(its.map((change) => change[side])); if (box) one[side] = box; else delete one[side]; }
        one.marks = Object.fromEntries(["before", "after"].map((side) => [side, its.flatMap((change) => (change.marks && change.marks[side]) || [])]));
        for (const change of its.slice(1)) for (const [key, value] of Object.entries(change.measurements || {})) (one.measurements ||= {})[key] ??= value;
        if (its.some((change) => change.kind !== one.kind)) one.kind = "changed";
      }
      one.name = name(note.title || ""); if (note.say) one.comment = note.say; if (note.check) checks.push(one.name); told.push(one);
    }
    if (!heard || heard.said.rest !== "hide") all.forEach((change, at) => { if (!taken.has(at)) told.push({ ...change, name: name((change.hint || "changed").replace(/^./, (one) => one.toUpperCase())) }); });
    holder.textContent = JSON.stringify({ ...list, changes: told }).replace(/<\//g, "<\\/");
    const labels = (set.labels || "Before,After").split(","), stack = set.layout === "stack" || (set.layout !== "side" && size[0] / (list.size.scale || 1) > 640), wide = Math.round(size[0] / (list.size.scale || 1)), width = Math.min(wide, stack ? 760 : 360), main = document.querySelector("main");
    const view = (id, side) => '<figure><figcaption>' + safe((labels[side] || "").trim()) + '</figcaption><diff-view of="' + id + '" id="view-' + id + '" width="' + width + '"></diff-view></figure>', callouts = '<diff-callouts on="view-now"></diff-callouts>';
    main.innerHTML = stack ? view("now", 1) + callouts + view("was", 0) : view("was", 0) + view("now", 1) + callouts;
    main.style.gridTemplateColumns = (stack ? "" : width + "px ") + width + "px 330px"; document.body.style.width = width * (stack ? 1 : 2) + 330 + 48 + (stack ? 0 : 24) + 64 + "px";
    const top = heard ? heard.notes : {}; if (top.headline || top.summary) main.insertAdjacentHTML("beforebegin", "<header>" + (top.headline ? "<h1>" + safe(top.headline) + "</h1>" : "") + (top.summary ? "<p>" + safe(top.summary) + "</p>" : "") + "</header>");
    return { seen, changes: all.map((change, at) => ({ n: at + 1 })), checks };
  })() : null;
  // Two alike have nothing for a page of parts to draw.
  if (pictures && !pictures.changes.length) { stopped = true; write(Words.found({}, { groups: [] })); root.dataset.diffAnythingPage = "1x1"; root.dataset.diffAnything = "ready"; }

  return { stopped, notes, same, still, finish, written: heard && heard.notes, checks: pictures ? pictures.checks : [], loose: () => { stopped = true; write("The page came out otherwise than when it was listed, so the letters may mean something else now. Something on it moves or changes by itself. Run list.sh again, and annotate that."); root.dataset.diffAnything = "unheard"; } };
})();
