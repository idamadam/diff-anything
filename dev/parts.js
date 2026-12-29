  // What both pages are drawn with: a note as it reads, its close-up, and the line from it to its place.
  // Each page has its own `board`, `settings` and `element`.
  // Everything painted on a side, as boxes in that side's own pixels: each line of words, and each element with
  // a surface or an edge of its own. Worked out once a side.
  const seen = new WeakMap();
  const painted = (frames, side) => {
    if (!seen.has(frames)) seen.set(frames, {});
    const known = seen.get(frames); if (known[side]) return known[side];
    const view = frames[side].contentWindow, inner = view.document, boxes = [];
    const none = (colour) => !colour || colour === "none" || colour === "transparent" || /,\s*0\)$/.test(colour);
    const walker = inner.createTreeWalker(inner.body, 4);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.textContent.trim() || node.parentElement.closest("#critter-change-islands, script, style")) continue;
      const range = inner.createRange(); range.selectNodeContents(node);
      for (const box of range.getClientRects()) if (box.width > 0) boxes.push({ box, node: node.parentElement });
    }
    for (const node of inner.body.querySelectorAll("*")) {
      if (/^(SCRIPT|STYLE)$/i.test(node.tagName) || node.closest("#critter-change-islands")) continue;
      const style = view.getComputedStyle(node);
      if (style.visibility === "hidden" || style.opacity === "0") continue;
      const drawn = node.ownerSVGElement ? !/^(g|defs|title|desc|tspan)$/i.test(node.tagName) && (!none(style.fill) || !none(style.stroke))
        : /^(IMG|SVG|CANVAS|VIDEO|INPUT|SELECT|TEXTAREA|HR)$/i.test(node.tagName) || !none(style.backgroundColor) || style.backgroundImage !== "none"
          || ["Top", "Right", "Bottom", "Left"].some((edge) => parseFloat(style["border" + edge + "Width"]) > 0 && style["border" + edge + "Style"] !== "none" && !none(style["border" + edge + "Color"]));
      const box = node.getBoundingClientRect();
      if (drawn && box.width > 0 && box.height > 0) boxes.push({ box, node });
    }
    return (known[side] = boxes);
  };
  // Whether a line can run straight from an element's edge to the edge of its side over nothing but what the
  // element sits on, keeping clear of everything else. Given in the side's own pixels; level or upright.
  const clearWay = (frames, recorded, side, id, scale, x0, y0, x1, y1) => {
    const target = recorded[side].elements.get(id);
    if (!target) return false;
    const place = target.getBoundingClientRect(), gap = CLEAR / scale;
    const run = y0 === y1 ? { left: Math.min(x0, x1), right: Math.max(x0, x1), top: y0 - gap, bottom: y0 + gap } : { left: x0 - gap, right: x0 + gap, top: Math.min(y0, y1), bottom: Math.max(y0, y1) };
    return !painted(frames, side).some(({ box, node }) => {
      if (node === target || target.contains(node)) return false;
      // What the element sits wholly within is the ground it is on. In a drawing that is the only way to tell.
      if (box.left <= place.left + 1 && box.top <= place.top + 1 && box.right >= place.right - 1 && box.bottom >= place.bottom - 1) return false;
      return box.right > run.left && box.left < run.right && box.bottom > run.top && box.top < run.bottom;
    });
  };
  // Show one part of a frame (given in the frame's own pixels) at a scale.
  const show = (frame, crop, scale) => {
    frame.style.transform = "translate(" + (-crop.x * scale) + "px," + (-crop.y * scale) + "px) scale(" + scale + ")";
    frame.parentElement.style.width = Math.round(crop.width * scale) + "px";
    frame.parentElement.style.height = Math.round(crop.height * scale) + "px";
  };
  // Things with no words on them that look alike, the bars of a chart or the empty squares of a board, cannot be told
  // apart, so which of them is new is a guess. Only as many are said to be new as there are more of now, and none
  // that is inside something new itself. A new thing with words on it is said on its own, by its name.
  function onlyGained(result, recorded) {
    const kindOf = (own) => own.tagName + " " + String(own.getAttribute("class") || "").trim().split(/\s+/)[0], byNumber = new Map(result.changes.map((change) => [change.n, change]));
    const bare = (own) => !own.textContent.trim() && !own.ownerSVGElement && !own.querySelector("svg, img") && !/^(IMG|INPUT|CANVAS|VIDEO|HR)$/i.test(own.tagName);
    const bodyOf = (side) => { const one = [...recorded[side].elements.values()][0]; return one && one.ownerDocument.body; };
    const alike = (side, own) => (bodyOf(side) ? [...bodyOf(side).querySelectorAll(own.tagName)].filter((one) => kindOf(one) === kindOf(own) && bare(one)).length : 0);
    result.notes = result.notes.flatMap((note) => {
      const side = note.kind === "added" ? "after" : note.kind === "removed" ? "before" : "", other = side === "after" ? "before" : "after"; if (note.written || !side) return [note];
      const own = (n) => recorded[side].elements.get((byNumber.get(n) || {})[side + "Id"]), fresh = result.changes.filter((change) => change.kind === note.kind).map((change) => recorded[side].elements.get(change[side + "Id"])).filter(Boolean);
      // A few alike can be told apart by where they are. Six and more cannot.
      const blank = note.changes.filter((n) => own(n) && bare(own(n)) && alike(side, own(n)) >= 6), named = note.changes.filter((n) => !blank.includes(n)); if (!blank.length) return [note];
      const inside = blank.filter((n) => fresh.some((one) => one !== own(n) && one.contains(own(n)))), kept = [];
      for (const n of blank.filter((one) => !inside.includes(one))) { const like = (m) => kindOf(own(m)) === kindOf(own(n)); if (kept.filter(like).length < alike(side, own(n)) - alike(other, own(n)) - inside.filter(like).length) kept.push(n); }
      if (kept.length === blank.length && !named.length) return [note];
      return [...(named.length ? [{ ...note, changes: named }] : []), ...(kept.length ? [{ ...note, changes: kept }] : [])];
    });
  }
  function calm(result, recorded) {
    onlyGained(result, recorded);
    readDrawings(result, recorded);
    // What a change is about, in the reader's words: the text they can see on it and a plain noun,
    // never the name the code gives it.
    const tidy = (text) => { const flat = String(text || "").replace(/\s+/g, " ").trim(); return flat.length > 30 ? flat.slice(0, 26).replace(/[\ud800-\udbff]$/, "").trim() + "…" : flat; };
    const NOUNS = { td: "cell", th: "cell", textarea: "field", select: "menu", label: "label", button: "button", a: "link", h1: "heading", h2: "heading", h3: "heading", h4: "heading", h5: "heading", h6: "heading", img: "image", svg: "icon", li: "item", p: "text", table: "table", form: "form", nav: "navigation", aside: "sidebar", header: "header", footer: "footer", line: "line", polyline: "line" };
    const SOFT = { help: "hint", hint: "hint", desc: "hint", caption: "caption", pill: "badge", tag: "tag", chip: "chip", cta: "button", btn: "button", box: "bar", row: "row", tile: "tile", card: "card", badge: "badge", link: "link", line: "line", notice: "notice", section: "section", paragraph: "text", heading: "heading", button: "button", input: "field", label: "label", panel: "panel", message: "message", chart: "chart", sidebar: "sidebar", form: "form", table: "table", list: "list", column: "column", total: "total", price: "price", status: "status", owner: "owner", date: "date", time: "time", bar: "bar", dot: "dot", seat: "seat", desk: "desk", room: "room" };
    const classOf = (own) => String((own.getAttribute && own.getAttribute("class")) || "");
    const isField = (own) => /^(input|textarea|select)$/i.test(own.tagName) || own.getAttribute("role") === "textbox" || /(^|[-_ ])(input|field|textbox)([-_ ]|$)/i.test(classOf(own));
    // Something the code only calls a box: with words on it a card, or a bar where it is long and thin. A bar in a
    // chart, or a line of progress, has none.
    const inRow = (own) => { const kin = own.parentElement ? [...own.parentElement.children].filter((other) => other.tagName === own.tagName && !other.textContent.trim()).map((other) => other.getBoundingClientRect()) : []; return kin.length >= 4 && kin.every((box) => Math.abs(box.bottom - kin[0].bottom) < 1.5 && Math.abs(box.width - kin[0].width) < 1.5) && kin.some((box) => Math.abs(box.height - kin[0].height) > 1.5); };
    const boxNoun = (own) => { const { width, height } = own.getBoundingClientRect(), says = Boolean(own.textContent.trim()); return !says ? (Math.max(width, height) > Math.min(width, height) * 1.6 || inRow(own) ? "bar" : "box") : width > height * 6 ? "bar" : height >= 56 ? "card" : "box"; };
    const nounOf = (own, note) => {
      const tag = own.tagName.toLowerCase();
      // In a drawing only the tag or the class says what a shape is.
      if (own.ownerSVGElement) return NOUNS[tag] || SOFT[firstClass(own).toLowerCase()] || "";
      if (tag === "svg" && own.querySelector("text")) return "drawing";
      if (tag === "svg" && Math.min(own.getBoundingClientRect().width, own.getBoundingClientRect().height) > 56) return "image";
      if (tag === "input" && /checkbox|radio/.test(own.type)) return own.type;
      if (isField(own) && !own.querySelector("input, textarea, select, label")) return "field";
      if (own.getAttribute("role") === "button") return "button";
      if (own.getAttribute("role") === "switch") return "switch";
      if (own.getAttribute("role") === "img") return "image";
      if (NOUNS[tag] && !(tag === "a" && /btn|button|cta/i.test(classOf(own)))) return NOUNS[tag];
      const named = String(note.title || "").toLowerCase();
      // A name that only the code uses says nothing to the reader: fall back to what it looks like.
      if (named === "box") return boxNoun(own);
      if (SOFT[named]) return SOFT[named];
      if (tag === "a") return "button";
      if (own.children.length === 1 && own.children[0].textContent.trim() === own.textContent.trim() && own.children[0].children.length === 0) return "around";
      return own.children.length >= 3 || own.textContent.trim().length > 80 ? "section" : "";
    };
    const wordsOn = (own) => {
      if (isField(own) && !own.querySelector("input, textarea, select, label")) {
        let label = (own.id && own.ownerDocument.querySelector('label[for="' + own.id + '"]')) || own.closest("label");
        for (let up = own, level = 0; up && level < 3 && !label; up = up.parentElement, level++) {
          for (let prev = up.previousElementSibling; prev && !label; prev = prev.previousElementSibling) if (prev.tagName === "LABEL" || /label/i.test(classOf(prev))) label = prev;
        }
        return tidy(label ? label.textContent : own.getAttribute("aria-label") || own.getAttribute("placeholder") || "");
      }
      // A container is called by its heading, anything else by the first words on it.
      const head = own.querySelector("h1, h2, h3, h4, h5, h6, legend, [class*=title], [class*=heading]");
      if (head) return tidy(head.textContent);
      const walker = own.ownerDocument.createTreeWalker(own, 4);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) if (node.textContent.trim() && !/^(SCRIPT|STYLE)$/.test(node.parentElement.tagName)) return tidy(node.textContent);
      return tidy(own.getAttribute("aria-label") || own.getAttribute("alt") || own.getAttribute("title") || "");
    };
    const below = (own) => { for (let prev = own.previousElementSibling; prev; prev = prev.previousElementSibling) { const words = /^(SCRIPT|STYLE)$/.test(prev.tagName) || !prev.getClientRects().length ? "" : wordsOn(prev); if (words) return "The part below “" + words + "”"; } return ""; };
    const plural = (noun, count) => (count === 1 ? noun : !noun || noun === "around" ? "places" : noun === "text" ? "lines of text" : noun === "navigation" ? "navigation" : /(s|x|ch)$/.test(noun) ? noun + "es" : noun + "s");
    const seen = (own) => own.getClientRects().length > 0;
    // A part of one of several alike items (a badge on a card, a cell in a row) says little by its own words when
    // they were just reworded, or when its twins carry the same words. It is called by its item instead.
    const firstClass = (own) => classOf(own).split(" ").filter(Boolean)[0] || "";
    const alike = (own) => firstClass(own) ? [...own.ownerDocument.querySelectorAll(own.tagName.toLowerCase() + "." + CSS.escape(firstClass(own)))].filter(seen)
      : own.parentElement ? [...own.parentElement.children].filter((other) => other.tagName === own.tagName && !firstClass(other)) : [own];
    const allWords = (own) => { const out = []; const walker = own.ownerDocument.createTreeWalker(own, 4); for (let node = walker.nextNode(); node; node = walker.nextNode()) if (node.textContent.trim() && !/^(SCRIPT|STYLE)$/i.test(node.parentElement.tagName)) out.push(tidy(node.textContent)); return out; };
    const itemOf = (own, change) => {
      const mine = wordsOn(own);
      const paired = change.beforeId !== undefined && change.afterId !== undefined;
      const was = paired ? recorded.before.elements.get(change.beforeId) : null;
      if (paired && !was) return "";
      const reworded = was && wordsOn(was) !== mine;
      // A thing with no words of its own is always told by its item.
      if (mine && !reworded && !alike(own).some((other) => other !== own && wordsOn(other) === mine)) return "";
      let [up, before] = [own.parentElement, was && was.parentElement];
      for (let level = 0; up && up !== up.ownerDocument.body && level < 3; level += 1, up = up.parentElement, before = before && before.parentElement) {
        let words = wordsOn(up);
        if (was && !before) continue;
        // Where its first words changed too (a column led by its value), it is known by the first words that did not.
        if (was && wordsOn(before) !== words) { const had = allWords(before); words = allWords(up).find((text) => text !== mine && had.includes(text)) || ""; }
        if (!words || words === mine || alike(up).length < 2) continue;
        return words;
      }
      return "";
    };
    // Something that only holds several alike, a row of cards or a grid of times, is called by what it holds.
    const holds = (own) => {
      const kids = [...own.children].filter(seen); if (kids.length < 3 || own.ownerSVGElement || !/^(DIV|SECTION|MAIN)$/.test(own.tagName) || [...own.childNodes].some((node) => node.nodeType === 3 && node.textContent.trim())) return "";
      if (!kids.every((kid) => kid.tagName === kids[0].tagName && firstClass(kid) === firstClass(kids[0]) && kid.textContent.trim())) return "";
      const noun = nounOf(kids[0], { title: "Box" }); return /^(card|button|link|image|field)$/.test(noun) ? "The " + kids.length + " " + plural(noun, kids.length) : "";
    };
    const subject = (note, members) => {
      if (note.named) return note.named;
      const owns = members.map((change) => (change.afterId !== undefined && recorded.after.elements.get(change.afterId)) || recorded.before.elements.get(change.beforeId)).filter(Boolean);
      if (!owns.length) return note.title || "";
      const count = owns.length;
      const cells = owns.filter((own) => /^(TD|TH)$/.test(own.tagName));
      if (cells.length === count && count >= 3) {
        const table = cells[0].closest("table");
        if (cells.every((cell) => cell.cellIndex === cells[0].cellIndex)) {
          const head = table && table.rows[0] && table.rows[0].cells[cells[0].cellIndex];
          return head && head.textContent.trim() ? "The “" + tidy(head.textContent) + "” column" : "One column";
        }
        const body = table ? [...table.querySelectorAll("td")].filter(seen).length : 0;
        const every = table ? [...table.querySelectorAll("td, th")].filter(seen).length : 0;
        return count === every ? "Every cell in the table" : count === body ? "Every cell below the header row" : count + " table cells";
      }
      const nouns = new Set(owns.map((own) => nounOf(own, note)));
      const noun = nouns.size === 1 ? [...nouns][0] : "";
      // A shape in a drawing holds its label beside it, not inside it: those words are in the record.
      const held = (own) => { const change = members.find((member) => recorded.after.elements.get(member.afterId) === own || recorded.before.elements.get(member.beforeId) === own); const described = change && (change.after || change.before); return own.ownerSVGElement && described ? tidy(described.text) : ""; };
      const texts = owns.map((own) => wordsOn(own) || held(own));
      const row = count === 1 && !/^(list|table|form|navigation|message|panel)$/.test(noun) ? holds(owns[0]) : ""; if (row) return row;
      if (count === 1 && noun === "around") return texts[0] ? "The area around “" + texts[0] + "”" : "One area";
      const item = count === 1 && noun !== "around" ? itemOf(owns[0], members[0]) : "";
      if (item) { const part = noun && noun !== "text" && noun !== "section" ? noun : firstClass(owns[0]).toLowerCase() === "box" ? boxNoun(owns[0]) : SOFT[firstClass(owns[0]).toLowerCase()] || ""; const again = texts[0] && texts[0].toLowerCase().includes(item.toLowerCase()); return part ? "The “" + item + "” " + part : again ? "“" + (texts[0].toLowerCase().startsWith(item.toLowerCase()) ? item : texts[0]) + "”" : texts[0] ? "“" + texts[0] + "” in “" + item + "”" : "In “" + item + "”"; }
      const drawn = count === 1 && !texts[0] && !/^(image|field|button|switch|checkbox|radio)$/.test(noun) ? readDrawings.nameShape(owns[0]) : ""; if (drawn) return drawn;
      // The part of a bar that is filled, in one that shows how far something has got.
      if (count === 1 && !texts[0] && owns[0].parentElement && owns[0].parentElement.children.length === 1 && !owns[0].ownerSVGElement && !owns[0].parentElement.textContent.trim() && boxNoun(owns[0].parentElement) === "bar") return "The filled part of the bar";
      if (count === 1) return texts[0] ? (noun && noun !== "text" ? "The “" + texts[0] + "” " + noun : "“" + texts[0] + "”") : noun ? "The " + noun : below(owns[0]) || "One element";
      const distinct = [...new Set(texts.filter(Boolean))];
      if (distinct.length === 1 && texts.every(Boolean)) return (count === 2 ? "Both “" : "All " + count + " “") + distinct[0] + "” " + plural(noun, count);
      const first = classOf(owns[0]).split(" ").filter(Boolean)[0];
      const alike = [...owns[0].ownerDocument.querySelectorAll(owns[0].tagName.toLowerCase() + (first ? "." + CSS.escape(first) : ""))].filter(seen).length;
      // “All” only when a reader would count no more of them: a tenth button elsewhere makes it nine buttons.
      const more = NOUNS[owns[0].tagName.toLowerCase()] === noun && /^(BUTTON|IMG|INPUT|A)$/.test(owns[0].tagName) ? [...owns[0].ownerDocument.querySelectorAll(owns[0].tagName.toLowerCase())].filter(seen).length > count : false;
      if (alike === count && noun) return (more ? count + " " : count === 2 ? "Both " : "All " + count + " ") + plural(noun, count);
      if (count <= 3 && distinct.length === count) return "The " + distinct.map((text) => "“" + text + "”").map((quoted, index, all) => (index === 0 ? "" : index === all.length - 1 ? " and " : ", ") + quoted).join("") + (noun ? " " + plural(noun, count) : "");
      if (noun) return count + " " + plural(noun, count);
      // Nameless things are placed by the heading of what holds them all.
      let holder = owns[0].parentElement;
      while (holder && !owns.every((own) => holder.contains(own))) holder = holder.parentElement;
      for (; holder && holder !== holder.ownerDocument.body; holder = holder.parentElement) {
        const head = holder.querySelector("h1, h2, h3, h4, h5, h6, legend, [class*=title], [class*=heading]");
        if (head && !owns.includes(head) && head.textContent.trim()) return count + " places in “" + tidy(head.textContent) + "”";
      }
      return count + " places";
    };
    // A restyle touches everything, and a callout for every value is a wall of them. So where there would be more than
    // a dozen, what was measured is told by the thing it is on, as a person would go down the page: the title, the
    // picture, the row of days, the button. Every value is still there, and what holds all over is said once.
    // Where somebody wrote notes of their own they have grouped it already, and it stays as they left it. `told` says
    // whether a value of a change is in a callout written by hand.
    const gather = (notes, told = () => false) => {
      if (notes.some((note) => note.written)) return notes;
      const plain = (name) => String(name || "").toLowerCase().replace(/colour/g, "color").trim();
      const loose = notes.filter((note) => !note.written && !note.silent && note.kind === "changed" && note.calm && note.calm.lead !== "Redrawn" && note.rows.some((row) => !row.text && row.before !== undefined && row.after !== undefined)
        && !note.rows.some((row) => /^Moved/.test(row.property || "")) && !note.changes.some((n) => { const change = byNumber.get(n); return !change || change.kind === "state" || change.replaced; }));
      if (notes.filter((note) => !note.silent).length <= 12 || loose.length < 6) return notes;
      const facts = new Map();
      for (const note of loose) for (const n of note.changes) {
        const change = byNumber.get(n), own = recorded.after.elements.get(change.afterId);
        if (!own) return notes;
        for (let detail of change.details) { if (detail.property === "Text") continue;
          // One that reads as words and not as two values, such as a shadow, keeps the words it had.
          const worded = note.rows.find((row) => !row.text && row.before === undefined && plain(row.property).startsWith(plain(detail.property))); if (worded) detail = worded;
          if (told(n, detail.property)) continue; if (!facts.has(own)) facts.set(own, { own, n, details: new Set() }); facts.get(own).details.add(detail); }
      }
      if (!facts.size) return notes;
      // The blocks of the page: what is directly inside whatever holds it all, and one level further in while that gives too few.
      const kids = (own) => [...own.children].filter((child) => !/^(SCRIPT|STYLE|LINK|META|TEMPLATE|NOSCRIPT)$/i.test(child.tagName) && child.id !== "critter-change-islands" && seen(child));
      const worded = (own) => [...own.childNodes].some((node) => node.nodeType === 3 && node.textContent.trim());
      const sort = (own) => own.tagName + "." + classOf(own).split(" ").filter(Boolean)[0], sameSort = (list) => list.length > 1 && list.every((own) => sort(own) === sort(list[0]));
      let root = [...facts.keys()][0].ownerDocument.body;
      while (kids(root).length === 1 && !worded(root) && kids(kids(root)[0]).length > 1) root = kids(root)[0];
      const heads = new Set(kids(root)), homeOf = (own) => { for (let up = own; up; up = up.parentElement) if (heads.has(up)) return up; return root; };
      const inHome = () => { const homes = new Map(); for (const own of facts.keys()) { const home = homeOf(own); homes.set(home, (homes.get(home) || []).concat(own)); } return homes; };
      for (let homes = inHome(); homes.size < 6; homes = inHome()) {
        const next = [...homes].filter(([home, owns]) => home !== root && owns.length > 2 && kids(home).length > 1 && !worded(home) && !home.ownerSVGElement && !sameSort(kids(home)) && kids(home).some((child) => !heads.has(child))).sort((a, b) => b[1].length - a[1].length)[0];
        if (!next) break; for (const child of kids(next[0])) heads.add(child);
      }
      // Alike blocks side by side are one thing: three headings, four cards.
      const groups = new Map();
      for (const [home, owns] of inHome()) { const alone = home === root || !(classOf(home) || /^(H[1-6]|LI|TR)$/.test(home.tagName)), key = alone ? home : [...groups.keys()].find((other) => other !== root && other.parentElement === home.parentElement && sort(other) === sort(home)) || home; const group = groups.get(key) || { homes: [], owns: [] }; group.homes.push(home); group.owns.push(...owns); groups.set(key, group); }
      const keyOf = (detail) => [plain(detail.property), detail.side || "", detail.before, detail.after].join("|");
      const everywhere = new Map(); for (const group of groups.values()) for (const key of new Set(group.owns.flatMap((own) => [...facts.get(own).details].map(keyOf)))) everywhere.set(key, (everywhere.get(key) || 0) + 1);
      const wide = new Set([...everywhere].filter(([, count]) => count >= 4 && count > groups.size / 2).map(([key]) => key));
      const nameOf = (homes) => {
        const [home] = homes, noun = nounOf(home, { title: sort(home).split(".")[1] }), words = wordsOn(home), nouned = noun && !["around", "section", "text"].includes(noun);
        if (home === root) return root !== root.ownerDocument.body && nouned && words ? words + " " + noun : "The whole page";
        if (homes.length > 1) { const every = kids(home.parentElement).filter((own) => sort(own) === sort(home)).length === homes.length; return (homes.length === 2 ? "Both " : every ? "All " + homes.length + " " : homes.length + " ") + plural(nouned ? noun : "", homes.length); }
        if (home.querySelector("h1, h2, h3, h4, h5, h6, legend")) return "“" + words + "”";
        // What stands under a heading or beside a label is known by it.
        const prev = home.previousElementSibling; if (kids(home).length > 1 && prev && /^(H[1-6]|LABEL|LEGEND)$/.test(prev.tagName) && wordsOn(prev)) return "Under “" + wordsOn(prev) + "”";
        const parts = kids(home).map(wordsOn).filter(Boolean); if (!worded(home) && parts.length > 1 && parts.length < 4 && new Set(parts).size === parts.length && parts.join("").length < 40) return parts.map((text) => "“" + text + "”").join(parts.length === 2 ? " and " : ", ");
        return words ? (nouned ? words + " " + noun : "“" + words + "”") : nouned ? "The " + noun : below(home) || "One part";
      };
      const made = [], rowsFor = (group, only) => {
        const items = group.homes.length > 1 ? group.homes : sameSort(kids(group.homes[0])) ? kids(group.homes[0]) : [], found = new Map();
        for (const own of group.owns) for (const detail of facts.get(own).details) {
          const key = keyOf(detail); if (only ? !only.has(key) : wide.has(key)) continue;
          // What it only takes from the thing it sits in was said there.
          let up = own.parentElement; while (up && !(facts.has(up) && group.owns.includes(up) && [...facts.get(up).details].some((other) => keyOf(other) === key))) up = up.parentElement; if (up) continue;
          if (!found.has(key)) found.set(key, { detail, owns: [] }); found.get(key).owns.push(own);
        }
        const rows = [];
        for (const { detail, owns } of found.values()) {
          if (!detail.property) continue;
          // One of several alike things that changed by itself is named: “Fri” Background.
          const hit = items.filter((item) => owns.some((own) => item.contains(own))), few = items.length > 1 && hit.length && hit.length <= items.length / 2 && !only ? hit.slice(0, 2).map(wordsOn).filter(Boolean) : [];
          const property = String(detail.property).replace(/olor/g, "olour"), label = (few.length ? few.map((text) => "“" + text + "”").join(" and ") + " " : "") + (few.length ? property.toLowerCase() : property) + (detail.side ? " " + detail.side : "");
          const same = detail.before !== undefined && rows.find((row) => row.label === label && !row.beforeGradient && !row.afterGradient && !detail.beforeGradient && !detail.afterGradient); if (same) (same.more = same.more || []).push(detail); else rows.push({ ...detail, label });
        }
        // Type, then colour, then shape, then space. What only one of them did comes last.
        const RANK = ["font family", "font size", "line height", "weight", "letter spacing", "case", "text color", "background", "border color", "border", "border style", "radius", "shadow", "opacity"], rank = (row) => { const at = RANK.indexOf(plain(row.property)); return (row.label.startsWith("“") ? 100 : 0) + (at < 0 ? 50 : at); };
        return rows.map((row, at) => ({ row, at })).sort((a, b) => rank(a.row) - rank(b.row) || a.at - b.at).map(({ row }) => row);
      };
      const all = { homes: [root], owns: [...facts.keys()] }, noteOf = (homes, owns, rows) => ({ kind: "changed", gathered: true, tier: 2, title: "", rows, changes: [...new Set(owns.map((own) => facts.get(own).n))], calm: { where: nameOf(homes), lead: "Changed", phrases: rows.map((row) => row.label) } });
      const shared = wide.size ? rowsFor(all, wide) : [], mine = groups.get(root); groups.delete(root);
      const overall = [...shared, ...(mine ? rowsFor({ homes: [root], owns: mine.owns }) : [])]; if (overall.length) made.push(noteOf([root], mine ? [...mine.owns, ...all.owns.filter((own) => !mine.owns.includes(own) && [...facts.get(own).details].some((detail) => wide.has(keyOf(detail))))] : all.owns.filter((own) => [...facts.get(own).details].some((detail) => wide.has(keyOf(detail)))), overall));
      for (const group of groups.values()) { const rows = rowsFor(group); if (rows.length) made.push(noteOf(group.homes, group.owns, rows)); }
      return made.length < loose.length ? [...notes.filter((note) => !loose.includes(note)), ...made] : notes;
    };
    const byNumber = new Map(result.changes.map((change) => [change.n, change]));
    const sum = (value) => { const found = String(value).match(/-?[0-9]+([.][0-9]+)?/g); return found ? found.reduce((total, part) => total + Number(part), 0) : NaN; };
    const rgb = (value) => { const colour = DiffAnything.colourOf(value); if (!colour || colour[0] !== "#") return null; return [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16)); };
    const tone = (row) => {
      const [a, b] = [rgb(row.before), rgb(row.after)];
      if (!a) return "added"; if (!b) return "removed";
      const light = (c) => (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255;
      const vivid = (c) => (Math.max(...c) - Math.min(...c)) / 255;
      if (vivid(a) > 0.06 || vivid(b) > 0.06) { const hue = (c) => Math.atan2(Math.sqrt(3) * (c[1] - c[2]), 2 * c[0] - c[1] - c[2]); let turn = Math.abs(hue(a) - hue(b)); if (turn > Math.PI) turn = 2 * Math.PI - turn; if (turn > 0.5 || Math.abs(vivid(a) - vivid(b)) > 0.25) return "new"; }
      return light(b) > light(a) ? "lighter" : "darker";
    };
    const SPACING = ["padding", "gap", "height", "width", "margin", "size", "min ", "max ", "position"];
    const phrase = (row, note) => {
      const prop = (row.property || note.title || "").toLowerCase().replace("color", "colour");
      if (row.before === undefined || row.after === undefined) return row.property || note.title;
      const up = sum(row.after) > sum(row.before);
      if (row.color) {
        const what = prop.startsWith("text") ? "text" : prop.startsWith("background") ? "background" : prop.startsWith("border") ? "border" : "colour";
        const how = tone(row);
        if (how === "added" || how === "removed") return what[0].toUpperCase() + what.slice(1) + " " + (what === "colour" ? "" : "colour ") + how;
        if (how === "new") return what === "colour" ? "New colour" : "New " + what + " colour";
        return how[0].toUpperCase() + how.slice(1) + " " + what;
      }
      if (prop.startsWith("radius")) return up ? "Rounder corners" : "Squarer corners";
      if (prop.startsWith("font size")) return up ? "Larger text" : "Smaller text";
      if (prop.startsWith("weight")) return up ? "Bolder text" : "Lighter-weight text";
      if (prop.startsWith("padding")) return up ? "More room inside" : "Less room inside";
      if (prop.startsWith("gap")) return up ? "More space between" : "Less space between";
      if (prop.startsWith("height")) return up ? "Taller" : "Shorter";
      if (prop.startsWith("width")) return up ? "Wider" : "Narrower";
      if (prop.startsWith("letter spacing")) return row.after === "normal" || !up ? "Tighter lettering" : "Looser lettering";
      if (prop === "case") return row.after === "none" ? "No longer all caps" : "Now " + row.after;
      if (prop.startsWith("align")) return "Aligned " + row.after;
      if (prop.startsWith("border")) return up ? "Border added" : "Border removed";
      return row.property || note.title;
    };
    // Small means small: a few pixels, or a few percent. A big change in size or room is a restyle.
    const spacing = (row, note) => {
      const prop = (row.property || note.title || "").toLowerCase();
      if (row.text || row.color || !SPACING.some((word) => prop.startsWith(word))) return false;
      const [a, b] = [sum(row.before), sum(row.after)];
      return !(Math.abs(a - b) > 8 && Math.abs(a - b) / Math.max(1, Math.abs(a)) > 0.15);
    };
    for (const note of result.notes) {
      const members = note.changes.map((n) => byNumber.get(n)).filter(Boolean);
      const moved = note.rows.some((row) => /^Moved/.test(row.property || ""));
      const copy = note.rows.some((row) => row.text || /^Copy/.test(row.property || ""));
      note.tier = note.written || note.kind === "added" || note.kind === "removed" || copy || moved || members.some((change) => change.kind === "state" || change.replaced) ? 1
        : note.rows.length && note.rows.every((row) => spacing(row, note)) ? 3 : 2;
      if (note.written) continue;
      // The line shows which element, and the struck and underlined words show the wording.
      note.rows = note.rows.filter((row) => !row.text && !/^Copy/.test(row.property || ""));
      const phrases = note.rows.filter((row) => !row.text).map((row) => phrase(row, note));
      note.calm = { where: subject(note, members).replace(/^The “([^”]+)” ([a-z ]+)$/, "$1 $2"), phrases };
      note.calm.phrases = note.rows.filter((row) => !row.text).map((row) => { const name = String(row.property || note.title || "").replace(/olor/g, "olour"); return name ? name[0].toUpperCase() + name.slice(1) : ""; });
      if (note.kind === "added" || note.kind === "removed") note.calm.lead = note.kind === "added" ? "New" : "Removed";
      else if (copy) note.calm.lead = note.rows.length ? "Reworded and restyled" : "Reworded";
      else if (note.rows.length === 1) note.calm.lead = phrases[0];
      else note.calm.lead = note.rows.every((row) => row.color || /colour|color/i.test(row.property || "")) ? "Recoloured" : "Restyled";
    }
    const order = (note) => note.tier;
    result.notes = result.notes.map((note, index) => ({ note, index })).sort((a, b) => order(a.note) - order(b.note) || a.index - b.index).map((entry) => entry.note);
    // A drawing is made of parts with no words on them. Their widths and radii mean nothing to a reader,
    // so the parts of one drawing are one annotation: it was redrawn.
    const bare = (own) => own && !own.textContent.trim() && !/^(INPUT|TEXTAREA|SELECT|IMG)$/i.test(own.tagName);
    const drawings = new Map();
    for (const note of result.notes) {
      if (note.written || !note.calm || note.named) continue;
      const owns = note.changes.map((n) => byNumber.get(n)).filter(Boolean).map((change) => (change.afterId !== undefined && recorded.after.elements.get(change.afterId)) || recorded.before.elements.get(change.beforeId)).filter(Boolean);
      if (!owns.length || !owns.every(bare)) continue;
      let top = owns[0];
      while (top.parentElement && top.parentElement !== top.ownerDocument.body && !top.parentElement.textContent.trim()) top = top.parentElement;
      if (top === owns[0]) continue;
      const key = top.tagName + "|" + classOf(top);
      drawings.set(key, (drawings.get(key) || []).concat(note));
    }
    for (const parts of drawings.values()) {
      if (parts.length < 2) continue;
      const first = parts[0];
      first.changes = parts.flatMap((note) => note.changes);
      first.rows = [];
      first.tier = Math.min(...parts.map((note) => note.tier));
      first.calm = { where: "Illustration", lead: "Redrawn", phrases: [] };
      result.notes = result.notes.filter((note) => note === first || !parts.includes(note));
    }
    // Two annotations a reader would see under the same name are one annotation.
    const named = new Map();
    for (const note of [...result.notes]) {
      if (note.written || !note.calm || note.kind !== "changed" || !note.rows.length || note.rows.some((row) => row.text)) continue;
      const first = /^([0-9]+ places|One element|One area)$/.test(note.calm.where) ? note : named.get(note.calm.where);
      if (first === note) continue;
      if (!first) { named.set(note.calm.where, note); continue; }
      first.rows = first.rows.concat(note.rows);
      first.calm.phrases = first.calm.phrases.concat(note.calm.phrases);
      first.changes = first.changes.concat(note.changes);
      first.tier = Math.min(first.tier, note.tier);
      first.calm.lead = "Restyled";
      result.notes = result.notes.filter((other) => other !== note);
    }
    // Every annotation stays on the picture: none is folded away as a small adjustment.
    result.also = [];
    result.small = [];
    // Wording that a written note already speaks about is marked on its words, and is not a change of its own.
    const spoken = new Set(result.notes.filter((note) => note.written).flatMap((note) => note.changes));
    result.gather = gather;
    const total = result.notes.filter((note) => note.written || note.kind !== "changed" || note.rows.length || !note.changes.every((n) => spoken.has(n))).length;
    result.count = total;
  }

  // Plain copy that was added or removed is marked on its own words in the picture, as a changed word is,
  // so it needs no annotation. A thing (a button, a column) keeps its annotation as well.
  function quietWhole(result, recorded, frames) {
    const byNumber = new Map(result.changes.map((change) => [change.n, change]));
    const clear = (colour) => !colour || colour === "transparent" || colour.replace(/ /g, "").endsWith(",0)");
    for (const note of result.notes) {
      if (note.written || (note.kind !== "added" && note.kind !== "removed")) continue;
      const side = note.kind === "added" ? "after" : "before";
      const view = frames[side].contentWindow;
      const boxed = (node) => { const style = view.getComputedStyle(node); return !clear(style.backgroundColor) || style.backgroundImage !== "none" || parseFloat(style.borderTopWidth) > 0 || parseFloat(style.borderLeftWidth) > 0; };
      const plain = note.changes.every((n) => {
        const change = byNumber.get(n);
        const own = change && recorded[side].elements.get(side === "before" ? change.beforeId : change.afterId);
        if (!own || !own.textContent.trim()) return false;
        // Plain copy has no surface of its own and holds nothing but words.
        return !/^(BUTTON|A|INPUT|SELECT|TEXTAREA|LABEL)$/.test(own.tagName) && !boxed(own) && ![...own.querySelectorAll("*")].some((node) => boxed(node) || /^(BUTTON|INPUT|SELECT|TEXTAREA|IMG|SVG)$/i.test(node.tagName));
      });
      if (plain) note.silent = true;
    }
  }

  // Nothing is drawn around a changed thing: the annotation beside the picture says where it is.
  function plainMarks(frames) {
    for (const side of ["before", "after"]) {
      const inner = frames[side].contentWindow.document;
      const quiet = inner.createElement("style");
      quiet.textContent = "#critter-change-islands .critter-wash { border-color: transparent !important; background: none !important; }";
      inner.head.appendChild(quiet);
    }
  }

  // Two colours a reader could not tell apart as swatches, or one that is not a colour at all.
  function closeColours(row) {
    if (!row.color || row.beforeGradient || row.afterGradient) return false;
    const [a, b] = [row.before, row.after].map((value) => DiffAnything.colourOf(value));
    if (![a, b].every((colour) => /^#[0-9a-f]{6}/i.test(colour))) return true;
    const [x, y] = [a, b].map((colour) => [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16)));
    return Math.hypot(2 * (x[0] - y[0]), 3 * (x[1] - y[1]), x[2] - y[2]) / Math.sqrt(14) < 12;
  }

  // One note as it reads in the margin.
  function noteNode(note) {
    const node = element("div", "note-box");
    node.dataset.kind = note.kind;
    if (note.written) node.dataset.written = "true"; node.dataset.about = (note.changes || []).join(" "); if (note.check) node.dataset.check = "true";
    if (note.tier) node.dataset.tier = String(note.tier);
    if (note.calm) {
      const title = element("div", "note-title");
      // The bold line names the thing and every line under it is one exact change.
      const exact = Boolean(note.calm.lead);
      title.appendChild(element("span", "note-name", note.calm.where));
      node.appendChild(title);
      const plain = note.rows.filter((row) => !row.text);
      const folded = plain.length > 1 && !exact;
      // Two kinds of text and no more: the bold line says what happened, the plain line says to what and by how much.
      const detail = element("div", "note-detail");
      if (exact && !plain.length) detail.appendChild(element("span", "", /^Reworded/.test(note.calm.lead) ? "Reworded" : note.calm.lead === "New" ? "Added" : note.calm.lead));
      if (exact) node.dataset.spec = "true";
      if (folded) (exact ? detail : node).appendChild(element(exact ? "span" : "div", "note-phrases", note.calm.phrases.join(", ").replace(/, ([A-Z])/g, (all, letter) => ", " + letter.toLowerCase())));
      const rows = element("div", "note-rows");
      for (const row of note.rows) {
        if (!row.text && folded) continue;
        if (row.before === undefined || row.after === undefined) { rows.appendChild(element("span", "note-row", exact ? note.calm.phrases[plain.indexOf(row)] : row.property)); continue; }
        const line = element("span", "note-row" + (row.text ? " copy" : ""));
        if (!row.text) line.appendChild(element("span", "prop", note.calm.phrases[plain.indexOf(row)]));
        // With a long name there is no room left for two colour codes on the line.
        if (row.color && !line.dataset.long && String(note.calm.phrases[plain.indexOf(row)]).length > 20) line.dataset.long = "true";
        const value = (className, raw, gradient) => {
          const cell = element("span", "value " + className);
          if (row.text) cell.textContent = "“" + raw + "”";
          else if (gradient) {
            const swatch = element("span", "swatch wide"); swatch.style.background = gradient.css;
            const ends = gradient.stops.length > 1 ? [gradient.stops[0], gradient.stops[gradient.stops.length - 1]] : gradient.stops;
            cell.append(swatch, element("span", "hex", ends.join("–") || "gradient"));
          }
          else if (row.color) { const colour = DiffAnything.colourOf(raw); const swatch = element("span", "swatch"); swatch.style.background = colour === "none" ? "linear-gradient(135deg, #fff 45%, #dc2626 45%, #dc2626 55%, #fff 55%)" : colour; cell.append(swatch, element("span", "hex", colour)); }
          else cell.textContent = DiffAnything.tidyValue(row, raw);
          return cell;
        };
        if (row.text && !row.before) line.append(value("new", row.after));
        else if (row.text && !row.after) line.append(value("old", row.before));
        else if (exact) { const pair = element("span", "note-pair"); pair.append(value("old", row.before, row.beforeGradient), element("span", "arrow", "→"), value("new", row.after, row.afterGradient)); line.append(pair); }
        else line.append(value("old", row.before, row.beforeGradient), element("span", "arrow", "→"), value("new", row.after, row.afterGradient));
        if (row.more) line.classList.add("many");
        for (const next of row.more || []) { const pair = element("span", "note-pair"), cell = (raw, side) => { const made = value(side, raw); if (next.color) return made; made.textContent = DiffAnything.tidyValue(next, raw); return made; }; pair.append(cell(next.before, "old"), element("span", "arrow", "→"), cell(next.after, "new")); const last = line.lastElementChild; last.append(element("span", "comma", ",")); line.append(" ", pair); }
        if (closeColours(row)) line.dataset.close = "true";
        rows.appendChild(line);
      }
      if (rows.childNodes.length) (exact ? detail : node).appendChild(rows);
      if (exact) { node.dataset.two = "true"; node.appendChild(detail); }
      if (note.say) node.appendChild(element("div", "note-say", note.say));
      // Changes to things inside this one, each on a line in the same plain type.
      for (const inner of note.inner || []) {
        const made = noteNode({ ...inner, inner: null });
        const line = element("div", "note-sub");
        line.appendChild(element("span", "", inner.calm ? inner.calm.where + ":" : inner.title || ""));
        const theirs = made.querySelector(".note-detail");
        if (theirs) line.appendChild(theirs);
        node.appendChild(line);
      }
      return node;
    }
    const title = element("div", "note-title");
    if (note.kind === "added") title.appendChild(element("span", "kind", "New"));
    if (note.kind === "removed") title.appendChild(element("span", "kind", "Removed"));
    // An element is called by the words on it where it has some.
    if (note.title) title.appendChild(document.createTextNode(note.title));
    else if (note.quote) title.appendChild(document.createTextNode("“" + note.quote + "”"));
    if (note.title && note.quote) title.appendChild(element("span", "quote", "“" + note.quote + "”"));
    if (note.count) title.appendChild(element("span", "count", !note.title && note.quote ? "and " + (note.count - 1) + " more" : "×" + note.count));
    if (note.inside) title.appendChild(element("span", "quote", "in " + note.inside));
    if (title.childNodes.length) node.appendChild(title);
    if (note.say) node.appendChild(element("div", "note-say", note.say));
    if (note.on) node.appendChild(element("div", "note-on", note.on));
    if (note.unshown) node.appendChild(element("div", "note-unshown", note.unshown + (note.unshown === 1 ? " measured value" : " measured values") + " not shown here"));
    const rows = element("div", "note-rows");
    for (const row of note.rows) {
      const line = element("span", "note-row");
      if (row.text) {
        // Copy: the words themselves, old then new.
        line.classList.add("copy");
        line.appendChild(element("span", "prop", !row.before ? "Copy added" : !row.after ? "Copy removed" : "Copy"));
        if (row.before) line.appendChild(element("span", "value old", "“" + row.before + "”"));
        if (row.before && row.after) line.appendChild(element("span", "arrow", "→"));
        if (row.after) line.appendChild(element("span", "value new", "“" + row.after + "”"));
        rows.appendChild(line);
        continue;
      }
      const label = [row.property.replace("color", "colour"), row.side].filter(Boolean).join(" ");
      if (label) line.appendChild(element("span", "prop", label));
      if (row.before !== undefined && row.after !== undefined) {
        const value = (className, raw, gradient) => {
          const cell = element("span", "value " + className);
          if (gradient) {
            const swatch = element("span", "swatch wide");
            swatch.style.background = gradient.css;
            const ends = gradient.stops.length > 1 ? [gradient.stops[0], gradient.stops[gradient.stops.length - 1]] : gradient.stops;
            cell.append(swatch, element("span", "hex", ends.join("–") || "gradient"));
          } else if (row.color) {
            const colour = DiffAnything.colourOf(raw);
            const swatch = element("span", "swatch");
            swatch.style.background = colour === "none" ? "linear-gradient(135deg, #fff 45%, #dc2626 45%, #dc2626 55%, #fff 55%)" : colour;
            cell.append(swatch, element("span", "hex", colour === "none" ? "none" : colour));
          } else cell.textContent = DiffAnything.tidyValue(row, raw);
          return cell;
        };
        const pair = element("span", "note-pair");
        pair.append(value("old", row.before, row.beforeGradient), element("span", "arrow", "→"), value("new", row.after, row.afterGradient));
        line.append(pair);
        if (closeColours(row)) line.dataset.close = "true";
      }
      rows.appendChild(line);
    }
    if (note.rows.length) node.appendChild(rows);
    return node;
  }

  function shapeOnly(note) {
    const names = note.rows.map((row) => row.property || note.title);
    return !note.written && note.kind === "changed" && !(note.inner || []).length && names.length > 0 && names.every((name) => /^(Radius|Padding|Margin|Gap|Row gap|Column gap|Height|Width|Shadow)$/.test(name));
  }

  // A close-up for a note that is only about shape or spacing: the same place on both sides, enlarged alike and
  // lined up on the same edge, before on the left and after on the right, so the change is the step between them.
  function closeUp(note, byNumber, frames, lead, room = WINDOW) {
    let names = new Set(note.rows.map((row) => row.property || note.title));
    const has = (...list) => list.some((name) => names.has(name));
    const number = (value) => parseFloat(value) || 0;
    const EDGES = ["Top", "Right", "Bottom", "Left"];
    const measure = (own) => {
      const style = own.ownerDocument.defaultView.getComputedStyle(own), box = own.getBoundingClientRect();
      return { own, x: box.left, y: box.top, width: box.width, height: box.height,
        radius: Math.min(/%/.test(style.borderTopLeftRadius) ? number(style.borderTopLeftRadius) / 100 * box.width : number(style.borderTopLeftRadius), box.width / 2, box.height / 2),
        gap: [number(style.rowGap), number(style.columnGap)], line: EDGES.map((edge) => number(style["border" + edge + "Width"])), pad: EDGES.map((edge) => number(style["padding" + edge])), margin: EDGES.map((edge) => number(style["margin" + edge])),
        kids: [...own.children].map((kid) => kid.getBoundingClientRect()).filter((kid) => kid.width > 0 && kid.height > 0) };
    };
    // Of several alike it shows the one its line goes to.
    let sides = null, shown = null, reworded = false;
    const picked = typeof note.closeUp === "number" ? [note.closeUp] : [];
    for (const n of [...picked, ...(lead === undefined ? [] : [lead]), ...note.changes]) {
      const change = byNumber.get(n);
      const [old, fresh] = change ? [board.recorded.before.elements.get(change.beforeId), board.recorded.after.elements.get(change.afterId)] : [];
      if (!old || !fresh || !old.isConnected || !fresh.isConnected || !change.details.length) continue;
      // One that was picked is shown for whatever changed on it. Of the rest, one that has the note's change on itself.
      if (note.closeUp) names = new Set(change.details.map((detail) => detail.property));
      else if (!change.details.some((detail) => names.has(detail.property))) continue;
      sides = [measure(old), measure(fresh)]; shown = n; reworded = change.details.some((detail) => detail.property === "Text");
      break;
    }
    if (!sides || sides.some((side) => !side.width || !side.height)) return null;
    const [was, now] = sides;

    // For each side the corner of the window, in that side's own pixels, and what is shaded or outlined there.
    // Both windows are one size, so both sides are enlarged alike.
    let size = null, at = null, strips = null, pane = room / 2, stacked = false;
    // Space is shown as space. So is a shape, when nothing but the shape changed. Anything else is shown as it looks.
    const space = has("Gap", "Row gap", "Column gap", "Margin", "Padding");
    const plain = Boolean(note.closeUp) && !space && !shapeOnly({ ...note, written: false, kind: "changed", inner: [], rows: [...names].map((property) => ({ property })) });
    const start = (side, strip) => Math.max(strip.x, Math.min(strip.x + strip.width - 20, side.kids.length ? Math.min(...side.kids.map((kid) => kid.left)) : strip.x)) - 5;
    // In a grid the first two things can sit side by side when it is the space between the rows that changed. Then
    // the first thing and the one under it are the two to show.
    if (has("Gap", "Row gap") && sides.every((side) => side.kids.length > 2) && Math.abs(was.gap[0] - now.gap[0]) > 0.4 && Math.abs(was.gap[1] - now.gap[1]) <= 0.4) for (const side of sides) { const first = side.kids[0], under = side.kids.find((kid) => kid.top >= first.bottom - 1 && kid.left < first.right && kid.right > first.left); if (under) side.kids = [first, under]; }
    if (has("Gap", "Row gap", "Column gap") && sides.every((side) => side.kids.length > 1)) {
      // Two neighbours with nothing but the gap between them, the same two on both sides: a margin of their own
      // would make the space more than the note says. Else the first two, with no amount on it.
      const between = (side, index) => { const [a, b] = [side.kids[index], side.kids[index + 1]]; return !a || !b ? null : b.top >= a.bottom - 1 ? ["down", b.top - a.bottom, side.gap[0]] : b.left >= a.right - 1 ? ["along", b.left - a.right, side.gap[1]] : null; };
      let pair = 0, exact = false;
      for (let index = 0; index < Math.min(...sides.map((side) => side.kids.length)) - 1 && !exact; index += 1) {
        const found = sides.map((side) => between(side, index));
        if (found.every((one) => one && one[0] === found[0][0] && Math.abs(one[1] - one[2]) < 0.6)) { pair = index; exact = true; }
      }
      const found = sides.map((side) => between(side, pair));
      if (found.some((one) => !one || one[0] !== found[0][0])) return null;
      const down = found[0][0] === "down";
      strips = sides.map((side) => {
        const [a, b] = [side.kids[pair], side.kids[pair + 1]];
        return down ? { quiet: !exact, x: Math.min(a.left, b.left), y: a.bottom, width: Math.max(a.right, b.right) - Math.min(a.left, b.left), height: b.top - a.bottom, flat: true }
          : { quiet: !exact, x: a.right, y: Math.min(a.top, b.top), width: b.left - a.right, height: Math.max(a.height, b.height), level: a.height <= b.height ? a.top + a.height / 2 : b.top + b.height / 2 };
      });
    } else if (has("Margin")) {
      const edge = [2, 0, 1, 3].find((edge) => Math.abs(now.margin[edge] - was.margin[edge]) > 0.4);
      if (edge === undefined) return null;
      strips = sides.map((side) => {
        const deep = Math.max(0, side.margin[edge]), { x, y, width: w, height: h } = side;
        return edge === 2 ? { x, y: y + h, width: w, height: deep, flat: true } : edge === 0 ? { x, y: y - deep, width: w, height: deep, flat: true }
          : { x: edge === 1 ? x + w : x - deep, y, width: deep, height: h, level: y + Math.min(h, 40) / 2 };
      });
    }
    const drawn = sides.map(() => ({ shade: [], says: [] }));
    const look = () => {
      // The thing itself: its box where it has a surface, else the words on it.
      const focus = sides.map((side) => {
        const { own } = side, style = own.ownerDocument.defaultView.getComputedStyle(own), box = { x: side.x, y: side.y, width: side.width, height: side.height };
        const clear = /^(transparent|rgba\(.*, 0\))$/.test(style.backgroundColor) && style.backgroundImage === "none" && !side.line.some(Boolean) && style.boxShadow === "none";
        if (own.ownerSVGElement || !clear || !own.textContent.trim()) return { ...box, solid: true };
        const range = own.ownerDocument.createRange(); range.selectNodeContents(own); const words = range.getBoundingClientRect();
        return words.width ? { x: words.left, y: words.top, width: words.width, height: words.height } : box;
      });
      const [wide, tall] = [Math.max(...focus.map((box) => box.width)), Math.max(...focus.map((box) => box.height))];
      // Something long is shown before above after, so its words can be read; anything else side by side.
      stacked = wide > tall * 2.2 && wide > 44; pane = stacked ? room : room / 2;
      // A few pixels too long is shown whole, a little smaller.
      const wordy = Math.max(...sides.map(({ own }) => { const range = own.ownerDocument.createRange(); range.selectNodeContents(own); return own.textContent.trim() ? range.getBoundingClientRect().width : 0; }));
      const most = stacked ? (wide + 10 <= (note.roomy ? 260 : 176) ? Math.max(176, wide + 10) : Math.min(note.roomy ? 260 : 176, Math.max(140, wordy + 28))) : wide + 10 <= 116 ? 116 : 76, whole = wide + 10 <= most;
      size = { width: Math.min(most, Math.max(wide + 10, stacked ? 90 : 34)) };
      // Bare words have other lines close above and below: the window stops short of them.
      const solid = focus.every((box) => box.solid);
      size.height = Math.min(solid ? Math.max(tall + 10, size.width * (stacked ? 0.2 : 0.7)) : tall + 4, stacked ? (note.roomy ? 90 : 48) : 70);
      // Where the first words that changed are on each side: the first line of marks.
      const marked = focus.map((box, index) => {
        if (!reworded) return null;
        const marks = [...frames[index ? "after" : "before"].contentWindow.document.querySelectorAll("#critter-change-islands .critter-annotation")].map((mark) => mark.getBoundingClientRect())
          .filter((mark) => mark.width > 0 && mark.height > 4 && mark.left >= box.x - 3 && mark.right <= box.x + box.width + 3 && mark.top >= box.y - 4 && mark.bottom <= box.y + box.height + 6);
        if (!marks.length) return null;
        const top = Math.min(...marks.map((mark) => mark.top)), row = marks.filter((mark) => mark.top < top + mark.height / 2).sort((a, b) => a.left - b.left);
        const right = Math.max(...row.map((mark) => mark.right));
        return { left: row[0].left, right: right - row[0].left < size.width - 8 ? right : Math.min(row[0].right, row[0].left + size.width - 48), top, height: row[0].height };
      });
      // Words were only added, or only taken out: the other side is shown at the word they come after.
      const bare = marked.findIndex((mark) => !mark);
      if (reworded && bare >= 0 && marked[1 - bare]) {
        const texts = sides.map(({ own }) => own.textContent.replace(/\s+/g, " ").trim()), first = DiffAnything.wordRuns(texts[0], texts[1])[0], own = sides[bare].own, walker = own.ownerDocument.createTreeWalker(own, 4);
        let left = first && first.kind === "same" ? first.words.length : 1;
        for (let text = walker.nextNode(); text && left > 0; text = walker.nextNode()) for (const word of text.data.matchAll(/\S+/g)) {
          left -= 1; if (left) continue; const range = own.ownerDocument.createRange(); range.setStart(text, word.index); range.setEnd(text, word.index + word[0].length); const box = range.getBoundingClientRect();
          if (box.width) marked[bare] = { left: box.left, right: box.right, top: box.top, height: box.height }; break;
        }
      }
      // A passage of several lines is shown at the line where its words first changed.
      const line = Math.max(0, ...marked.map((mark) => (mark ? mark.height : 0))), lines = stacked && marked.every(Boolean) && sides.some(({ own }) => {
        const range = own.ownerDocument.createRange(); range.selectNodeContents(own);
        return range.getBoundingClientRect().height > line * 1.8;
      });
      if (lines) size.height = line + 6;
      const low = tall + (solid ? 10 : 4) <= size.height + 0.5;
      at = focus.map((box, index) => {
        // Too long to show whole: the part with the words on it.
        // Bare words start level with each other. A thing with a surface sits in the middle.
        let x = box.solid ? box.x + box.width / 2 - size.width / 2 : box.x - 5;
        if (!whole) {
          const own = sides[index].own, range = own.ownerDocument.createRange(); range.selectNodeContents(own);
          const words = own.textContent.trim() && stacked ? range.getBoundingClientRect() : null;
          x = words && words.width ? Math.max(box.x - 5, Math.min(words.left + words.width / 2 - size.width / 2, box.x + box.width + 5 - size.width)) : box.x - 5;
          if (marked[index]) {
            // The words that changed are what it is for, so they are in view, clear of where the ends fade.
            const { left, right } = marked[index];
            if (lines) x = Math.max(box.x - 5, Math.min((left + right) / 2 - size.width / 2, box.x + box.width + 5 - size.width));
            const clear = Math.max(4, Math.min(24, (size.width - (right - left)) / 2));
            if (right > x + size.width - clear) x = Math.min(right + clear, box.x + box.width + 5) - size.width;
            if (left < x + clear) x = Math.max(left - clear, box.x - 5);
          }
        }
        return { x, y: lines ? marked[index].top + marked[index].height / 2 - size.height / 2 : low ? box.y + box.height / 2 - size.height / 2 : box.y - 5 };
      });
    };
    if (plain) look();
    else if (strips) {
      const flat = strips[0].flat, most = Math.max(...strips.map((strip) => (flat ? strip.height : strip.width)));
      size = flat ? { width: Math.max(38, (most + 22) / 1.25) } : { width: Math.max(30, most + 20) };
      size.height = flat ? most + 24 : size.width * 1.1;
      // Lined up on the edge the space starts from.
      at = strips.map((strip, index) => (flat ? { x: start(sides[index], strip), y: strip.y - 13 } : { x: strip.x - 10, y: strip.level - size.height / 2 }));
      strips.forEach((strip, index) => {
        if (strip.width <= 0.2 || strip.height <= 0.2) return;
        drawn[index].shade.push(strip);
        if (!strip.quiet) drawn[index].says.push({ box: strip, value: flat ? strip.height : strip.width });
      });
    } else if (has("Padding")) {
      const inner = (side) => ({ x: side.x + side.line[3], y: side.y + side.line[0], width: side.width - side.line[1] - side.line[3], height: side.height - side.line[0] - side.line[2] });
      const hole = (box, pad) => ({ x: box.x + pad[3], y: box.y + pad[0], width: Math.max(0, box.width - pad[1] - pad[3]), height: Math.max(0, box.height - pad[0] - pad[2]) });
      // The corner where the padding changed: top left if it did there.
      const moved = EDGES.map((edge, index) => Math.abs(now.pad[index] - was.pad[index]) > 0.4);
      const [right, low] = [!moved[3] && moved[1], !moved[0] && moved[2]];
      const deep = Math.max(...sides.flatMap((side) => side.pad.filter((pad, index) => moved[index])));
      const tall = Math.max(now.height, was.height) <= deep * 2 + 24 ? Math.max(now.height, was.height) + 8 : deep + 20;
      size = { width: Math.max(34, tall / 1.25, deep + 20), height: tall };
      at = sides.map((side) => ({ x: right ? side.x + side.width + 4 - size.width : side.x - 4, y: low ? side.y + side.height + 4 - size.height : side.y - 4 }));
      sides.forEach((side, index) => {
        const box = inner(side), inside = hole(box, side.pad), across = low ? 2 : 0, along = right ? 1 : 3;
        drawn[index].shade.push({ ...box, radius: Math.max(0, side.radius - side.line[0]), hole: inside });
        // Each amount is said once: on the band across, and on the one down the side where that is another amount.
        const top = { x: box.x, y: low ? inside.y + inside.height : box.y, width: box.width, height: side.pad[across] }, edge = { x: right ? inside.x + inside.width : box.x, y: inside.y, width: side.pad[along], height: inside.height };
        const same = sides.every((one) => Math.abs(one.pad[across] - one.pad[along]) < 0.1);
        if (moved[across]) drawn[index].says.push({ box: top, value: side.pad[across] });
        if (moved[along] && !(moved[across] && same)) drawn[index].says.push({ box: edge, value: side.pad[along] });
      });
    } else if (has("Height", "Width")) {
      // Anything large shows its own size well enough in the picture.
      const [wide, tall] = [Math.max(now.width, was.width), Math.max(now.height, was.height)];
      if (wide > 90 || tall > 74) { if (!note.closeUp) return null; look(); } else {
      size = { width: Math.max(wide + 10, 24) }; size.height = Math.max(tall + 10, size.width * 0.7);
      // Standing on the same line, so the taller one is seen to be taller.
      at = sides.map((side) => ({ x: side.x + side.width / 2 - size.width / 2, y: side.y + side.height - size.height + (size.height - tall) / 2 }));
      }
    } else if (has("Radius")) {
      const most = Math.min(48, Math.max(now.radius, was.radius)), tall = Math.max(18, most + 8);
      size = { width: tall, height: tall };
      at = sides.map((side) => ({ x: side.x - 4, y: side.y - 4 }));
    } else if (note.closeUp) look();
    else return null;
    if (size.width > (note.roomy ? 270 : 180) || size.height > 150) return null;

    // Lines of words: a window does not cut one through the middle of its letters if it can start or stop elsewhere.
    const words = sides.map(({ own }, index) => {
      const inner = own.ownerDocument, found = [], [left, right] = [at[index].x, at[index].x + size.width];
      const walker = inner.createTreeWalker(inner.body, 4);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim() || node.parentElement.closest("#critter-change-islands, script, style")) continue;
        const range = inner.createRange(); range.selectNodeContents(node);
        const under = node.parentElement;
        for (const box of range.getClientRects()) if (box.width > 0 && box.right > left && box.left < right) found.push({ left: box.left, right: box.right, top: box.top, bottom: box.bottom, under });
      }
      // What is typed in a field is not in the page's own text.
      for (const under of inner.querySelectorAll("input, textarea, select")) {
        const box = under.getBoundingClientRect(), line = 2;
        if (box.width > 0 && (under.value || under.placeholder) && box.right > left && box.left < right) found.push({ left: box.left + line, right: box.right - line, top: box.top + line, bottom: box.bottom - line, under });
      }
      return found;
    });
    if (strips && strips[0].flat) {
      const cut = (index, y) => words[index].filter((box) => y > box.top + 1 && y < box.bottom - 1).length;
      let best = null;
      for (let up = -6; up <= 9; up += 1) for (let more = -6; more <= 9; more += 1) {
        const cost = at.reduce((sum, corner, index) => sum + cut(index, corner.y - up) + cut(index, corner.y + size.height + more), 0) * 60 + Math.abs(up) + Math.abs(more);
        if (!best || cost < best.cost) best = { cost, up, more };
      }
      at.forEach((corner) => { corner.y -= best.up; }); size.height += best.up + best.more;
    }

    const zoom = pane / size.width, high = Math.round(size.height * zoom);
    const node = element("div", "window"); node.style.width = room + "px"; node.style.height = high * (stacked ? 2 : 1) + "px"; node.setAttribute("aria-hidden", "true"); node.dataset.change = shown;
    if (stacked) node.dataset.stacked = "true";
    const make = (name, attributes) => { const made = document.createElementNS("http://www.w3.org/2000/svg", name); for (const [key, value] of Object.entries(attributes)) made.setAttribute(key, value); return made; };
    const panes = sides.map((side, index) => {
      const { own } = side, corner = at[index], from = frames[index ? "after" : "before"], half = element("div", "pane"), frame = element("iframe"), svg = make("svg", {});
      half.dataset.pane = index ? "after" : "before";
      frame.tabIndex = -1; frame.style.width = from.offsetWidth + "px"; frame.style.height = from.offsetHeight + "px";
      frame.style.transform = "translate(" + (-corner.x * zoom) + "px," + (-corner.y * zoom) + "px) scale(" + zoom + ")";
      const [px, py] = [(value) => (value - corner.x) * zoom, (value) => (value - corner.y) * zoom];
      // Words that run out of the window fade in to what they sit on instead of stopping mid letter.
      for (const box of words[index]) {
        if (box.bottom <= corner.y || box.top >= corner.y + size.height) continue;
        const colour = "rgb(" + (groundOf(box.under) || [255, 255, 255]).slice(0, 3).join(",") + ")";
        // A sliver of a line that belongs to something else, above or below the words shown.
        if (plain && !own.contains(box.under) && (box.top < corner.y || box.bottom > corner.y + size.height)) { svg.append(make("rect", { x: px(box.left) - 1, y: py(box.top), width: (box.right - box.left) * zoom + 2, height: (box.bottom - box.top) * zoom, fill: colour })); continue; }
        for (const right of [true, false]) {
          if (right ? box.right <= corner.x + size.width + 1 : box.left >= corner.x - 1) continue;
          const id = "fade" + (closeUp.count = (closeUp.count || 0) + 1), fade = make("linearGradient", { id });
          fade.append(make("stop", { offset: 0, "stop-color": colour, "stop-opacity": right ? 0 : 1 }), make("stop", { offset: 1, "stop-color": colour, "stop-opacity": right ? 1 : 0 }));
          svg.append(fade, make("rect", { x: right ? pane - 20 : 0, y: py(box.top), width: 20, height: (box.bottom - box.top) * zoom, fill: "url(#" + id + ")" }));
        }
      }
      const ground = groundOf(own), pale = !ground || light(ground) > 0.72, dark = has("Padding") && !strips && !pale, vivid = pale && ground && Math.max(...ground.slice(0, 3)) - Math.min(...ground.slice(0, 3)) > 90;
      const round = (box) => {
        const [l, t, r, b] = [px(box.x), py(box.y), px(box.x + box.width), py(box.y + box.height)], q = Math.min(box.radius || 0, box.width / 2, box.height / 2) * zoom;
        return "M" + (l + q) + " " + t + "H" + (r - q) + "A" + q + " " + q + " 0 0 1 " + r + " " + (t + q) + "V" + (b - q) + "A" + q + " " + q + " 0 0 1 " + (r - q) + " " + b + "H" + (l + q) + "A" + q + " " + q + " 0 0 1 " + l + " " + (b - q) + "V" + (t + q) + "A" + q + " " + q + " 0 0 1 " + (l + q) + " " + t + "Z";
      };
      for (const box of drawn[index].shade) svg.append(make("path", { class: "space", d: round(box) + (box.hole ? round(box.hole) : ""), "fill-rule": "evenodd", fill: dark || vivid ? "#fff" : "var(--shape)", "fill-opacity": vivid ? 0.5 : dark ? 0.34 : 0.26 }));
      // The amount, on the space it is of, where there is room to read it.
      for (const { box, value } of drawn[index].says) {
        const [l, r, t, b] = [Math.max(0, px(box.x)), Math.min(pane, px(box.x + box.width)), Math.max(0, py(box.y)), Math.min(high, py(box.y + box.height))];
        if (r - l < 14 || b - t < 11) continue;
        const words = make("text", { x: (l + r) / 2, y: (t + b) / 2, "text-anchor": "middle", "dominant-baseline": "central", fill: dark ? "#fff" : "var(--shape-ink)" });
        words.textContent = String(Number(value.toFixed(1))); svg.append(words);
      }
      const view = element("div", "view"); view.append(frame); half.append(view, svg);
      const path = []; for (let up = own; up && up !== own.ownerDocument.body; up = up.parentElement) path.unshift([...up.parentElement.children].indexOf(up));
      node.append(half);
      return { frame, path, reworded, side: index ? "after" : "before", at: { x: side.x, y: side.y, width: side.width, height: side.height } };
    });
    return { node, panes, n: shown, note };
  }
  function light(colour) { return (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]) / 255; }
  // The colour a thing sits on, itself first.
  function groundOf(own) {
    for (let at = own; at; at = at.parentElement) {
      const style = at.ownerDocument.defaultView.getComputedStyle(at);
      const stop = style.backgroundImage !== "none" && /rgba?\(([^)]+)\)/.exec(style.backgroundImage);
      const parts = (stop ? stop[1] : style.backgroundColor.replace(/^rgba?\(|\)$/g, "")).split(/[ ,/]+/).map(Number);
      if (parts.length >= 3 && parts.slice(0, 3).every(Number.isFinite) && (parts.length < 4 || parts[3] > 0.5)) return parts;
    }
    return null;
  }
  // Puts the two renderings in every close-up. One that did not come out the same as its side is taken away.
  async function fillWindows(windows, renderings) {
    await Promise.all(windows.flatMap(({ node, panes }) => panes.map(async ({ frame, path, side, at, reworded }) => {
      const loaded = new Promise((done) => { const ready = () => { if (frame.contentWindow.location.href !== "about:srcdoc") return; frame.removeEventListener("load", ready); done(); }; frame.addEventListener("load", ready); });
      frame.srcdoc = renderings[side];
      await loaded;
      await DiffAnything.settle(frame.contentWindow);
      const from = board.frames[side].contentWindow; frame.contentWindow.scrollTo(from.scrollX, from.scrollY);
      let twin = frame.contentWindow.document.body;
      for (const index of path) twin = twin && twin.children[index];
      const box = twin && twin.getBoundingClientRect();
      if (!box || Math.max(Math.abs(box.left - at.x), Math.abs(box.top - at.y), Math.abs(box.width - at.width), Math.abs(box.height - at.height)) > 1.5) { node.dataset.wrong = "true"; return; }
      // Its changed words are struck and underlined here as they are in the picture. Only its own: the marks of
      // another change that happens to be in view would read as part of this one.
      const marks = reworded && board.frames[side].contentWindow.document.getElementById("critter-change-islands");
      if (!marks) return;
      const page = frame.contentWindow.document, copy = page.importNode(marks, true);
      page.documentElement.appendChild(copy);
      for (const mark of copy.querySelectorAll(".critter-wash")) mark.remove();
      for (const mark of copy.querySelectorAll(".critter-annotation")) {
        const place = mark.getBoundingClientRect(), [x, y] = [place.left + place.width / 2, place.top + place.height / 2];
        if (x < box.left - 2 || x > box.right + 2 || y < box.top - 2 || y > box.bottom + 2) mark.remove();
      }
    })));
    for (const { node } of windows) if (node.dataset.wrong) node.remove();
  }

  // Notes sit in a column beside the frames, each level with what it is
  // about and joined to it by a thin line, so no note covers the piece and
  // none can be read as belonging to its neighbour.
  function layoutNotes(board, result, frames, stack, scale) {
    const margin = board.querySelector(".margin");
    const holder = board.querySelector(".notes");
    const svg = board.querySelector(".leaders");
    const origin = board.getBoundingClientRect();
    const byNumber = new Map(result.changes.map((change) => [change.n, change]));
    // Positions inside a frame are counted from the frame's own corner, which
    // a close-up moves; lines leave by the edge of what is shown of it.
    const frameBox = (side) => {
      const [inner, shown] = [frames[side].getBoundingClientRect(), frames[side].parentElement.getBoundingClientRect()];
      return { left: inner.left - origin.left, top: inner.top - origin.top, right: shown.right - origin.left, bottom: shown.bottom - origin.top, floor: shown.top - origin.top };
    };
    const marks = (side) => [...frames[side].contentWindow.document.querySelectorAll(".critter-wash")];
    // Every line of text on a side, so a note's line can keep off the words.
    const words = {};
    const textBoxes = (side) => {
      if (words[side]) return words[side];
      const inner = frames[side].contentWindow.document;
      const walker = inner.createTreeWalker(inner.body, 4);
      const boxes = [];
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim() || node.parentElement.closest("#critter-change-islands, script, style")) continue;
        const range = inner.createRange();
        range.selectNodeContents(node);
        boxes.push(...range.getClientRects());
      }
      return (words[side] = boxes);
    };
    const used = { before: [], after: [] };
    // Where a note's line leaves an element: its right edge, at a height
    // that no other line uses and that crosses as few other marks as it can.
    // An element that several callouts are about has one place its lines leave from.
    const made = new Map();
    const anchorFor = (n) => { if (!made.has(n)) made.set(n, placeFor(n)); return made.get(n); };
    const reached = (n) => { const change = byNumber.get(n), at = change && change.afterRect; return Boolean(at) && clearWay(frames, board.recorded, "after", change.afterId, scale, at.x + at.width, at.y + at.height / 2, 1e6, at.y + at.height / 2); };
    const placeFor = (n) => {
      const change = byNumber.get(n);
      // A note can name something that is not on this board, such as what was removed.
      if (!change) return null;
      const side = change.afterRect ? "after" : "before";
      const frame = frameBox(side);
      if (side === "before" && !stack) return { side, reach: false, y: frame.top + (change.beforeRect.y + change.beforeRect.height / 2) * scale, floor: frame.floor };
      const marker = marks(side).find((node) => node.dataset.change === String(n));
      if (!marker) return null;
      const id = side === "before" ? change.beforeId : change.afterId;
      const box = marker.getBoundingClientRect();
      const half = box.height / 2;
      const offsets = marker.dataset.container === "true" ? [10, 18, 26, 34, 42] : [half, half - 6, half + 6, half - 11, half + 11, 5, box.height - 5];
      const others = [
        ...marks(side).filter((node) => node !== marker && node.dataset.container !== "true" && (node.dataset.drawn !== "true" || node.dataset.values === "true")).map((node) => node.getBoundingClientRect()),
        ...textBoxes(side),
      ].filter((other) => other.left >= box.right - 1 && other.width > 0);
      const crossed = (y) => others.filter((other) => y > other.top - 2 && y < other.bottom + 2);
      let best = null;
      offsets.forEach((offset, index) => {
        const y = box.top + Math.max(3, Math.min(box.height - 3, offset));
        // The line goes in to the element where it has a clear way there at this height.
        // Not through another marked place, painted or not: the line would read as pointing there.
        const open = !crossed(y).length && clearWay(frames, board.recorded, side, id, scale, box.right, y, 1e6, y);
        // Two lines that leave close together are hard to tell apart: the nearer to one already there, the worse.
        const nearest = Math.min(8 / scale, ...used[side].map((other) => Math.abs(other - y)));
        const cost = (nearest < 8 / scale ? 25 + (8 / scale - nearest) * scale : 0) + index + (open ? 0 : 60);
        if (!best || cost < best.cost) best = { y, cost, open };
      });
      // Something beside it is in the way: the line leaves from just under it, or just over it, and runs past.
      const own = board.recorded && board.recorded[side].elements.get(id), body = own ? own.getBoundingClientRect() : box;
      if (!best.open && marker.dataset.container !== "true") for (const y of [body.bottom + 5.5 / scale, body.top - 5.5 / scale]) {
        const x = box.left + box.width / 2; if (used[side].some((other) => Math.abs(other - y) < 8 / scale)) continue;
        const over = [...marks(side).filter((node) => node !== marker && node.dataset.container !== "true").map((node) => node.getBoundingClientRect()), ...textBoxes(side)].some((other) => other.width > 0 && other.right > x && y > other.top - 2 && y < other.bottom + 2);
        if (over || !clearWay(frames, board.recorded, side, id, scale, x, y, 1e6, y)) continue;
        used[side].push(y); return { side, reach: true, open: true, n, x: frame.left + x * scale - 5, y: frame.top + y * scale, edge: frame.right, floor: frame.floor };
      }
      // One of several alike that no line can reach leaves the height free: another of them speaks for it.
      const spare = !best.open && (result.notes || []).filter((note) => note.changes.includes(n)).every((note) => note.changes.some((m) => m !== n && reached(m)));
      if (!spare) used[side].push(best.y);
      return { side, reach: true, open: best.open, n, x: frame.left + box.right * scale, y: frame.top + best.y * scale, edge: frame.right, floor: frame.floor };
    };

    const items = [];
    for (const note of result.notes || []) {
      const anchors = note.changes.map(anchorFor).filter(Boolean);
      if (!anchors.length) continue;
      const node = noteNode(note);
      holder.appendChild(node);
      // A callout sits level with the first place it is about, so its line can run straight.
      const first = anchors.filter((anchor) => anchor.reach).sort((a, b) => a.y - b.y)[0];
      items.push({ note, node, anchors, lead: first, want: first ? first.y : anchors.reduce((sum, anchor) => sum + anchor.y, 0) / anchors.length, floor: Math.min(...anchors.map((anchor) => anchor.floor)) });
    }
    if (!items.length) return;
    margin.hidden = false;
    const windows = [];
    for (const item of items) { const made = wantsCloseUp(item.note) && closeUp(item.note, byNumber, frames); if (made) windows.push({ item, made }); }
    if (windows.length) {
      // The close-ups share one edge, as near the words as the longest line beside one lets them be.
      const texts = windows.map(({ item, made }) => {
        const text = element("div", "note-text"); text.append(...item.node.childNodes);
        item.node.classList.add("with-window"); item.node.append(text, made.node);
        return text;
      });
      const most = settings.margin - WINDOW - 14;
      const wide = Math.min(most, Math.max(...texts.map((text) => { text.style.width = "max-content"; return Math.ceil(text.getBoundingClientRect().width); })));
      for (const text of texts) text.style.width = wide + "px";
    }
    items.sort((a, b) => a.want - b.want);
    // A callout about several places attaches to the first of them it can sit level with. Where it lists
    // values, that is a place those values are of: wording that changed is already marked on its own words.
    const valued = (anchor) => byNumber.get(anchor.n).details.some((detail) => detail.property !== "Text");
    let free = -Infinity;
    const taken = new Set();
    for (const item of items) {
      let places = item.anchors.filter((anchor) => anchor.reach).sort((a, b) => a.y - b.y);
      if (!places.length) continue;
      if (item.note.rows.some((row) => !row.text) && places.some(valued)) places = places.filter(valued);
      // Where one of them was picked for the close-up, the line goes to that one.
      if (places.some((anchor) => anchor.n === item.note.closeUp)) places = places.filter((anchor) => anchor.n === item.note.closeUp);
      // A place no other callout points at comes first, so two callouts share a dot only when they must, and
      // of those one the line can go in to.
      const fresh = places.filter((anchor) => !taken.has(anchor));
      const level = (list) => list.find((anchor) => anchor.open && anchor.y - LEVEL >= free) || list.find((anchor) => anchor.y - LEVEL >= free);
      const last = (list) => [...list].reverse().find((anchor) => anchor.open) || list[list.length - 1];
      item.lead = item.note.gathered ? places[0] : level(fresh) || last(fresh) || level(places) || last(places);
      taken.add(item.lead);
      item.want = item.lead.y;
      free = Math.max(free, item.want - LEVEL) + item.node.offsetHeight + SPACE;
    }
    for (const entry of windows) {
      if (!entry.item.lead || entry.item.lead.n === entry.made.n) continue;
      const again = closeUp(entry.item.note, byNumber, frames, entry.item.lead.n);
      if (again) { entry.made.node.replaceWith(again.node); entry.made = again; }
    }
    for (const { made } of windows) board.windows.push(made);
    items.sort((a, b) => a.want - b.want);

    const spacing = SPACE;
    const tall = () => items.reduce((sum, item) => sum + item.node.offsetHeight + spacing, -spacing);
    const room = Math.max(...items.flatMap((item) => item.anchors.map((anchor) => frameBox(anchor.side).bottom))) - Math.min(...items.map((item) => item.floor));
    // Taller than the piece: the notes run past it equally above and below, and the whole board moves down to
    // make the room above. Every line then has half as far to climb, so the lines slope more and sit further apart.
    const top = holder.getBoundingClientRect().top - origin.top;
    // One that goes down the page in its order starts level with it.
    const over = items.some((item) => item.note.gathered) ? 0 : Math.max(0, tall() - room) / 2;
    const lift = Math.max(0, Math.round(over - (Math.min(...items.map((item) => item.floor)) - top)));
    if (lift) board.style.marginTop = lift + "px";
    for (const item of items) item.floor = Math.max(top - lift, item.floor - over);

    // Each note wants to sit level with its element. Notes that would
    // overlap share the difference between them, keeping their order, and
    // none starts above the frame it points into.
    const blocks = [];
    for (const item of items) {
      item.height = item.node.offsetHeight;
      let block = { items: [item], height: item.height, sum: item.want - LEVEL, at: item.want - LEVEL };
      while (blocks.length && blocks[blocks.length - 1].at + blocks[blocks.length - 1].height + spacing > block.at) {
        const above = blocks.pop();
        const shift = above.height + spacing;
        block = { items: [...above.items, ...block.items], sum: above.sum + block.sum - shift * block.items.length, height: shift + block.height };
        block.at = block.sum / block.items.length;
      }
      blocks.push(block);
    }
    let floor = top - lift;
    for (const block of blocks) {
      let y = Math.max(block.at, floor, block.items[0].floor);
      for (const item of block.items) { item.y = y; item.node.style.top = y - top + "px"; y += item.height + spacing; }
      floor = y;
    }
    holder.style.height = Math.max(floor - spacing - top, board.querySelector(".sides").offsetHeight - top) + "px";

    // Every line has the same slope, set by the one that has furthest to climb, so the lines are parallel and
    // none can cross another. The room they slope across is to the left of the notes.
    const routed = items.filter((item) => item.anchors.some((anchor) => anchor.reach));
    for (const item of routed) { item.from = Math.round(item.lead.y) + 0.5; item.to = Math.round(item.y + LEVEL) + 0.5; }
    const climb = Math.max(0, ...routed.map((item) => Math.abs(item.to - item.from)));
    const gutter = (board.gutter || 96) - 12;
    let slope = Math.min(1, gutter / Math.max(1, climb));
    // Steep lines that leave close together would run almost on top of each other. So where the lines are steep
    // each turns a little further out than the one before: of those going up the highest turns first, of those
    // going down the lowest. Parallel lines then stay that far apart, and still none can cross.
    const ranks = (list, sign) => { const heights = [...new Set(list.map((item) => item.from))].sort((a, b) => sign * (a - b)); for (const item of list) item.rank = heights.indexOf(item.from); return heights.length; };
    const most = Math.max(1, ranks(routed.filter((item) => item.to < item.from - 1.5), 1), ranks(routed.filter((item) => item.to > item.from + 1.5), -1)) - 1;
    const step = slope < 0.6 && most ? Math.min(6, (gutter - 8) / most) : 0;
    if (step) slope = Math.max(0, gutter - most * step) / Math.max(1, climb);
    margin.style.marginLeft = Math.round(climb * slope + most * step) + 12 + "px";
    const left = margin.getBoundingClientRect().left - origin.left;

    const size = board.getBoundingClientRect();
    svg.setAttribute("width", size.width); svg.setAttribute("height", size.height);
    const shape = (name, attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", name); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); svg.appendChild(node); return node; };
    const lines = shape("g", {}); const dots = shape("g", {});
    for (const item of routed) {
      // The line leaves a dot that sits just off the element, where there is a clear way to it, or just outside
      // the picture, level with the element, where there is not. It runs level, slopes once outside the picture,
      // and runs level into its callout. Every line turns at the same place, clear of the dots at the edge.
      // Callouts about one element share its dot and the first of its line.
      const { open, side, n } = item.lead;
      const [out, end, across] = [item.lead.edge + 8, left - 8, Math.abs(item.to - item.from) * slope];
      const dot = open ? item.lead.x + 5 : out, turn = out + 8 + (item.rank || 0) * step;
      if (!item.lead.drawn) dots.appendChild(shape("circle", { cx: dot, cy: item.from, r: 2.5, "data-n": n, ...(item.note.check ? { "data-check": "true" } : {}), "data-side": side, "data-open": open }));
      item.lead.drawn = true;
      lines.appendChild(shape("path", { "data-n": n, ...(item.note.check ? { "data-check": "true" } : {}), "data-side": side, d: "M" + (dot + 3.5) + " " + item.from + (Math.abs(item.to - item.from) <= 1.5 ? "" : "H" + turn + "L" + (turn + across) + " " + item.to) + "H" + end }));
    }
  }
