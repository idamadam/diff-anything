// Measures the lines on a finished compare page and lists what is wrong with them. Development only:
// check-lines.sh puts this at the end of a copy of the page and reads back what it finds.
//
// It looks at the picture as drawn, in the page's pixels, and does not use the rule that placed the lines:
//   words    a line passes over or within 3px of words in either rendering, or within 2px of the page's own words
//   crossing two lines cross
//   crowded  a dot sits within 6px of another callout's line or dot
//   covered  a dot sits on words
//   adrift   a line that goes in to its element ends more than 10px from it
//   through  a line runs through the place another callout points at, so it reads as pointing there
//   bundled  two lines run within 3px of each other for 24px or more, so they read as one
//   wrong    a callout that lists values points at a place where only the wording changed
(function () {
  const say = (value) => { const pre = document.createElement("pre"); pre.id = "line-check"; pre.textContent = JSON.stringify(value); document.body.appendChild(pre); };
  const wait = setInterval(() => {
    const state = document.documentElement.dataset.diffAnything;
    if (!state) return;
    clearInterval(wait);
    if (state !== "ready") return say({ error: state });
    try { say(check()); } catch (error) { say({ error: String(error && error.stack || error) }); }
  }, 50);

  function check() {
    const board = document.getElementById("board"), svg = board.querySelector(".leaders"), origin = svg.getBoundingClientRect();
    const data = window.diffAnythingResult;
    const wordsIn = (root, map, into, tag) => {
      const walker = root.ownerDocument.createTreeWalker(root, 4);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim() || node.parentElement.closest("#critter-change-islands, script, style")) continue;
        const range = root.ownerDocument.createRange(); range.selectNodeContents(node);
        for (const box of range.getClientRects()) if (box.width > 0) into.push({ ...map(box), text: node.textContent.trim().slice(0, 28), tag });
      }
    };
    const design = [], own = [], places = {};
    for (const frame of board.querySelectorAll("iframe[data-side]")) {
      const box = frame.getBoundingClientRect(), scale = box.width / frame.offsetWidth, side = frame.dataset.side;
      const map = (rect) => ({ left: box.left + rect.left * scale, top: box.top + rect.top * scale, right: box.left + rect.right * scale, bottom: box.top + rect.bottom * scale });
      wordsIn(frame.contentWindow.document.body, map, design, side);
      for (const marker of frame.contentWindow.document.querySelectorAll(".critter-wash")) places[side + ":" + marker.dataset.change] = map(marker.getBoundingClientRect());
    }
    const same = (rect) => ({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
    for (const node of document.querySelectorAll("figcaption, .note, header")) wordsIn(node, same, own, "page");
    for (const node of document.querySelectorAll(".window")) own.push({ ...same(node.getBoundingClientRect()), text: "a close-up", tag: "page" });

    // Words that run under the close-up beside them.
    const covered = [];
    for (const note of document.querySelectorAll(".with-window")) {
      const cover = note.querySelector(".window"); if (!cover) continue;
      const box = cover.getBoundingClientRect(), mine = []; wordsIn(note.querySelector(".note-text"), same, mine, "page");
      for (const word of mine) if (word.right > box.left + 1 && word.left < box.right && word.bottom > box.top && word.top < box.bottom) covered.push(word.text);
    }

    const lines = [...svg.querySelectorAll("path")].map((path, index) => {
      const points = []; let at = [0, 0];
      for (const [, letter, rest] of path.getAttribute("d").matchAll(/([MLHV])([^MLHV]*)/g)) {
        const numbers = rest.trim().split(/[ ,]+/).map(Number);
        at = letter === "H" ? [numbers[0], at[1]] : letter === "V" ? [at[0], numbers[0]] : [numbers[0], numbers[1]];
        points.push([origin.left + at[0], origin.top + at[1]]);
      }
      const samples = [];
      for (let i = 1; i < points.length; i += 1) {
        const [a, b] = [points[i - 1], points[i]], steps = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1])));
        for (let step = 0; step <= steps; step += 1) samples.push([a[0] + (b[0] - a[0]) * step / steps, a[1] + (b[1] - a[1]) * step / steps]);
      }
      return { index, n: path.dataset.n, side: path.dataset.side, points, samples };
    });
    const dots = [...svg.querySelectorAll("circle")].map((dot, index) => ({ index, n: dot.dataset.n, side: dot.dataset.side, open: dot.dataset.open === "true", x: origin.left + Number(dot.getAttribute("cx")), y: origin.top + Number(dot.getAttribute("cy")) }));
    const near = (point, rect, by) => point[0] > rect.left - by && point[0] < rect.right + by && point[1] > rect.top - by && point[1] < rect.bottom + by;
    const away = (point, rect) => Math.hypot(Math.max(rect.left - point[0], 0, point[0] - rect.right), Math.max(rect.top - point[1], 0, point[1] - rect.bottom));
    const found = [];
    const once = new Set();
    const add = (kind, what) => { const key = kind + "|" + what; if (!once.has(key)) { once.add(key); found.push(kind + ": " + what); } };

    for (const text of covered) add("under", "“" + text + "” runs under its close-up");
    for (const line of lines) {
      for (const word of design) if (line.samples.some((point) => near(point, word, 3))) add("words", "line " + line.n + " by “" + word.text + "” (" + word.tag + ")");
      for (const word of own) if (line.samples.some((point) => near(point, word, 2))) add("words", "line " + line.n + " by “" + word.text + "” (page)");
    }
    const turn = (a, b, c) => Math.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
    const cross = (a, b, c, d) => turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
    for (const one of lines) for (const two of lines) {
      // Callouts about one element share its dot and the first of its line.
      if (one.index >= two.index || (one.n === two.n && one.side === two.side)) continue;
      for (let i = 1; i < one.points.length; i += 1) for (let j = 1; j < two.points.length; j += 1)
        if (cross(one.points[i - 1], one.points[i], two.points[j - 1], two.points[j])) add("crossing", "lines " + one.n + " and " + two.n);
    }
    for (const one of lines) for (const two of lines) {
      if (one.index >= two.index || (one.n === two.n && one.side === two.side)) continue;
      let close = 0;
      for (let i = 0; i < one.samples.length; i += 2) { const point = one.samples[i]; if (two.samples.some((other) => Math.abs(other[0] - point[0]) < 3 && Math.abs(other[1] - point[1]) < 3 && Math.hypot(other[0] - point[0], other[1] - point[1]) < 3)) close += 2; }
      if (close >= 24) add("bundled", "lines " + one.n + " and " + two.n + " run together for " + close + "px");
    }
    for (const dot of dots) {
      for (const line of lines) if ((line.n !== dot.n || line.side !== dot.side) && line.samples.some((point) => Math.hypot(point[0] - dot.x, point[1] - dot.y) < 6)) add("crowded", "dot " + dot.n + " by line " + line.n);
      for (const other of dots) if (other.index > dot.index && Math.hypot(other.x - dot.x, other.y - dot.y) < 6) add("crowded", "dots " + dot.n + " and " + other.n);
      for (const word of design.concat(own)) if (near([dot.x, dot.y], word, 3.5)) add("covered", "dot " + dot.n + " on “" + word.text + "”");
      const place = places[dot.side + ":" + dot.n];
      if (dot.open && place && away([dot.x, dot.y], place) > 10) add("adrift", "dot " + dot.n + " is " + Math.round(away([dot.x, dot.y], place)) + "px from its element");
      if (dot.open && !place) add("adrift", "dot " + dot.n + " has no element on the " + dot.side + " side");
    }
    for (const line of lines) {
      const mine = places[line.side + ":" + line.n];
      for (const dot of dots) {
        const other = places[dot.side + ":" + dot.n];
        if (!other || (dot.n === line.n && dot.side === line.side)) continue;
        // What holds the line's own place is the ground it is on.
        if (mine && other.left <= mine.left + 1 && other.top <= mine.top + 1 && other.right >= mine.right - 1 && other.bottom >= mine.bottom - 1) continue;
        if (line.samples.some((point) => near(point, other, -1))) add("through", "line " + line.n + " runs through the place of " + dot.n);
      }
    }
    const changes = new Map(data.changes.map((change) => [String(change.n), change]));
    const measured = (change) => change && change.details.some((detail) => detail.property !== "Text");
    for (const line of lines) {
      const note = data.notes.find((item) => item.changes.map(String).includes(line.n));
      if (!note || !(note.rows || []).some((row) => !row.text)) continue;
      if (!measured(changes.get(line.n)) && note.changes.some((n) => measured(changes.get(String(n))))) add("wrong", "line " + line.n + " points at reworded text, and its callout lists values of something else");
    }
    return { lines: lines.length, open: dots.filter((dot) => dot.open).length, found };
  }
})();
