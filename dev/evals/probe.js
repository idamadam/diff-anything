// Reads a finished compare page the way a reader meets it and writes down what is there: every annotation,
// where its line goes, which words are struck or marked new, and the size things were drawn at.
// Development only. run.py puts this at the end of a copy of the page and reads the answer back.
// It reports what is on the page. It decides nothing: the principles in run.py do that.
(function () {
  const say = (value) => { const pre = document.createElement("pre"); pre.id = "eval-probe"; pre.textContent = JSON.stringify(value); document.body.appendChild(pre); };
  const wait = setInterval(() => {
    const state = document.documentElement.dataset.diffAnything;
    if (!state) return;
    clearInterval(wait);
    if (state !== "ready") return say({ error: state, status: (document.getElementById("status") || {}).textContent || "" });
    try { say(read()); } catch (error) { say({ error: String(error && error.stack || error) }); }
  }, 50);

  function read() {
    const ask = window.evalAsk || {};
    const board = document.getElementById("board"), svg = board.querySelector(".leaders"), origin = svg.getBoundingClientRect();
    const flat = (text) => String(text || "").replace(/\s+/g, " ").trim();
    const box = (rect) => ({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
    const sides = {};
    for (const frame of board.querySelectorAll("iframe[data-side]")) {
      const side = frame.dataset.side, inner = frame.contentWindow.document, outer = frame.getBoundingClientRect(), scale = outer.width / frame.offsetWidth;
      // Everything inside a side is measured in that side's own pixels, then put on the page.
      const map = (rect) => ({ left: outer.left + rect.left * scale, top: outer.top + rect.top * scale, right: outer.left + rect.right * scale, bottom: outer.top + rect.bottom * scale });
      const words = [];
      const walker = inner.createTreeWalker(inner.body, 4);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim() || node.parentElement.closest("#critter-change-islands, script, style")) continue;
        for (const found of node.textContent.matchAll(/\S+/g)) {
          const range = inner.createRange(); range.setStart(node, found.index); range.setEnd(node, found.index + found[0].length);
          const rects = [...range.getClientRects()].filter((rect) => rect.width > 0);
          if (rects.length) words.push({ text: found[0], rect: rects[0] });
        }
      }
      // A word is marked when a mark covers its middle. A mark under 4px tall is the strike line itself.
      const marks = [...inner.querySelectorAll("#critter-change-islands .critter-annotation")].map((node) => node.getBoundingClientRect()).filter((rect) => rect.height >= 4 && rect.width >= 1);
      const marked = words.filter((word) => { const x = (word.rect.left + word.rect.right) / 2, y = (word.rect.top + word.rect.bottom) / 2; return marks.some((mark) => x >= mark.left && x <= mark.right && y >= mark.top && y <= mark.bottom); });
      const places = {};
      for (const marker of inner.querySelectorAll(".critter-wash")) places[marker.dataset.change] = map(marker.getBoundingClientRect());
      const where = {};
      for (const [key, selectors] of Object.entries(ask.where || {})) {
        const selector = selectors[side];
        let found = [];
        try { found = selector ? [...inner.querySelectorAll(selector)] : []; } catch (error) { found = []; }
        where[key] = found.map((node) => map(node.getBoundingClientRect()));
      }
      sides[side] = { frame: box(outer), scale, text: flat(inner.body.innerText), marked: marked.map((word) => ({ text: word.text, rect: map(word.rect) })), places, where };
    }

    const lines = [...svg.querySelectorAll("path")].map((path) => {
      const points = []; let at = [0, 0];
      for (const [, letter, rest] of path.getAttribute("d").matchAll(/([MLHV])([^MLHV]*)/g)) {
        const numbers = rest.trim().split(/[ ,]+/).map(Number);
        at = letter === "H" ? [numbers[0], at[1]] : letter === "V" ? [at[0], numbers[0]] : [numbers[0], numbers[1]];
        points.push([origin.left + at[0], origin.top + at[1]]);
      }
      return { n: path.dataset.n, side: path.dataset.side, ends: [points[0], points[points.length - 1]] };
    });
    const away = (point, rect) => Math.hypot(Math.max(rect.left - point[0], 0, point[0] - rect.right), Math.max(rect.top - point[1], 0, point[1] - rect.bottom));

    const notes = [...document.querySelectorAll(".note-box")].filter((node) => !node.parentElement.closest(".note-box"));
    // What a close-up shows: whether both sides are there, which part of the after it is on, and how far apart the
    // two halves look. The difference is measured on what is seen: the edges of the shaded space, or of the thing
    // itself where nothing is shaded, in the page's pixels from the corner of each half.
    const closeUp = (node) => {
      const halves = ["before", "after"].map((side) => {
        const pane = node.querySelector('.pane[data-pane="' + side + '"]'), frame = pane && pane.querySelector("iframe");
        if (!frame) return null;
        const outer = pane.getBoundingClientRect(), inner = frame.getBoundingClientRect(), zoom = inner.width / frame.offsetWidth;
        const clip = (rect) => [Math.max(0, rect.left - outer.left), Math.max(0, rect.top - outer.top), Math.min(outer.width, rect.right - outer.left), Math.min(outer.height, rect.bottom - outer.top)];
        const space = [...pane.querySelectorAll("path.space")];
        // A path with a hole in it has a second outline: the hole's corner is where the padding ends.
        const corners = space.flatMap((path) => path.getAttribute("d").split("Z").filter(Boolean).map((part) => {
          const at = part.match(/-?[0-9.]+(?:e-?[0-9]+)?/g).map(Number);
          return [at[0], at[1]];
        }));
        const struck = [...frame.contentWindow.document.querySelectorAll("#critter-change-islands .critter-annotation")].map((mark) => mark.getBoundingClientRect())
          .filter((rect) => { const x = inner.left + (rect.left + rect.width / 2) * zoom, y = inner.top + (rect.top + rect.height / 2) * zoom; return rect.width > 0 && x > outer.left && x < outer.right && y > outer.top && y < outer.bottom; }).length;
        return { outer, inner, zoom, struck, filled: Boolean(frame.contentWindow.document.body.children.length), boxes: space.map((path) => clip(path.getBoundingClientRect())), corners, numbers: [...pane.querySelectorAll("text")].map((text) => text.textContent) };
      });
      if (halves.some((half) => !half)) return { filled: false, apart: 0, shows: { left: 0, right: 0, top: 0, bottom: 0 } };
      const [was, now] = halves, after = board.querySelector('iframe[data-side="after"]').getBoundingClientRect(), by = after.width / node.querySelector("iframe").offsetWidth;
      const far = (a, b) => Math.max(0, ...a.flatMap((one, index) => one.map((value, at) => Math.abs(value - ((b[index] || [])[at] || 0)))));
      return { n: Number(node.dataset.change), struck: was.struck + now.struck, filled: was.filled && now.filled, alike: Math.abs(was.zoom - now.zoom) < 0.001, spaces: was.boxes.length + now.boxes.length, numbers: [was.numbers, now.numbers],
        apart: Math.max(far(was.boxes, now.boxes), far(now.boxes, was.boxes), far(was.corners, now.corners)),
        shows: { left: after.left + (now.outer.left - now.inner.left) / now.zoom * by, right: after.left + (now.outer.right - now.inner.left) / now.zoom * by, top: after.top + (now.outer.top - now.inner.top) / now.zoom * by, bottom: after.top + (now.outer.bottom - now.inner.top) / now.zoom * by } };
    };
    // A colour is shown as a swatch and its code is left out of the words. The code counts as said only when the
    // swatch beside it is painted that colour.
    const rgb = (code) => "rgb(" + [1, 3, 5].map((at) => parseInt(code.slice(at, at + 2), 16)).join(", ") + ")";
    const undo = [];
    const codes = (node) => {
      for (const code of node.querySelectorAll(".value .hex")) {
        if (getComputedStyle(code).display !== "none") continue;
        const swatch = code.previousElementSibling, style = swatch && getComputedStyle(swatch), painted = style ? style.backgroundColor + " " + style.backgroundImage : "";
        const said = code.textContent.match(/#[0-9a-f]{6}/gi) || [];
        if (swatch && swatch.getBoundingClientRect().width >= 8 && said.length && said.every((one) => painted.includes(rgb(one)))) { code.style.display = "inline"; undo.push(() => { code.style.display = ""; }); } else { const text = code.textContent; code.textContent = ""; undo.push(() => { code.textContent = text; }); }
      }
    };
    const callouts = notes.map((node) => {
      const rect = box(node.getBoundingClientRect());
      codes(node);
      const lead = node.querySelector(".lead");
      const rows = [...node.querySelectorAll(".note-row")].map((row) => ({
        property: flat((row.querySelector(".prop") || {}).textContent), before: flat((row.querySelector(".value.old") || {}).textContent), after: flat((row.querySelector(".value.new") || {}).textContent),
        copy: row.classList.contains("copy"), text: flat(row.textContent) }));
      return { name: flat(lead ? lead.textContent : (node.querySelector(".note-title") || node).textContent), text: flat(node.innerText), rows,
        kind: node.dataset.kind || "", written: node.dataset.written === "true", listed: Boolean(node.closest(".plain-list")), rect, banded: node.classList.contains("callout"), lines: [], windows: [...node.querySelectorAll(".window")].map(closeUp) };
    });
    // The page is left as it was found.
    for (const back of undo) back();
    // A line belongs to the annotation one of its ends is nearest to.
    for (const line of lines) {
      let best = null, gap = 24;
      for (const callout of callouts) for (const end of line.ends) { const far = away(end, callout.rect); if (far < gap) { gap = far; best = callout; } }
      if (best) best.lines.push({ n: line.n, side: line.side }); else (read.loose = read.loose || []).push(line.n);
    }

    // How the page itself reads, in the colours it ended up with.
    const look = () => {
      const lit = (colour) => { const [r, g, b] = colour.map((part) => { const value = part / 255; return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
      const numbers = (text) => (String(text).match(/[0-9.]+/g) || []).map(Number);
      const against = (a, b) => { const [x, y] = [lit(a.slice(0, 3)), lit(b.slice(0, 3))]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
      const paper = numbers(getComputedStyle(document.body).backgroundColor), contrast = {};
      for (const [what, selector] of [["a heading", "h1"], ["a name", ".note-title"], ["a sentence", ".note-say"], ["a value", ".note-row"], ["a caption", "figcaption"]]) { const node = document.querySelector(selector); if (node) contrast[what] = against(numbers(getComputedStyle(node).color), paper); }
      // The strike and underline of every changed word, against the ground under it.
      let marks = 99;
      for (const frame of board.querySelectorAll("iframe[data-side]")) {
        const inner = frame.contentWindow.document;
        for (const mark of inner.querySelectorAll("#critter-change-islands .critter-annotation")) {
          const style = frame.contentWindow.getComputedStyle(mark), box = mark.getBoundingClientRect();
          const ink = parseFloat(style.borderBottomWidth) > 1 ? numbers(style.borderBottomColor) : box.height < 4 ? numbers(style.backgroundColor) : null;
          if (!ink) continue;
          const under = inner.elementsFromPoint(box.left + box.width / 2, box.top + box.height / 2 - 1).filter((node) => !node.closest("#critter-change-islands"));
          const ground = under.map((node) => numbers(frame.contentWindow.getComputedStyle(node).backgroundColor)).find((colour) => colour.length === 3 || colour[3] > 0.9);
          if (ground) marks = Math.min(marks, against(ink, ground));
        }
      }
      return { contrast, marks };
    };
    const data = window.diffAnythingResult || {};
    return {
      callouts, lines: lines.length, loose: read.loose || [],
      before: sides.before, after: sides.after,
      captions: [...document.querySelectorAll("figcaption")].map((node) => flat(node.textContent)),
      notShown: flat((document.querySelector(".also") || {}).textContent),
      layout: board.dataset.layout || "", scale: data.scale, page: data.page, total: data.total,
      theme: data.theme || null, look: look(),
      closeUps: data.closeUps || [], closeUpsNotShown: (data.closeUpsNotShown || []).flatMap((item) => item.changes),
      changes: (data.changes || []).map((change) => ({ n: change.n, kind: change.kind, label: change.label, consequence: Boolean(change.consequence),
        details: (change.details || []).map((detail) => ({ property: detail.property, before: detail.before, after: detail.after })) })),
    };
  }
})();
