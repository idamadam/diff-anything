// What is said to the agent, and what the agent says back: the list with its ! and = lines, the short lines that
// come in, the notes the page takes, and the check of the agent's words against what was measured. `look` runs in
// the finished compare page, where every element can be asked; the rest runs by itself. Wordings were tried on small
// models: change them only with a new trial.
globalThis.Words = (() => {
  // A word character in any language, as \w is only for English.
  const W = "[\\p{L}\\p{N}_]", re = (source, flags = "") => new RegExp(source, "u" + flags), escaped = (text) => text.replace(/[.*+?^${}()|[\]\\\/]/g, "\\$&");
  const clean = (text) => String(text ?? "").replace(/\s+/g, " ").trim(), squash = (text) => String(text ?? "").replace(/\s+/g, "").toLowerCase(), unique = (list) => [...new Set(list)];
  const cut = (text, most = 36) => { const flat = clean(text), all = [...flat]; if (all.length <= most) return flat; const head = all.slice(0, most).join(""), at = head.lastIndexOf(" "); return (at < 0 ? head : head.slice(0, at)).replace(/[ ,.;:]+$/, "") + "..."; };
  const upper = (text) => text.slice(0, 1).toUpperCase() + text.slice(1), lower = (text) => text.slice(0, 1).toLowerCase() + text.slice(1), quoted = (text, most) => '"' + cut(text, most) + '"';
  const stop = (says) => { throw { stop: says }; };
  const letter = (at) => (at > 25 ? letter(Math.floor(at / 26) - 1) : "") + String.fromCharCode(97 + (at % 26));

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
  // Asked of the same thing for every change: each answer is kept for as long as its page is as it is. See dom.js.
  const kids = (node) => G$kept(node, "said kids", () => node.children.filter((one) => !ours(one)));
  const bits = (node) => node.childNodes.filter((one) => one.nodeType === 3 || (one.nodeType === 1 && !ours(one)));
  const textOf = (node) => G$kept(node, "said text", () => (LEFT_OUT.test(node.localName) ? "" : bits(node).map((one) => (one.nodeType === 3 ? one.data : textOf(one))).join(" ")));
  const ownText = (node) => clean(bits(node).filter((one) => one.nodeType === 3).map((one) => one.data).join(" ")) || clean(textOf(node));
  const upFrom = (node) => { const out = []; for (let at = node.parentElement; at; at = at.parentElement) out.push(at); return out; };
  const first = (node) => (node.getAttribute("class") || "").split(/\s+/).filter(Boolean)[0] || "";
  const place = (node) => {
    if (/^t[dh]$/.test(node.localName)) {
      // The header over it, as it is drawn: a cell can be wider than one column.
      const table = node.closest("table"), head = table && table.rows[0], box = node.getBoundingClientRect(), middle = box.left + box.width / 2;
      const over = head && head !== node.parentElement && (head.closest("thead") || head.cells.some((cell) => cell.localName === "th")) && head.cells.find((cell) => { const one = cell.getBoundingClientRect(); return one.left <= middle && one.right >= middle; });
      if (over && clean(textOf(over))) return "column " + quoted(textOf(over));
      if (head === node.parentElement && clean(textOf(node))) return "column " + quoted(textOf(node));
    }
    const path = [node, ...upFrom(node)];
    for (const up of path.slice(1)) {
      const tag = up.localName;
      if (/^h[1-6]$/.test(tag)) return "the heading " + quoted(ownText(up));
      if (tag === "nav") return "the navigation"; if (tag === "aside") return "the sidebar"; if (tag === "footer") return "the footer"; if (tag === "body" || tag === "html") return null;
      // Only a heading that sits directly in this one, or alone in its top strip, names it.
      const heads = G$kept(up, "said heads", () => kids(up).flatMap((one, at) => {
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
    if (/^t[dh]$/.test(node.localName)) { const cells = up.cells || [], [head] = cells; if (cells.every((one) => one.localName === "th")) return null; const same = up.parentElement ? kids(up.parentElement).filter((row) => row.cells && row.cells[0] && squash(textOf(row.cells[0])) === squash(textOf(head))).length : 1, more = same > 1 && cells[1] && cells[1] !== node ? " " + textOf(cells[1]) : ""; return head && head !== node && clean(textOf(head)) ? "row " + quoted(textOf(head) + more, 30) : null; }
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

  // ---- what did not change, and may have had to. Agents opened both files to look for this, more than for anything else.
  // Facts only: words that are still there, things that looked alike and no longer do, sums that held and now don't.
  // Everything is looked up in lists made in one walk of each page, so a long page with many changes stays quick.
  const MONEY = /^[-+\u2212]?\s*[£$€¥]?\s*(\d{1,3}(?:[, ]\d{3})+|\d+)(\.\d+)?\s*(?:[£$€%]|[a-z]{1,3})?$/i, amount = (text) => { const m = MONEY.exec(clean(text)); return m ? Number(m[1].replace(/[, ]/g, "") + (m[2] || "")) : null; };
  const near = (a, b) => Math.abs(a - b) < 0.006, NAMED = ["alt", "title", "aria-label", "placeholder"];
  const pieces = (root) => {
    const texts = [], numbers = [], names = [];
    const walk = (node, path) => {
      if (LEFT_OUT.test(node.localName)) return; const own = path + ">" + node.localName + (first(node) ? "." + first(node) : "");
      for (const name of NAMED) if (node.getAttribute(name)) names.push({ node, name, text: clean(node.getAttribute(name)) });
      const said = clean(bits(node).filter((one) => one.nodeType === 3).map((one) => one.data).join(" ")); if (said) texts.push({ node, text: said });
      const value = said && !kids(node).length ? amount(said) : null; if (value !== null) numbers.push({ node, value, text: said, path: own + (/^t[dh]$/.test(node.localName) ? "#" + kids(node.parentElement).indexOf(node) : "") });
      for (const one of kids(node)) walk(one, own);
    };
    walk(root, ""); return { texts, numbers, names };
  };
  // Sums that a page's own numbers make: a column and its total, a row's product, two that make a third, a share of one.
  function sums(found) {
    const out = new Map(), { numbers } = found; if (numbers.length > 600) return out;
    const called = (one) => { const row = one.node.closest("tr"), before = one.node.previousElementSibling, up = one.node.parentElement; return cut(row ? textOf(kids(row)[0]) : before ? textOf(before) : up && up.previousElementSibling && !clean(textOf(up)).replace(one.text, "").trim() ? textOf(up.previousElementSibling) : up ? textOf(up).replace(one.text, "") : "", 30); };
    const names = out.names = new Map(numbers.map((one) => [one, called(one)])), coin = (one) => (/[£$€¥%]/.exec(one.text) || [""])[0], sure = (total, parts) => /[£$€¥]|\d[.,]\d/.test(total.text) || total.value >= 200 || parts.length > 4, add = (key, parts, total, holds, says) => { if (sure(total, parts) && parts.every((one) => coin(one) === coin(total) || (one.value === parts[0].value && parts.length === 2 && coin(parts[1]) === coin(total))) && !out.has(key)) out.set(key, { parts, total, holds, says }); };
    const spelt = (all) => (all.length < 7 ? all.map((one) => one.text).join(" + ") : "the " + all.length + " numbers from " + all[0].text + " down to " + all.at(-1).text);
    const columns = new Map(); for (const one of numbers) { const table = one.node.closest("table"), key = (table ? "table " : "") + one.path; if (!columns.has(key)) columns.set(key, []); columns.get(key).push(one); }
    for (const [key, all] of columns) {
      if (all.length < 2 || all.length > 200) continue; const sum = (list) => list.reduce((total, one) => total + one.value, 0), plain = all.some((one) => one.value > 9);
      if (!plain) continue;
      if (all.length > 2) { const last = all.at(-1); add("last " + key, all.slice(0, -1), last, near(sum(all.slice(0, -1)), last.value), () => spelt(all.slice(0, -1))); }
      const whole = sum(all); for (const total of numbers) if (!all.includes(total) && total.value > 9 && names.get(total)) add("all " + key + "=" + names.get(total) + total.path, all, total, near(whole, total.value), () => spelt(all));
    }
    const groups = new Map(); for (const one of numbers) { let up = one.node.closest("tr") || one.node.parentElement; for (const tag = one.node.closest("tr") ? 0 : 1, stop = 0; tag > stop && up.parentElement && numbers.filter((it) => up.contains(it.node)).length < 2 && up.localName !== "body"; ) up = up.parentElement; if (!groups.has(up)) groups.set(up, []); groups.get(up).push(one); }
    let at = 0; for (const [up, all] of groups) {
      at++; if (all.length < 3 && !(all.length === 2)) continue; if (all.length > 9) continue; const table = up.localName === "tr", spot = table ? "row " + cut(textOf(kids(up)[0]), 30) : first(up) + names.get(all[0]);
      for (let c = 0; c < all.length; c++) for (let a = 0; a < c; a++) {
        for (let b = a + 1; b < c; b++) for (const [sign, value] of [["×", all[a].value * all[b].value], ["+", all[a].value + all[b].value]]) if (all[a].value > 1 && all[b].value > 1 && all[c].value > 9) add([spot, sign, a, b, c].join("|"), [all[a], all[b]], all[c], near(value, all[c].value), () => all[a].text + " " + sign + " " + all[b].text);
        // VAT at 20%: a share that its own words name.
        const share = /(\d+(?:\.\d+)?)\s?%/.exec(names.get(all[c]) || ""); if (share && all[a].value > 9) add([spot, "%", a, c].join("|"), [all[a]], all[c], near(all[a].value * share[1] / 100, all[c].value), () => share[0] + " of " + all[a].text);
      }
    }
    return out;
  }
  const topics = (text) => new Set((clean(text).toLowerCase().match(/\p{L}{4,}/gu) || []).filter((word) => !/^(with|from|that|this|your|have|will|into|than|then|when|each|page|days?|hours?|column|beside|last|year|month|monthly|yearly|week|quarter|total|trade|price|amount|value|share|growth|paid|same)$/.test(word)).map((word) => word.slice(0, 5)));
  function behind({ groups, changes, element, nodes_of, old, now, view, spot, all, long }) {
    const by = new Map(changes.map((change) => [change.n, change])), left = [], held = [], broken = [], tied = [], touched = new Set(changes.flatMap((change) => [element(change, "after")].filter(Boolean))), was = pieces(old), is = pieces(now);
    const kept = new Map(); for (const one of was.texts) kept.set(one.text, (kept.get(one.text) || 0) + 1);
    const where = (node) => { const near = spot(node); return near ? "in " + near : null; }, seen = view.shown;
    const before_of = new Map(changes.map((change) => [element(change, "after"), change.before])), first_text = (node) => clean((before_of.get(node) || {}).text);
    // What a value is about: the words of its row, or those round it.
    const subject = (node) => { const row = node.closest("tr"), up = node.parentElement; return row ? textOf(row) + " " + (spot(node) || "") : up && textOf(up).length < 200 ? textOf(up) : ""; };
    // Words that went in one place and stand in another, where nobody touched them.
    const gone = new Map();
    for (const [at, one] of groups.entries()) for (const n of one.n) {
      const change = by.get(n), words = change && change.words; if (!words || !change.before || !change.after || gone.size > 80) continue;
      const added = squash((words.added || []).join(" ")); for (const raw of (words.removed || [])) {
        const run = clean(raw).replace(/^[\s.,:;()"“”]+|[\s.,:;()"“”]+$/g, ""), size = run.split(" ").length, some = [];
        if (size <= 4 && run.length > 1 && (/\d/.test(run) ? run.replace(/\D/g, "").length > 1 || /[£$€%]/.test(run) : /\p{L}{3}/u.test(run) && (size > 1 || /^\p{Lu}/u.test(run)))) some.push(run);
        for (const fact of size > 1 ? facts([run]) : []) if (/\d/.test(fact) && (fact.replace(/\D/g, "").length > 1 || /[£$€%]/.test(fact))) some.push(fact);
        for (const it of some) if (!added.includes(squash(it)) && !gone.has(it.toLowerCase())) gone.set(it.toLowerCase(), { it, one, to: clean((words.added || []).join(" ")), about: () => { const node = element(change, "after"); return topics([change.before.text, node && spot(node), node && label(node), node && subject(node)].join(" ")); } });
      }
    }
    for (const { it, one, to, about } of gone.values()) {
      const word = re(`(?<![\\p{L}\\p{N}.,])${escaped(it)}(?![\\p{L}\\p{N}]|[.,]\\d)`, "i"); let all = is.texts.filter((at) => word.test(at.text) && (kept.has(at.text) || (touched.has(at.node) && word.test(first_text(at.node)))) && seen(at.node));
      // A bare 18 in a street's name is another 18, and +6.8% can be two things: it counts where the words round it are
      // about the same thing. A wrong one ends up as a question on somebody's picture.
      if (/\d/.test(it) && !/\p{L}{2}/u.test(it) && it.replace(/\D/g, "").length < 4 && all.length) { const own = about(); all = all.filter((at) => [...topics([at.text, label(at.node) || "", spot(at.node) || "", subject(at.node)].join(" "))].some((stem) => own.has(stem))); if (/^\d{1,2}$/.test(it) && all.length > 1) continue; }
      // Two that changed places are both still there, and a number that is everywhere says nothing.
      if (all.some((at) => squash(at.text) === squash(it)) && was.texts.some((at) => squash(at.text) === squash(to))) continue; if (all.length > (/\d/.test(it) ? 3 : 8)) continue;
      if (all.length) left.push(one.id + ": " + quoted(it) + " still stands " + (all.length > 1 ? "in " + all.length + " places: " : "") + all.slice(0, 4).map((at) => { const own = squash(at.text) === squash(it), near = where(at.node), round = around(at.text, [word.exec(at.text)[0]], 45); return own ? near || "beside " + quoted(textOf(at.node.parentElement), 40) : (near ? near + ", " : "") + '"' + round + '"'; }).join("; ") + (all.length > 4 ? "; ..." : ""));
      const named = is.names.filter((at) => word.test(at.text)).map((at) => at.name + '="' + cut(at.text, 40) + '"'), head = now.ownerDocument.querySelector("head > title"); if (head && word.test(clean(head.textContent)) && !/\d/.test(it)) named.push("the page's title, " + quoted(head.textContent, 50));
      if (named.length) left.push(one.id + ": " + quoted(it) + " still stands, out of sight, in " + unique(named).slice(0, 3).join("; "));
    }
    // Things that looked exactly like those that changed, and still look as they did.
    const PARTS = ["color", "backgroundColor", "borderTopColor", "borderBottomColor", "borderTopWidth", "borderRadius", "fontSize", "fontWeight", "fill", "paddingTop", "paddingLeft", "boxShadow", "textTransform", "textDecorationLine"];
    const kinOf = (node) => kin(node); const sketch = (node) => (node.localName === "svg" ? node.outerHTML.replace(/\s+/g, " ") : null), kin = (node) => node.localName + "." + (first(node) || (node.parentElement ? "<" + node.parentElement.localName + "." + first(node.parentElement) : ""));
    const looks = (node, one) => sketch(node) || (one ? one : "") + PARTS.map((part) => node.ownerDocument.defaultView.getComputedStyle(node)[part]).join("|");
    const after = new Map(); for (const node of all) { const key = kin(node); if (!after.has(key)) after.set(key, []); after.get(key).push(node); }
    for (const one of groups) {
      if (one.kind !== "changed" || one.n.length < 2 || one.rows.every((row) => row.text)) continue;
      const mine = one.n.map((n) => by.get(n)).map((change) => element(change, "before")).filter(Boolean), kinds = new Map(); for (const node of mine) { const key = kin(node); if (!kinds.has(key)) kinds.set(key, new Set()); kinds.get(key).add(looks(node)); }
      const same = [...kinds].flatMap(([key, ways]) => (after.get(key) || []).filter((node) => !touched.has(node) && seen(node) && ways.has(looks(node))));
      if (same.length && same.length <= one.n.length) left.push(one.id + ": " + same.length + " more looked exactly like " + (one.n.length === 2 ? "these two" : "these " + one.n.length) + " and did not change: " + same.slice(0, 4).map((node) => { let up = node; while (up.parentElement && !clean(textOf(up)) && up.localName !== "body") up = up.parentElement; const near = where(node); return quoted(textOf(up), 40) + (near ? " " + near : ""); }).join("; ") + (same.length > 4 ? "; ..." : ""));
    }
    // Light words that were left on what went dark, or the other way: the thing changed, and what stands in it did not.
    for (const one of groups) if (one.kind === "changed" && one.rows.some((row) => row.property === "Background") && one.n.length <= 60) {
      const said = new Map(); for (const n of one.n) {
        const change = by.get(n), ground = (change.details || []).find((row) => row.property === "Background"), node = element(change, "after"); if (!ground || !node) continue;
        const [a, b] = [colour(ground.before)[1], colour(ground.after)[1]]; if (!a || !b || a[3] !== 1 || b[3] !== 1) continue;
        for (const inside of node.querySelectorAll("*").slice(0, 200)) {
          if (touched.has(inside) || !seen(inside) || !bits(inside).some((it) => it.nodeType === 3 && clean(it.data))) continue;
          let up = inside, own = false; while (up && up !== node) { const paint = view.style(up); if (colour(paint.backgroundColor)[1] || (paint.backgroundImage || "none") !== "none") { own = true; break; } up = up.parentElement; } if (own) continue;
          const ink = colour(view.style(inside).color), ratio = (c) => { const [x, y] = [lit(ink[1]), lit(c)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); }; if (!ink[1]) continue; const [was, is] = [ratio(a), ratio(b)];
          if (is < 4.5 && is < was * 0.8 && !one.warn.some((words) => words.includes("contrast") && words.includes(cut(textOf(inside), 20).replace(/\.\.\.$/, "")))) { const key = ink[0] + ", contrast " + was.toFixed(1) + " -> " + is.toFixed(1); said.set(key, [...(said.get(key) || []), textOf(inside)]); }
        }
      }
      for (const [key, texts] of said) left.push(one.id + ": " + unique(texts).slice(0, 3).map((it) => quoted(it, 30)).join(", ") + (texts.length > 3 ? " and more (" + texts.length + ")" : "") + " in it kept " + (texts.length > 1 ? "their" : "its") + " colour, " + key + " (4.5 is the minimum)");
    }
    // Times or numbers in a row that all moved by as much, but for one between them.
    const steps = new Map(), clock = (text) => { const m = /^(\d{1,2}):(\d\d)$/.exec(clean(text)); return m ? m[1] * 60 + +m[2] : null; };
    for (const one of groups) for (const n of one.n) { const change = by.get(n); if (!change.before || !change.after) continue; const [a, b] = [change.before.text, change.after.text].map(clock), node = element(change, "after"); if (a === null || b === null || a === b || !node) continue; const key = kinOf(node) + (b - a); if (!steps.has(key)) steps.set(key, []); steps.get(key).push({ one, node, by: b - a }); }
    for (const set of steps.values()) if (set.length > 2) {
      const row = all.filter((node) => kinOf(node) === kinOf(set[0].node) && clock(textOf(node)) !== null && seen(node)), at = set.map((it) => row.indexOf(it.node)), missed = row.slice(Math.min(...at), Math.max(...at) + 1).filter((node) => !touched.has(node));
      if (missed.length && missed.length < set.length) left.push(set[0].one.id + ": " + set.length + " times moved by " + Math.abs(set[0].by) + " min, and " + missed.slice(0, 3).map((node) => quoted(textOf(node)) + (label(node) || where(node) || node.nextElementSibling ? " (" + cut(label(node) || (node.nextElementSibling && textOf(node.nextElementSibling)) || where(node), 40) + ")" : "")).join(", ") + " between them did not");
    }
    // A day of the week that is not that date's.
    const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"], MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    for (const one of groups) for (const n of one.n) { const change = by.get(n); for (const m of clean((change.after || {}).text).matchAll(/\b(sun|mon|tues?|wed(?:nes)?|thu(?:rs)?|fri|sat(?:ur)?)(?:day)?,? (?:(\d{1,2})(?:st|nd|rd|th)? ([a-z]{3,9})|([a-z]{3,9}) (\d{1,2})(?:st|nd|rd|th)?),? (\d{4})\b/gi)) {
      const month = MONTHS.indexOf((m[3] || m[4]).slice(0, 3).toLowerCase()), day = Number(m[2] || m[5]); if (month < 0) continue; const real = DAYS[new Date(Date.UTC(Number(m[6]), month, day)).getUTCDay()];
      if (!real.startsWith(m[1].slice(0, 3).toLowerCase())) broken.push(one.id + ": " + quoted(m[0]) + ", but that date is a " + upper(real));
    } }
    // Sums: only those that held before, and that something touched.
    const own = new Map(); for (const one of groups) for (const node of nodes_of(one)) if (node) own.set(node, one);
    const group_of = (node) => { for (let at = node; at; at = at.parentElement) if (own.has(at)) return own.get(at); return null; };
    if (changes.some((change) => change.words && /\d/.test((change.words.removed || []).join("") + (change.words.added || []).join(""))) || groups.some((one) => one.kind !== "changed")) {
      const then = sums(was), there = sums(is), said = new Set();
      for (const [key, one] of then) if (one.holds) {
        const next = there.get(key); if (!next) continue; const moved = [...next.parts, next.total].map((it) => group_of(it.node)).filter(Boolean), same = one.total.value === next.total.value && one.parts.length === next.parts.length && one.parts.every((it, at) => it.value === next.parts[at].value); if (same) continue;
        if (next.holds) { if (!said.has(next.total.node)) held.push(next.says() + " = " + next.total.text); said.add(next.total.node); tied.push(unique(moved)); }
        else { const about = there.names.get(next.total), line = next.says() + " is not " + next.total.text + (about ? ", as " + quoted(about) + " says" : "") + ". It came out right in the old page"; if (!said.has(next.total.node) && !said.has(next.says())) broken.push(line); said.add(next.says()); said.add(next.total.node); }
      }
    }
    return { left, held: unique(held), broken: unique(broken), tied };
  }
  // Many changes of one kind, told in one line for a check: the same parts written another way, or amounts that all went
  // up by as much. The one that did not go along is what somebody has to see, so it keeps its own line and is named.
  function forms(groups, changes, nodes_of, spot) {
    const out = [], single = groups.filter((one) => one.n.length === 1 && one.kind === "changed" && one.rows.length === 1 && one.rows[0].text).map((one) => ({ one, a: clean(changes.get(one.n[0]).before.text), b: clean(changes.get(one.n[0]).after.text), node: nodes_of(one)[0] })).filter((it) => it.a && it.b && it.a.length < 60 && it.b.length < 60);
    const shape = (text) => text.replace(/\p{L}+/gu, "a").replace(/\d+/g, "9"), parts = (text) => (text.toLowerCase().match(/\p{L}+|\d+/gu) || []).map((part) => part.replace(/^0+(?=\d)/, "")).sort().join(" ");
    const by = new Map(); for (const it of single) { const key = shape(it.a) + " > " + shape(it.b); if (shape(it.a) !== shape(it.b)) { if (!by.has(key)) by.set(key, []); by.get(key).push(it); } }
    for (const all of by.values()) {
      const same = all.filter((it) => parts(it.a) === parts(it.b)), odd = all.filter((it) => !same.includes(it)); if (same.length < 4 || same.length < 4 * odd.length) continue;
      out.push({ ids: same.map((it) => it.one.id), says: same.length + " written another way, with the same words and numbers in each: " + quoted(same[0].a) + " -> " + quoted(same[0].b), odd: odd.map((it) => it.one.id + ": " + quoted(it.a) + " -> " + quoted(it.b) + ((label(it.node) || "") && ", " + label(it.node)) + ". The " + same.length + " others written this way kept their numbers, and this one did not") });
    }
    const taken = new Set(out.flatMap((it) => it.ids)), rows = new Map(); for (const it of single) { if (taken.has(it.one.id) || shape(it.a) !== shape(it.b)) continue; const [a, b] = [amount(it.a), amount(it.b)]; if (!a || !b) continue; const key = (spot(it.node) || "") + (/%/.test(it.a) ? "%" : ""); if (!rows.has(key)) rows.set(key, []); rows.get(key).push({ ...it, by: (b / a - 1) * 100 }); }
    for (const [key, all] of rows) {
      if (all.length < 4) continue; const sorted = all.map((it) => it.by).sort((x, y) => x - y), low = sorted[0], high = sorted.at(-1), way = (by) => (by > 0 ? "+" : "") + by.toFixed(1) + "%";
      if (high - low > Math.max(3, Math.abs(low + high) / 8)) continue; out.push({ ids: all.map((it) => it.one.id), says: all.length + " numbers" + (key ? " in " + key : "") + ", " + (way(low) === way(high) ? "each " + way(low) : "from " + way(low) + " to " + way(high)) + ": " + all.map((it) => { const row = label(it.node); return (row ? row.replace(/^(row|beside|in) /, "") + " " : "") + it.a + " -> " + it.b; }).join("; "), odd: [] });
    }
    return out;
  }
  // Which groups are one decision, as far as the page shows: the same words, the same things, one new colour, one sum.
  function together(groups, changes, nodes_of, tied) {
    const up = new Map(groups.map((one) => [one, one])), root = (one) => { while (up.get(one) !== one) one = up.get(one); return one; }, join = (a, b) => up.set(root(b), root(a));
    for (const set of tied) for (const one of set) join(set[0], one);
    const words = new Map(), colours = new Map(), places = new Map();
    const put = (map, key, one) => { if (map.has(key)) join(map.get(key), one); else map.set(key, one); };
    for (const one of groups) {
      const runs = unique(one.n.map((n) => changes.get(n)).filter((change) => change && change.words).map((change) => squash((change.words.removed || []).join(" ")) + ">" + squash((change.words.added || []).join(" ")))).filter((run) => !/^>|>$/.test(run)); if (runs.length === 1) put(words, runs[0], one);
      for (const row of one.rows) { if (row.color) { const [name, c] = colour(row.after); if (c && !/white|black|grey|none/.test(name)) put(colours, name, one); } if (/^link/i.test(row.property || "")) { const bare = (text) => squash(text).replace(/[^\p{L}\p{N}]/gu, ""); for (const [run, other] of words) { const [a, b] = run.split(">").map(bare); if (a && b && bare(row.before).includes(a) && bare(row.after).includes(b)) join(other, one); } } }
      if (one.kind === "changed" && one.n.length > 1 && !runs.length) { const spots = nodes_of(one).filter(Boolean); for (const [other, theirs] of places) if (Math.min(spots.length, theirs.length) >= 0.7 * Math.max(spots.length, theirs.length)) { const [few, more] = spots.length < theirs.length ? [spots, theirs] : [theirs, spots]; if (few.every((node) => more.some((it) => it === node || it.contains(node) || node.contains(it)))) join(other, one); } places.set(one, spots); }
    }
    const sets = new Map(); for (const one of groups) { const own = root(one); if (!sets.has(own)) sets.set(own, []); sets.get(own).push(one.id); }
    return [...sets.values()].filter((set) => set.length > 1);
  }

  function look(data) {
    const board = document.getElementById("board"), groups = group(data), by = new Map(data.changes.map((change) => [change.n, change])), known = new Map((board.changes || []).map((change) => [change.n, change]));
    const element = (change, side) => { const own = known.get(change.n); return (own && board.recorded[side].elements.get(own[side + "Id"])) || null; };
    const page = board.frames.after.contentWindow.document, view = page.defaultView, all = page.body.querySelectorAll("*").filter((node) => !node.closest("#critter-change-islands"));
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
    const leaves = (root) => G$kept(root, "said leaves", () => { const by = new Map(); for (const node of root.querySelectorAll("*")) if (!kids(node).length) { const own = squash(textOf(node)); by.set(own, by.has(own) ? null : node); } return by; });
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
        if (all.length < MEMBERS + 3) one.more.push(...all); else one.more.push(...all.slice(0, MEMBERS), "- and " + (all.length - MEMBERS) + " more. --json lists them all, with their numbers");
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
    if (groups.length > MOST) lines.push("... and " + (groups.length - MOST) + " more, " + groups[MOST].id + " to " + groups.at(-1).id + ". --json lists them all, in this order, under notes");
    if (loose.length > MEMBERS) loose.push("and " + loose.splice(MEMBERS).length + " more like these. --json lists them all, under check and broke");
    const heads = all.filter((node) => /^h[1-3]$/.test(node.localName) && shown(node)), top = heads.find((node) => node.localName === "h1"), title = page.querySelector("head > title");
    const nodes_of = (one) => one.n.map((n) => nodeOf(by.get(n)));
    groups.forEach((one, at) => { one.kind = data.notes[at].kind; });
    const rest = data.changes.length > 1500 ? { left: [], held: [], broken: [], tied: [], skipped: true } : behind({ groups, changes: data.changes, element, nodes_of, old, now: page.body, view: { shown: visible, style: (node) => view.getComputedStyle(node) }, spot: (node) => place(node) || under(node), all });
    const sets = rest.skipped ? [] : together(groups, by, nodes_of, rest.tied);
    const many = rest.skipped ? [] : forms(groups, by, nodes_of, (node) => place(node) || under(node)); rest.broken.unshift(...many.flatMap((it) => it.odd));
    return { rest, sets, many, lines: [...lines, ...apart.map((words) => "= " + words)], loose, page: text, was: clean(textOf(old)), top: clean((top && textOf(top)) || (title && title.textContent)), parts: heads.filter((node) => node.localName !== "h1").map((node) => cut(ownText(node), 28)),
      groups: groups.map(({ id, title, quote, rows, n, pairs, warn, hint, both }) => ({ id, title, quote, rows, n, pairs, warn, hint, ...(both && both.length ? { both } : {}) })) };
  }

  // How the annotations came out: which run into each other, and every word of them.
  function laid(groups) {
    const boxes = [...document.querySelectorAll(".note-box")], words = (box) => { const out = [], walker = document.createTreeWalker(box, 4); for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.data.trim()) continue; const range = document.createRange(); range.selectNodeContents(node); out.push(...range.getClientRects().filter((one) => one.width > 1 && one.height > 1)); } return out; };
    const at = boxes.map((box) => (box.closest(".window") ? [] : words(box))), clash = [];
    const called = (box) => { const n = (box.dataset.about || "").split(" ").map(Number), whole = groups.filter((one) => one.n.every((it) => n.includes(it))); return whole.length ? whole : groups.filter((one) => one.n.some((it) => n.includes(it))); };
    boxes.forEach((box, i) => boxes.slice(0, i).forEach((other, j) => { if (at[i].some((a) => at[j].some((b) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 3))) clash.push(...called(box), ...called(other)); }));
    // Not into each other, but past their own edge: into the next one, out of its tint, or off the picture.
    const runs = boxes.some((box, i) => { const own = box.getBoundingClientRect(), past = Math.max(own.right, ...at[i].map((one) => one.right)); return box.classList.contains("callout") && past > own.right + 2; });
    // Lines of somebody's own notes that stop at the edge, short of their thing.
    const short = [...document.querySelectorAll(".leaders circle")].filter((dot) => dot.dataset.open === "false" && boxes.some((box) => box.dataset.written === "true" && (box.dataset.about || "").split(" ").includes(dot.dataset.n))).length;
    return { runs, short, clash: groups.filter((one) => clash.includes(one)).map((one) => one.id), words: boxes.map((box) => box.textContent).join("\n") };
  }

  // What nobody changed, in words. Where there is nothing, that is said too: it saves a look through the files.
  function behind_says({ rest, sets = [] }) {
    const out = []; if (rest.skipped) return out;
    if (rest.left.length) out.push("", "Left as it was. Meant?", ...rest.left.slice(0, 8).map((words) => "* " + words), ...(rest.left.length > 8 ? ["* and " + (rest.left.length - 8) + " more like these"] : []));
    if (rest.broken.length) out.push("", "Does not add up:", ...rest.broken.slice(0, 5).map((words) => "* " + words));
    if (!rest.left.length) out.push("", "Left behind: looked for old names and numbers that still stand and look-alikes that were missed, and found none.");
    if (rest.held.length) out.push("Still adds up: " + rest.held.slice(0, 5).join("; "));
    if (sets.length) out.push("Belong together: " + sets.map((set) => set.join(" ")).join(" | "));
    return out;
  }
  // For an edit of one's own: what may be wrong first, then the changes in plain lines, and nothing about pictures or letters.
  function checked(data, seen) {
    if (!seen.groups.length) return "No visible difference.\n";
    const many = seen.many || [], told = new Set(many.flatMap((it) => it.ids)), all = []; let at = null;
    for (const line of [...seen.lines, ...seen.loose.map((words) => "     ! " + words)]) {
      const id = /^([a-z]{1,3}(?: [a-z]{1,3})*)  +(.*)$/.exec(line);
      if (id) { all.push((at = { ids: id[1].split(" "), says: id[2], under: [] })); continue; }
      if (at && /^ /.test(line)) at.under.push(line.trim()); else { at = null; all.push({ ids: [], says: line.trim(), under: [] }); }
    }
    const arrows = (text) => text.replace(/ -> /g, " → ").replace(/(row ")[☐☑☒] /g, "$1"), plain = (text) => arrows(text).replace(/: ask with a \? line if that was meant$/, "").replace(/ If the colour carries a meaning, that meaning changed$/, "").replace(/\. One decision$/, "");
    const change = (says) => {
      const m = /^(.*?)(?: ?x(\d+), the same in each)?: ("[^]*" -> [^]*|(?:added|removed)[^]*)$/.exec(says); if (!m || /^"| x\d+ \(/.test(m[1])) return { what: arrows(says), of: "", count: 0 };
      const [, kind, where] = /^([^",]*(?:"[^"]*")?),? ?(.*)$/.exec(m[1]) || [null, m[1], ""], name = kind.trim(), out = /^(added|removed)/.test(m[3]);
      return { what: out ? upper(/^\w+/.exec(m[3])[0]) + ": " + name.slice(0, 1).toLowerCase() + name.slice(1) + arrows(m[3].replace(/^\w+/, "")) : arrows(m[3]), of: where.replace(/^in (?=")/, ""), count: Number(m[2] || 0) };
    };
    const named = (id) => { const it = all.find((one) => one.ids.includes(id)); return it ? change(it.says).what : ""; };
    // A letter means nothing here: the words it stood for do.
    const bare = (words) => { const m = /^([a-z]{1,3}): ([^]*)$/.exec(words); if (!m) return arrows(words); return (/looked exactly like these/.test(m[2]) ? named(m[1]).replace(/ x\d+, /, ", ") + ": " : "") + arrows(m[2]).replace(/^("[^]*?") still stands in /, "$1 is still in ").replace(/^("[^]*?") still stands /, "$1 is still there: "); };
    const wrong = [], changes = [];
    if (!seen.rest.skipped) wrong.push(...seen.rest.broken.map(bare), ...seen.rest.left.map(bare));
    for (const it of many) { const cut = / (?:from|each) [^:]*: /.exec(it.says); changes.push("- " + arrows(cut ? it.says.slice(0, cut.index + cut[0].length).trim() : it.says)); if (cut) changes.push("  " + arrows(it.says.slice(cut.index + cut[0].length)).replace(/"([^"]*)" (?=[^";]* → )/g, "$1 ").replace(/; /g, ", ")); }
    for (const it of all) {
      if (it.ids.length && it.ids.every((id) => told.has(id))) { for (const words of it.under) if (/^! (?!facts changed)/.test(words)) wrong.push(plain(words.slice(2))); continue; }
      const { what, of, count } = change(it.says), places = [], notes = []; let gone = 0;
      for (const words of it.under) {
        const place = /^[a-z]{1,3} in (.*?), now: (.*)$/.exec(words), more = /^- and (\d+) more/.exec(words);
        if (place) places.push(place[1].replace(/^in /, "") + (it.says.includes('-> "' + place[2] + '"') ? "" : ', "' + place[2] + '"'));
        else if (more) gone += Number(more[1]); else if (/^- /.test(words)) { gone++; notes.push(words); }
        else if (/^! it also broke something/.test(words)) wrong.push(plain(words.replace(/^! it also broke something: /, "")));
        else if (/^! facts changed/.test(words) || /^= (?:in both versions|the old word is still)/.test(words)) continue;
        else if (/^= .*sticks out of its box/.test(words)) wrong.push(plain(words.slice(2)));
        else if (/^= .* traded colours/.test(words)) notes.push("traded colours with " + (/: what ("[^"]*")/.exec(words) || ["", "another"])[1]);
        else if (/^now: /.test(words)) { if (!it.says.includes('-> "' + words.slice(5) + '"')) notes.push("reads: " + words.slice(5)); }
        else notes.push(plain(words.replace(/^[!=*] /, "")));
      }
      const held = notes.filter((words) => /^- /.test(words)), rest = notes.filter((words) => !/^- /.test(words)), spots = unique(places);
      changes.push("- " + what + (count ? ", " + count + " times" : "") + (of ? "  (" + of + ")" : "") + (gone > 3 ? " and " + (gone - 3) + " more" : ""));
      if (spots.length) changes.push("  in " + spots.slice(0, 8).join("; ") + (spots.length > 8 ? "; and " + (spots.length - 8) + " more" : ""));
      if (held.length && gone <= 3) changes.push(...held.map((words) => "  " + words));
      changes.push(...rest.map((words) => "  " + words));
    }
    const asks = unique(wrong), shown = asks.slice(0, 12), count = seen.groups.length;
    return (asks.length ? "MAY BE WRONG\n" + shown.map((words, i) => i + 1 + ". " + words).join("\n") + (asks.length > 12 ? "\nand " + (asks.length - 12) + " more like these" : "") + "\n\n" : "")
      + "CHANGED: " + count + (count === 1 ? " thing" : " things") + (seen.top ? ' on "' + seen.top + '"' : "") + "\n" + changes.join("\n") + "\n\n"
      + (seen.rest.held.length ? "Still adds up: " + seen.rest.held.slice(0, 5).join("; ") + "\n" : "")
      + (seen.rest.skipped ? "Too many changes to look for old names, numbers and sums left behind.\n" : asks.length ? "" : "Looked for old names and numbers left behind, look-alikes missed and sums that broke, and found none.\n")
      + (data.truncated ? "The page is too large: some elements were not compared.\n" : "")
      + "Nothing else changed that can be seen" + (data.consequences ? ", apart from " + data.consequences + " that only moved" : "") + ".\n";
  }

  const shell = (path) => (/^[\p{L}\p{N}\/._+@%,~-]+$/u.test(path) ? path : "'" + path.replace(/'/g, "'\\''") + "'");
  // What was found, and how to say what it means.
  function found(data, seen, picture, small, named = true) {
    const count = seen.groups.length, ids = seen.groups.map((one) => one.id); if (!count) return "No visible difference.\n" + (data.truncated ? "The page is too large: some elements were not compared.\n" : "");
    const out = [count + " difference" + (count === 1 ? "" : "s") + (seen.top ? ' on "' + seen.top + '"' : "") + ". Picture, without your words yet: " + (small || picture)];
    if (seen.parts.length) out.push("Parts of the page: " + seen.parts.slice(0, 8).join(", ") + (seen.parts.length > 8 ? ", ..." : ""));
    out.push("", ...seen.lines, ...seen.loose.map((words) => "! " + words));
    if (seen.rest) out.push(...behind_says(seen));
    if (data.consequences) out.push("", "Not listed: " + data.consequences + " that only moved because of these.");
    if (data.truncated) out.push("", "The page is too large: some elements were not compared.");
    if ((seen.clash || []).length) out.push("", clash(seen.clash, picture));
    const about = seen.rest && !seen.rest.skipped && seen.rest.left.length ? seen.rest.left[0].split(":")[0] : null, warned = about || (seen.groups.find((one) => one.warn.length) || seen.groups.at(-1)).id, set = (seen.sets || []).find((one) => !one.includes(warned)), kin = (seen.sets || []).find((one) => one.includes(warned)) || [warned], free = ids.filter((id) => !kin.includes(id)).length ? ids.filter((id) => !kin.includes(id)) : ids.filter((id) => id !== warned);
    return out.join("\n") + `

! = say something about it.  = is worked out for you; rely on it. ${seen.pictures ? "Nothing here can read a picture, or name what is on it: look at both, read what changed, and give each a title." : (seen.rest && seen.rest.left.length ? "* = did not change: if it should have, ask with a ? line under the letter it names. " : "") + "The HTML files hold nothing more you need, and the picture shows only this."}

Now say what it means:
diff-anything annotate ${shell(picture)}${named ? "" : " --out THE-FILE-YOU-WERE-ASKED-FOR.png"} <<'END'
# HEADLINE: the whole change in one line, the most important thing first
${(set || (free.length ? free : ids).slice(0, 2)).join(" ")}: short title | what is different for the person using it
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
  const clash = (ids, picture) => ids.join(" ") + ": these run into each other on the picture. diff-anything annotate " + shell(picture) + " --stack draws before above after, with room for them";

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
  function drawn(state, { said, auto, items, old = [], quiet = false }, how, picture, small) {
    const { groups } = state.look, out = ["Drawn: " + picture], line = (item) => [item.title, item.say].filter(Boolean).join(" | "), kept = state.said && old.some(Boolean) ? items.filter((item, at) => old[at]) : [], same = Boolean(state.said) && !quiet && said.headline === state.said.headline && said.summary === state.said.summary;
    // The agent knows what it just wrote. Only what is on the picture without its asking is told.
    for (const item of items) if (item.auto && !kept.includes(item)) out.push("  added by the tool: ? " + line(item));
    if (kept.length || (same && said.headline)) out.push("  (kept from before: " + [...(same && said.headline ? ["the headline"] : []), ...kept.map((item) => item.refs.join(" "))].join(", ") + ")");
    const left = groups.filter((one) => !said.hide.includes(one.id) && !auto.includes(one.id) && !said.items.some((item) => speaks(item) && about(item, one)));
    if (left.length) out.push(said.rest === "hide" ? "  (left off: " + left.map((one) => one.id).join(" ") + ". Tell the person.)" : "  (values only: " + left.map((one) => one.id).join(" ") + ")"); if (said.hide.length) out.push("  (left off: " + said.hide.join(" ") + ". Tell the person.)");
    const bad = []; if (how.clash.length) bad.push(clash(how.clash, picture));
    const lost = items.filter((item) => item.say && !squash(how.words).includes(squash(item.auto ? item.say.replace(/ -> /g, " → ") : item.say))); if (lost.length) bad.push(lost.map((item) => item.refs.join(" ")).join(", ") + ": no room for these words on the picture. Join letters, or hide what matters least");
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

  // The width a page gives itself, where it says one.
  const width = (html) => { const all = [...html.matchAll(/(?:^|[}\s,])(?:html|body)[^{}]*\{[^}]*?(?<![\w-])width\s*:\s*(\d{3,4})px/g)]; return all.length ? Number(all.at(-1)[1]) : null; };
  return { look, laid, found, checked, read, drawn, width, parse, letter, group };
})();
