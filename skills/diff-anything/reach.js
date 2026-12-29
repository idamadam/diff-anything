// On a picture somebody wrote on, every note's line goes to the thing it is about and ends there in a dot. A line is
// one straight run, or two with one turn at 45 degrees between them, never more: it goes over cards and pictures, between
// the words, and stays at the edge only when it would go over several of them.
window.diffAnythingReach = (() => {
  const NEAR = 7, BESIDE = 5, ASIDE = 1, EDGE = 8, FAR = 1e300;
  const turn = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]), crosses = ([a, b], [c, d]) => turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
  // How near a point is to a line.
  const off = (at, line) => { const x = at[0], y = at[1], x0 = line[0][0], y0 = line[0][1], x1 = line[1][0], y1 = line[1][1], dx = x1 - x0, dy = y1 - y0, share = Math.max(0, Math.min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy || 1))); return Math.hypot(x - x0 - share * dx, y - y0 - share * dy); };
  const meets = (a, b) => a.left <= b.right && a.right >= b.left && a.top <= b.bottom && a.bottom >= b.top;
  // A box of our own: what the page hands out works each side out again whenever it is asked.
  const plain = (box) => box && { left: box.left, top: box.top, right: box.right, bottom: box.bottom, solid: box.solid };
  // The corners of a line that is drawn already: M, H, V and L are all there is.
  const points = (path) => { let at = [0, 0]; return [...path.getAttribute("d").matchAll(/([MLHV])([-\d.]+)(?: ([-\d.]+))?/g)].map(([, way, a, b]) => (at = way === "H" ? [+a, at[1]] : way === "V" ? [at[0], +a] : [+a, +b])); };

  // A line through these corners, each of them rounded.
  const drawn = (corners, round = 10) => {
    const last = corners.length - 1, near = (from, to) => { const long = Math.hypot(to[0] - from[0], to[1] - from[1]), share = Math.min(round, long / 2) / (long || 1); return [0, 1].map((n) => Math.round((from[n] + (to[n] - from[n]) * share) * 100) / 100).join(" "); };
    return "M" + corners.map((one, n) => (n && n < last ? near(one, corners[n - 1]) + "Q" + one.join(" ") + " " + near(one, corners[n + 1]) : one.join(" "))).join("L");
  };
  // What is painted on the piece: pictures, shapes, controls and bars, and the cards that hold other things.
  const painted = (root) => {
    const view = root.ownerDocument.defaultView, out = [], [wide, high] = [view.innerWidth, view.innerHeight];
    for (const node of root.querySelectorAll("*")) {
      if (/^(script|style|template|g|defs|text|tspan|title)$/.test(node.localName) || node.closest("#critter-change-islands, defs")) continue;
      const rect = node.getBoundingClientRect(); if (rect.width < 3 || rect.height < 3 || (rect.width > wide * 0.9 && rect.height > high * 0.6)) continue;
      const style = view.getComputedStyle(node), clear = (colour) => !colour || colour === "transparent" || /, ?0\)$/.test(colour), shape = /^(rect|circle|ellipse|path|polygon|image)$/.test(node.localName);
      const drawn = shape ? style.fill !== "none" && node.localName !== "path" : /^(img|canvas|video|input|button|select|textarea|progress|meter)$/.test(node.localName) || !clear(style.backgroundColor) || style.backgroundImage !== "none" || ["Top", "Right", "Bottom", "Left"].some((edge) => parseFloat(style["border" + edge + "Width"]) > 0 && style["border" + edge + "Style"] !== "none" && !clear(style["border" + edge + "Color"]));
      if (drawn && style.visibility !== "hidden" && Number(style.opacity) > 0.05) out.push(rect);
    }
    return out;
  };

  // Where a note could not be moved, its line still goes straight in from the edge, over cards and pictures, in the lane that meets the fewest words.
  // It turns outside the piece, where there is room. Sideways is the same with x and y the other way round.
  function lane(svg, short, words) {
    words = words.map(plain);
    const make = (attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", "path"); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); return node; };
    const all = () => [...svg.querySelectorAll("path:not(.under)")].flatMap((path) => { const at = points(path); return at.slice(1).map((to, n) => Object.assign([at[n], to], { path })); });
    for (const { dot, paths, box: its, shown: whole } of short) {
      if (dot.dataset.reached || paths.length !== 1) continue;
      const at = [+dot.getAttribute("cx"), +dot.getAttribute("cy")], route = points(paths[0]), piece = plain(whole), upright = at[1] < piece.top || at[1] > piece.bottom;
      const flip = ([x, y]) => (upright ? [x, y] : [y, x]), turned = (one) => (upright ? one : { left: one.top, right: one.bottom, top: one.left, bottom: one.right, solid: one.solid });
      const box = turned(plain(its)), shown = turned(piece), [x0, y0] = flip(at), down = y0 < shown.top, ends = route.map(flip), from = Math.hypot(ends[0][0] - x0, ends[0][1] - y0) > Math.hypot(ends.at(-1)[0] - x0, ends.at(-1)[1] - y0) ? ends[0] : ends.at(-1);
      const inner = words.map(turned), others = all().filter((line) => line.path !== paths[0]).map((line) => [flip(line[0]), flip(line[1])]);
      let best = null; const wide = box.right - box.left;
      // Onto its near edge, or down beside it to the middle.
      const lanes = [2.5, 3.5, 5, 6.5, 8].flatMap((by) => [[box.left - by, true], [box.right + by, true]]).filter(([x]) => x > shown.left + 4 && x < shown.right - 4); for (let x = box.left + Math.min(3, wide / 2); x <= box.right - Math.min(3, wide / 2) + 0.01; x += 1) lanes.push([x, false]);
      for (const [x, beside] of lanes) {
        const end = [x, beside ? (box.top + box.bottom) / 2 : down ? box.top - BESIDE : box.bottom + BESIDE], edge = down ? shown.top - EDGE : shown.bottom + EDGE, slant = Math.abs(x - from[0]), room = Math.abs(edge - from[1]) - 6; if (room < 4) break;
        // Down from the note, across at a slant if there is height for it, and in.
        const lean = Math.min(slant, room), start = edge - (down ? 1 : -1) * (lean + 4), way = slant < 0.5 ? [from, end] : [from, [from[0], start], [x, start + (down ? 1 : -1) * lean], end];
        const met = inner.filter((word) => (down ? word.top < end[1] - 1 && word.bottom > shown.top : word.bottom > end[1] + 1 && word.top < shown.bottom));
        let cost = (beside ? 30 : 0) + slant * 0.4 + Math.abs(x - (box.left + box.right) / 2) * 0.1;
        for (const word of met) if (!word.solid && x > word.left - 1 && x < word.right + 1) cost += 200 + Math.min(12, x - word.left + 1, word.right + 1 - x) * 70;
        // The dot itself keeps off other words, or it would seem to be about them.
        if (inner.some((word) => !word.solid && !meets(word, box) && meets(word, { left: x - 5, right: x + 5, top: end[1] - 5, bottom: end[1] + 5 }))) cost += 700;
        for (const word of met) if (word.solid && word.bottom - word.top > 8 && (Math.abs(x - word.left) < 3 || Math.abs(x - word.right) < 3)) cost += word.bottom - word.top > 40 ? 150 : 25;
        for (const line of others) for (let n = 1; n < way.length; n += 1) { if (crosses([way[n - 1], way[n]], line)) cost += 5000; if (off(line[1], [way[n - 1], way[n]]) < NEAR || off(line[0], [way[n - 1], way[n]]) < NEAR || off(way[n], line) < NEAR) cost += 300; }
        if (!best || cost < best.cost) best = { cost, way };
      }
      if (!best || best.cost >= 2600) continue;
      const d = drawn(best.way.map((one) => flip(one).map((n) => Math.round(n * 2) / 2))), end = flip(best.way.at(-1)), whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      paths[0].remove(); svg.append(make({ class: "reached under", d: "M" + flip([best.way.at(-1)[0], down ? shown.top : shown.bottom]).join(" ") + "L" + end.join(" ") }), make({ class: "reached", d, ...whose }));
      dot.setAttribute("cx", end[0]); dot.setAttribute("cy", end[1]); dot.setAttribute("class", "reached"); dot.setAttribute("r", 3.25); dot.dataset.open = dot.dataset.reached = "true"; svg.append(dot);
    }
  }

  // Every note is put where its line can run dead straight, from the note to the
  // thing. The line may meet its note at any height of it (or any place along it, for a note over or under the picture).
  // Things too close together for that turn once, at 45 degrees, outside the picture.
  function straight(svg, list, along, room, gap, widen) {
    // `along`: which way the lines run, "x" beside the picture and "y" over or under it. Here everything is turned so they run along x.
    const count = list.length; if (!count) return;
    for (const item of list) {
      const { box, words, marks, shown, far } = item, high = box.bottom - box.top, spots = [];
      const met = (y, x) => words.filter((word) => (far ? word.right > x + 1 && word.left < shown.right : word.left < x - 1 && word.right > shown.left) && y > word.top - 1 && y < word.bottom + 1);
      const spot = (y, x, by) => {
        if (y < shown.top + 4 || y > shown.bottom - 4) return;
        let cost = by + (item.price ? item.price(y, x) : 0); for (const word of met(y, x)) cost += word.solid ? (word.bottom - word.top > 8 && (y - word.top < 3 || word.bottom - y < 3) ? 40 : 0) : 200 + Math.min(12, y - word.top + 1, word.bottom + 1 - y) * 70;
        if (words.some((word) => !word.solid && !meets(word, box) && meets(word, { left: x - 5, right: x + 5, top: y - 5, bottom: y + 5 }))) cost += 700;
        for (const mark of marks) if (!meets(mark, box) && (far ? mark.left > box.right - 1 : mark.right < box.left + 1) && y > mark.top - 2 && y < mark.bottom + 2) cost += 500;
        spots.push({ y, x, cost });
      };
      const edge = far ? box.right + BESIDE : box.left - BESIDE, low = Math.min(3, high / 2);
      for (let y = box.top + low; y <= box.bottom - low + 0.01; y += Math.max(1, (high - low * 2) / 24)) spot(y, edge, Math.abs(y - (box.top + box.bottom) / 2) * 0.3);
      for (const by of [2.5, 3.5, 5, 6.5, 8]) for (const [x, more] of [[(box.left + box.right) / 2, 0], [far ? box.right - 4 : box.left + 4, 5], [far ? box.right + 6 : box.left - 6, 12]]) { spot(box.top - by, x, 40 + by + more); spot(box.bottom + by, x, 40 + by + more); }
      item.spots = spots.sort((a, b) => a.cost - b.cost).filter((one, at, all) => one.cost < 2600 && all.slice(0, at).filter((other) => Math.abs(other.y - one.y) < 2).length < 1).slice(0, 14);
      // Several words are in the way at every height: it stops at the edge, level with its middle.
      if (!item.spots.length) item.spots = [{ y: (box.top + box.bottom) / 2, x: far ? shown.right + EDGE : shown.left - EDGE, cost: 2600, short: true }];
    }
    list.sort((a, b) => a.spots[0].y - b.spots[0].y);
    // The notes keep nearly the order of their things, and none lies over another. The cheapest way to place them all.
    let ways = [{ cost: 0, free: room[0], last: -FAR, done: [] }];
    for (let turnOf = 0; turnOf < count; turnOf += 1) {
      const next = [];
      for (const way of ways) {
        const left = list.filter((item) => !way.done.some((one) => one.item === item));
        for (const item of left.slice(0, 3)) for (const spot of item.spots) {
          if (spot.y < way.last + 10) continue;
          const put = (at, grip, cost) => { if (at + item.size <= room[1] + 0.5) next.push({ cost: way.cost + spot.cost + cost, free: at + item.size + gap, last: spot.y, done: [...way.done, { item, spot, at, grip }] }); };
          let fits = false; item.grips.forEach((grip, n) => { const at = spot.y - grip; if (at >= way.free) { fits = true; put(at, grip, n * 12 + (item.home === undefined ? 0 : Math.abs(at - item.home) * 0.2)); } });
          if (item.home !== undefined) { const at = Math.max(way.free, item.home), grip = spot.y - at; if (grip >= 6 && grip <= item.size - 6) { fits = true; put(at, grip, 4); } }
          // Up or down from its line, so that the ones after it can stay level with theirs.
          const level = spot.y - item.grips[0]; if (!fits) put(way.free, item.grips[0], 900 + Math.abs(way.free - level) * 2);
          if (item.home === undefined) for (let up = 20; up <= 160; up += 10) if (level - up >= way.free) put(level - up, item.grips[0], 900 + up * 2);
        }
      }
      if (!next.length) return;
      next.sort((a, b) => a.cost - b.cost); const kept = []; for (const one of next) { if (kept.length >= 220) break; if (!kept.some((other) => other.free <= one.free && other.last <= one.last && other.done.every(({ item }) => one.done.some((its) => its.item === item)))) kept.push(one); }
      ways = kept;
    }
    // Every line that turns does so at the same place and at the same angle, so they are parallel and none can cross.
    // `widen` moves the notes further out where a turn needs more room than there is.
    const { done } = ways[0], bent = done.filter(({ spot, at, grip }) => Math.abs(at + grip - spot.y) > 0.75), START = EDGE + 8;
    const short = Math.ceil(Math.max(0, ...bent.map(({ item, spot, at, grip }) => Math.abs(at + grip - spot.y) + START + 6 - Math.abs(item.end - (item.far ? item.shown.right : item.shown.left)))));
    if (short && widen) { widen(short); for (const item of list) item.end += short; }
    for (const { item, spot, at, grip } of done) {
      const { path, dot, shown, far } = item, way = far ? 1 : -1, flip = ([x, y]) => (along === "x" ? [x, y] : [y, x]), half = (n) => Math.round(n - 0.5) + 0.5;
      const y = half(spot.y), end = item.end, one = bent.find((other) => other.item === item), corner = (far ? shown.right : shown.left) + way * START, to = half(at + grip), across = Math.min(Math.abs(to - y), Math.max(0, Math.abs(end - corner)));
      const route = one ? [[spot.x + way * 3.5, y], [corner, y], [corner + way * across, to], [end, to]] : [[spot.x + way * 3.5, y], [end, y]], whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      const make = (attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", "path"); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); svg.append(node); };
      const line = (all) => drawn(all.map(flip));
      path.remove(); if (!spot.short) make({ class: "reached under", d: line([[far ? shown.right : shown.left, y], [spot.x, y]]) }); make({ class: "reached", d: line(route), ...whose });
      const [cx, cy] = flip([spot.x, y]); dot.setAttribute("cx", cx); dot.setAttribute("cy", cy); dot.setAttribute("class", "reached"); dot.setAttribute("r", 3.25); dot.dataset.reached = "true"; dot.dataset.open = String(!spot.short); svg.append(dot);
      item.move(one ? at : at + y - spot.y);
    }
  }

  // The compare page: its lines are in the board, and what is in the way is in the two frames.
  function board(board, changes, frames, scale) {
    const svg = board.querySelector(".leaders"), origin = board.getBoundingClientRect(), all = [...svg.querySelectorAll("path")], by = new Map(changes.map((change) => [String(change.n), change]));
    const move = (box, x = -origin.left, y = -origin.top, size = 1) => ({ left: x + box.left * size, top: y + box.top * size, right: x + box.right * size, bottom: y + box.bottom * size });
    const textIn = (root, skip) => { const inner = root.ownerDocument, walker = inner.createTreeWalker(root, 4), out = []; for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.data.trim() || node.parentElement.closest(skip)) continue; const range = inner.createRange(); for (const { index, 0: { length } } of node.data.matchAll(/[^\s\u00a0]+/g)) { range.setStart(node, index); range.setEnd(node, index + length); out.push(...range.getClientRects()); } } return out; };
    for (const side of ["before", "after"]) {
      const frame = frames[side], shown = move(frame.parentElement.getBoundingClientRect()), at = frame.getBoundingClientRect(), place = (box) => move(box, at.left - origin.left, at.top - origin.top, scale), inner = frame.contentWindow.document;
      const washes = [...inner.querySelectorAll(".critter-wash")], short = [];
      const dots = [...svg.querySelectorAll("circle")].filter((dot) => dot.dataset.side === side), boxOfThing = (n) => {
        const change = by.get(n), rect = change && change[side + "Rect"], wash = washes.find((node) => node.dataset.change === n); if (!rect && !wash) return null;
        const box = place(wash ? wash.getBoundingClientRect() : { left: rect.x, top: rect.y, right: rect.x + rect.width, bottom: rect.y + rect.height });
        for (const [low, high] of [["left", "right"], ["top", "bottom"]]) { box[low] = Math.min(shown[high], Math.max(shown[low], box[low])); box[high] = Math.max(shown[low], Math.min(shown[high], box[high])); } return box;
      };
      const words = [...textIn(inner.body, "#critter-change-islands, script, style").map(place), ...painted(inner.body).map((rect) => ({ ...place(rect), solid: true }))];
      const marks = washes.filter((node) => node.dataset.container !== "true").map((node) => place(node.getBoundingClientRect()));
      const lines = all.filter((path) => path.isConnected && path.dataset.side === side), notes = [...board.querySelectorAll(".note-box")].map((node) => ({ node, at: move(node.getBoundingClientRect()), about: (node.dataset.about || "").split(" "), beside: Boolean(node.closest(".notes")) }));
      const rows = { beside: [], over: [], under: [] }, lent = new Set();
      for (const { node, at, about, beside } of notes) {
        // Its line is the one about it that ends at it.
        const path = lines.find((line) => { const [x, y] = points(line).at(-1); return about.includes(line.dataset.n) && x > at.left - 16 && x < at.right + 16 && y > at.top - 16 && y < at.bottom + 16; }); if (!path) continue;
        let dot = dots.find((one) => one.dataset.n === path.dataset.n); const box = boxOfThing(path.dataset.n); if (!dot || !box) continue;
        // Two notes about one thing: each has a line and a dot of its own.
        if (lent.has(dot)) { dot = dot.cloneNode(); svg.append(dot); } lent.add(dot);
        if (beside) { const size = at.bottom - at.top, grips = [9.5]; for (let y = 28.5; y < size - 6; y += 19) grips.push(y); rows.beside.push({ path, dot, box, words, marks, shown, far: true, size, grips, end: at.left - 8, move: (y) => { node.style.top = parseFloat(node.style.top) + y - at.top + "px"; } }); continue; }
        const over = at.bottom < shown.top, turned = (one) => ({ left: one.top, right: one.bottom, top: one.left, bottom: one.right, solid: one.solid }), size = at.right - at.left;
        rows[over ? "over" : "under"].push({ path, dot, box: turned(box), words: words.map(turned), marks: marks.map(turned), shown: turned(shown), far: !over, size, home: at.left, grips: [0.5, 0.25, 0.75, 0.1, 0.9].map((share) => size * share), end: points(path).at(-1)[1], move: (x) => { node.style.left = parseFloat(node.style.left) + x - at.left + "px"; } });
      }
      const holder = board.querySelector(".notes");
      // Beside: up to where the page starts, and as far down as it takes.
      if (rows.beside.length === notes.filter(({ beside }) => beside).length && (side === "after")) straight(svg, rows.beside, "x", [move(holder.getBoundingClientRect()).top, 1e6], 14, (by) => {
        const margin = holder.parentElement; margin.style.marginLeft = (parseFloat(getComputedStyle(margin).marginLeft) || 0) + by + "px"; svg.setAttribute("width", +svg.getAttribute("width") + by); });
      for (const row of [rows.over, rows.under]) straight(svg, row, "y", [shown.left, shown.right], 14);
      for (const dot of svg.querySelectorAll("circle")) {
        if (dot.dataset.side !== side || dot.dataset.reached) continue;
        const change = by.get(dot.dataset.n), rect = change && change[side + "Rect"], wash = washes.find((node) => node.dataset.change === dot.dataset.n); if (!rect && !wash) continue;
        const box = place(wash ? wash.getBoundingClientRect() : { left: rect.x, top: rect.y, right: rect.x + rect.width, bottom: rect.y + rect.height }), [x, y] = [+dot.getAttribute("cx"), +dot.getAttribute("cy")];
        for (const [low, high] of [["left", "right"], ["top", "bottom"]]) { box[low] = Math.min(shown[high], Math.max(shown[low], box[low])); box[high] = Math.max(shown[low], Math.min(shown[high], box[high])); }
        const near = all.filter((path) => { const [first] = points(path); return path.dataset.side === side && Math.hypot(first[0] - x, first[1] - y) < 5; }), named = near.filter((path) => path.dataset.n === dot.dataset.n), paths = named.length ? named : near;
        if (dot.dataset.open !== "false") {
          // Kept clear of its neighbours, a line can come in level with something else, and end there. It goes back to the edge.
          const [path] = paths, ends = path && points(path);
          // Beside a row as wide as the piece, it would hang outside the picture: it sits on the edge instead, and touches the row.
          if (paths.length === 1 && Math.abs(box.right - shown.right) < 4 && x > shown.right && x < shown.right + 14 && y > box.top && y < box.bottom && ends[1][0] > x && Math.abs(ends[1][1] - ends[0][1]) < 1) { dot.setAttribute("cx", shown.right); path.setAttribute("d", "M" + [[shown.right + ends[0][0] - x, ends[0][1]], ...ends.slice(1)].map((one) => one.join(" ")).join("L")); continue; }
          if (paths.length !== 1 || (y > box.top - ASIDE && y < box.bottom + ASIDE) || Math.abs(ends[1][1] - ends[0][1]) > 1 || ends[1][0] < shown.right + EDGE || x > shown.right) continue;
          const out = shown.right + EDGE; dot.setAttribute("cx", out); dot.dataset.open = "false"; path.setAttribute("d", "M" + [[out + ends[0][0] - x, ends[0][1]], ...ends.slice(1)].map((one) => one.join(" ")).join("L"));
        }
        short.push({ dot, box, shown, paths: [...paths] });
      }
      if (!short.length) continue;
      // Between two words of a sentence there is room for a line, so here each word is its own box.
      lane(svg, short, words);
    }
  }
  return { board, straight };
})();
