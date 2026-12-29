// On a picture somebody wrote on, a line that stopped at the picture's edge, because something was in its way, goes on
// to the thing it is about and ends there in the dot. It goes round words, pictures, bars
// and cards where there is a way round, and stays at the edge
// when there is none: it never crosses what is on the piece. Off unless it is asked for: see REACH in main.rs.
window.diffAnythingReach = (() => {
  const DOTS = 9, STEP = 7, NEAR = 7, BESIDE = 5, ASIDE = 1, EDGE = 8, BENDS = 60, SECOND = 8, ROUND = 140, MARGIN = 30, FAR = 1e300;
  // The part of a line that lies in a box, and how long it is.
  const part = ([x0, y0], [x1, y1], box) => {
    let [from, to] = [0, 1]; const dx = x1 - x0, dy = y1 - y0;
    for (const [d, near, far] of [[dx, box.left - x0, box.right - x0], [dy, box.top - y0, box.bottom - y0]]) {
      if (Math.abs(d) < 1e-6) { if (near > 0 || far < 0) return null; continue; }
      const [a, b] = [near / d, far / d]; from = Math.max(from, Math.min(a, b)); to = Math.min(to, Math.max(a, b)); if (from >= to) return null;
    }
    return [[x0 + dx * from, y0 + dy * from], [x0 + dx * to, y0 + dy * to]];
  };
  const inside = (a, b, box) => { const own = part(a, b, box); return own ? Math.hypot(own[1][0] - own[0][0], own[1][1] - own[0][1]) : 0; };
  const turn = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]), crosses = ([a, b], [c, d]) => turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
  // How near a point is to a line.
  const off = ([x, y], [[x0, y0], [x1, y1]]) => { const dx = x1 - x0, dy = y1 - y0, share = Math.max(0, Math.min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy || 1))); return Math.hypot(x - x0 - share * dx, y - y0 - share * dy); };
  const wider = (box, by) => ({ left: box.left - by, top: box.top - by, right: box.right + by, bottom: box.bottom + by });
  const boxOf = ([[x0, y0], [x1, y1]]) => ({ left: Math.min(x0, x1), top: Math.min(y0, y1), right: Math.max(x0, x1), bottom: Math.max(y0, y1) }), meets = (a, b) => a.left <= b.right && a.right >= b.left && a.top <= b.bottom && a.bottom >= b.top;
  const holds = (a, b) => a.left <= b.left + 1 && a.top <= b.top + 1 && a.right >= b.right - 1 && a.bottom >= b.bottom - 1;
  // The corners of a line that is drawn already: M, H, V and L are all there is.
  const points = (path) => { let at = [0, 0]; return [...path.getAttribute("d").matchAll(/([MLHV])([-\d.]+)(?: ([-\d.]+))?/g)].map(([, way, a, b]) => (at = way === "H" ? [+a, at[1]] : way === "V" ? [at[0], +a] : [+a, +b])); };

  // `short`: [{ dot, paths, box }], a line's dot, the lines that leave from it, and where its thing is. `shown`: the piece, as far as it shows. `lanes`: how
  // far up and down to look for a free way, where nobody knows what is in the way. `words`: boxes to
  // keep off. `marks`: other things that changed, where the line would seem to point. `ground`: what colour the piece is on, as
  // [r, g, b]. `more`: what else a stretch costs.
  function draw(svg, short, words, marks, ground, more = () => 0) {
    // A light piece on dark paper, or the other way round, has the colours of its own ground.
    const pale = !ground || ground.length < 3 || ground[0] * 0.3 + ground[1] * 0.59 + ground[2] * 0.11 > 128, own = pale !== document.documentElement.hasAttribute("data-dark") ? null : pale ? { halo: "#fff", line: "#71717a", check: "#b45309" } : { halo: "#17181c", line: "#b4b4bd", check: "#fbbf24" };
    const make = (name, attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", name); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); return node; };
    const lines = [...svg.querySelectorAll("path")].flatMap((path) => { const all = points(path); return all.slice(1).map((to, at) => Object.assign([all[at], to], { path })); }), ends = [...svg.querySelectorAll("circle")].filter((one) => !short.some(({ dot }) => dot === one)).map((one) => [+one.getAttribute("cx"), +one.getAttribute("cy")]);
    for (const { dot, paths, box, shown, lanes } of short) {
      const from = [+dot.getAttribute("cx"), +dot.getAttribute("cy")], start = paths.length ? points(paths[0])[0] : from;
      const others = marks.filter((mark) => !holds(mark, box) && !holds(box, mark)), region = wider({ left: Math.min(start[0], box.left), top: Math.min(start[1], box.top), right: Math.max(start[0], box.right), bottom: Math.max(start[1], box.bottom) }, ROUND), bounds = words.filter((word) => word.right - word.left > 1 && meets(word, region) && !(word.solid && (holds(word, box) || holds(box, word)))), beside = lines.filter((line) => !paths.includes(line.path) && meets(boxOf(line), region)).map((line) => ({ line, room: wider(boxOf(line), NEAR) }));
      // The edges of what it is in, and of the piece: a line that runs along one looks like part of it.
      const edges = [shown, ...words.filter((word) => word.solid && holds(word, box))], along = (a, b) => edges.some((edge) => (Math.abs(b[1] - a[1]) < 4 ? [edge.top, edge.bottom].some((y) => Math.abs(y - a[1]) < 5) && Math.min(Math.max(a[0], b[0]), edge.right) - Math.max(Math.min(a[0], b[0]), edge.left) > 8 : Math.abs(b[0] - a[0]) < 4 && [edge.left, edge.right].some((x) => Math.abs(x - a[0]) < 5) && Math.min(Math.max(a[1], b[1]), edge.bottom) - Math.max(Math.min(a[1], b[1]), edge.top) > 8));
      // What holds it is entered once: a line that leaves it again crosses its edge, such as the axis of a chart.
      const within = ([x, y], one, by = 1) => x >= one.left - by && x <= one.right + by && y >= one.top - by && y <= one.bottom + by, homes = edges.filter(Boolean), leaves = (a, b) => homes.some((one) => !within(b, one) && (within(a, one) || inside(a, b, one) > 1));
      // Every part of a price only adds to it. So once it comes to `room`, where it can't win any more, the rest is not worked
      // out: FAR stands for it. The line that is found is the same.
      const price = (a, b, room = FAR) => {
        // Level and upright read as the lines outside do, so a slant has to be worth it.
        const long = Math.hypot(b[0] - a[0], b[1] - a[1]), whole = boxOf([a, b]); let cost = Math.min(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])) < 1 ? long : long * 1.3 + 60;
        if (cost >= room) return FAR;
        for (const word of bounds) { if (word.left > whole.right || word.right < whole.left || word.top > whole.bottom || word.bottom < whole.top) continue; const through = inside(a, b, word); if (through > 0 && (cost += 400 + through * 6) >= room) return FAR; }
        for (const mark of others) cost += inside(a, b, mark) * 1.5;
        if (cost >= room) return FAR;
        // Not over another line, nor so close beside one that the two look like one.
        for (const { line, room: near } of beside) { if (cost >= room) return FAR; if (!meets(near, whole)) continue; if (crosses([a, b], line)) cost += 400; for (let step = 8; step < long; step += 8) if (off([a[0] + (b[0] - a[0]) * step / long, a[1] + (b[1] - a[1]) * step / long], line) < NEAR) cost += 12; if (off(b, line) < NEAR) cost += 40; }
        return cost + more(a, b) + (along(a, b) ? 200 : 0) + (leaves(a, b) ? 400 : 0);
      };
      // Where on its edge the line can end: what is nearest, unless another way in is clear.
      const at = (share, low, high) => low + (high - low) * share, [w, h] = [box.right - box.left, box.bottom - box.top], shares = (long) => (long < 14 ? [0.5] : [0.5, 0.25, 0.75, 0.1, 0.9]);
      const places = [...shares(w).flatMap((share) => [[at(share, box.left, box.right), box.top], [at(share, box.left, box.right), box.bottom]]), ...shares(h).flatMap((share) => [[box.left, at(share, box.top, box.bottom)], [box.right, at(share, box.top, box.bottom)]])]
        // Beside it, as every other line ends, or at its edge where there is no room beside it.
        .flatMap(([x, y]) => { const out = [x + (x <= box.left ? -BESIDE : x >= box.right ? BESIDE : 0), y + (y <= box.top ? -BESIDE : y >= box.bottom ? BESIDE : 0)]; return [{ to: out, flush: 0 }, { to: [x, y], flush: 40 }]; })
        .filter(({ to }) => homes.every((one) => within(to, one)))
        .filter(({ to: [x, y] }) => (!shown || (x >= shown.left + 4 && x <= shown.right - 4 && y >= shown.top + 4 && y <= shown.bottom - 4)) && !bounds.some((word) => x > word.left - (word.solid ? 1 : 5) && x < word.right + (word.solid ? 1 : 5) && y > word.top - (word.solid ? 1 : 5) && y < word.bottom + (word.solid ? 1 : 5)))
        // A row as wide as the piece has no room at its end: the dot sits on the edge of the piece, and touches the row.
        .concat(!shown ? [] : [["right", 1], ["left", -1]].filter(([side]) => Math.abs(box[side] - shown[side]) < 4 && Math.sign(start[0] - shown[side]) === (side === "right" ? 1 : -1)).flatMap(([side, way]) => shares(h).map((share) => ({ to: [shown[side], at(share, box.top, box.bottom)], flush: 20, way })))
          .filter(({ to: [x, y], way }) => !bounds.some((word) => !word.solid && y > word.top - 4 && y < word.bottom + 4 && (way > 0 ? word.right > x - 3.5 : word.left < x + 3.5))))
        .map(({ to, flush }) => ({ to, extra: flush + (ends.some((end) => Math.hypot(end[0] - to[0], end[1] - to[1]) < DOTS) ? 80 : 0) }));
      if (!places.length) continue;
      let best = null; const offer = (route, cost) => { if (!best || cost < best.cost) best = { route, cost }; };
      for (const { to, extra } of places) offer([start, to], price(start, to) + extra);
      // One bend or two, where they keep the line off something: at a corner of what is in the way, or level with either end.
      const near = places.map(({ to }) => to).sort((a, b) => Math.hypot(a[0] - start[0], a[1] - start[1]) - Math.hypot(b[0] - start[0], b[1] - start[1])).slice(0, 6), blocks = bounds.filter((word) => near.some((to) => inside(start, to, word) > 0)).slice(0, 14);
      const corners = blocks.flatMap((word) => { const { left, top, right, bottom } = wider(word, STEP); return [[left, top], [right, top], [left, bottom], [right, bottom]]; }), seen = new Set();
      // Round all of it at once, on either side: always tried, where the others are only the shortest few.
      const hull = blocks.length ? wider({ left: Math.min(...blocks.map((one) => one.left)), top: Math.min(...blocks.map((one) => one.top)), right: Math.max(...blocks.map((one) => one.right)), bottom: Math.max(...blocks.map((one) => one.bottom)) }, STEP) : null;
      const round = hull ? [start, ...near].flatMap(([x, y]) => [[hull.left, y], [hull.right, y], [x, hull.top], [x, hull.bottom]]) : [];
      const bends = [...corners, ...(lanes || []).flatMap((by) => [[start[0], start[1] + by], ...places.slice(0, 2).map(({ to }) => [to[0], start[1] + by])]), ...corners.flatMap(([x, y]) => [[x, start[1]], [start[0], y]]), ...places.flatMap(({ to }) => [[start[0], to[1]], [to[0], start[1]], ...corners.flatMap(([x, y]) => [[x, to[1]], [to[0], y]]), ...[0.25, 0.5, 0.75].flatMap((share) => [[to[0], at(share, start[1], to[1])], [start[0], at(share, start[1], to[1])], [at(share, start[0], to[0]), to[1]]])])]
        .filter((bend) => { const key = bend.map((n) => Math.round(n / 3)).join(); return !seen.has(key) && seen.add(key); })
        .map((bend) => ({ bend, long: Math.min(...places.map(({ to }) => Math.hypot(bend[0] - start[0], bend[1] - start[1]) + Math.hypot(to[0] - bend[0], to[1] - bend[1]))) })).sort((a, b) => a.long - b.long).slice(0, BENDS).map((one) => one.bend).concat(round);
      // What a place may still cost, with a little over for how sums are rounded. The way from a bend to an end is asked for
      // after every first bend: its price is kept, or that it was too much at some price.
      const left = (spent) => best.cost - spent + 0.001, ways = new Map();
      const final = (bend, at, room) => {
        let all = ways.get(bend); if (!all) ways.set(bend, all = []);
        const own = all[at]; if (own && (own.cost < FAR || own.room >= room)) return own.cost;
        const cost = price(bend, places[at].to, room); all[at] = { cost, room }; return cost;
      };
      const last = (route, cost) => { const bend = route.at(-1); for (let at = 0; at < places.length; at += 1) { const { to, extra } = places[at]; if (cost + extra + Math.hypot(to[0] - bend[0], to[1] - bend[1]) < best.cost) { const own = cost + extra + final(bend, at, left(cost + extra)); if (own < best.cost) offer([...route, to], own); } } };
      const firsts = bends.filter((bend) => Math.hypot(bend[0] - start[0], bend[1] - start[1]) < best.cost).map((bend) => ({ bend, cost: price(start, bend, left(14)) + 14 })).sort((a, b) => a.cost - b.cost);
      for (const { bend, cost } of firsts) if (cost < best.cost) last([start, bend], cost);
      if (best.cost > Math.hypot(best.route.at(-1)[0] - start[0], best.route.at(-1)[1] - start[1]) + 50) for (const { bend, cost } of firsts.filter((one, at) => at < SECOND || round.includes(one.bend))) for (const next of bends) if (next !== bend && cost + 14 + Math.hypot(next[0] - bend[0], next[1] - bend[1]) < best.cost) { const both = cost + price(bend, next, left(cost + 14)) + 14; if (both < best.cost) last([start, bend, next], both); }
      // Nor along another line, nor by the dot of one: it would be read as going there.
      const dots = [...ends, ...short.filter((one) => one.dot !== dot && !one.dot.dataset.reached).map((one) => [+one.dot.getAttribute("cx"), +one.dot.getAttribute("cy")])];
      const crowds = (a, b) => dots.some((one) => off(one, [a, b]) < NEAR) || beside.some(({ line }) => { let run = 0; const long = Math.hypot(b[0] - a[0], b[1] - a[1]); for (let step = 0; step <= long; step += 2) if (off([a[0] + (b[0] - a[0]) * step / long, a[1] + (b[1] - a[1]) * step / long], line) < 5) run += 2; return run > 14; });
      // No line is worth drawing over the piece itself, over another line, at a slant, or a long way round.
      const long = (route) => route.slice(1).reduce((sum, to, at) => sum + Math.hypot(to[0] - route[at][0], to[1] - route[at][1]), 0), [first, ending] = [best.route[0], best.route.at(-1)];
      if (long(best.route) > long([first, ending]) * 1.7 + 60 || best.route.slice(1).some((to, at) => { const own = [best.route[at], to]; return Math.min(Math.abs(to[0] - own[0][0]), Math.abs(to[1] - own[0][1])) > 4 || bounds.some((word) => inside(...own, word) > 1) || beside.some(({ line }) => crosses(own, line)) || along(...own) || leaves(...own) || more(...own) > MARGIN || crowds(...own); })) continue;
      const { route } = best, end = route.at(-1), d = "M" + route.map((one) => one.map((n) => Math.round(n * 2) / 2).join(" ")).join("L"), check = paths.some((path) => path.dataset.check) ? { "data-check": "true" } : {}, tone = own && (check["data-check"] ? own.check : own.line);
      // It ends in the thing, so the dot moves there: over the line, with an edge of paper.
      const whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      svg.append(...paths, make("path", { class: "reached", d, ...whose, ...check, ...(own ? { style: "stroke: " + tone + " !important" } : {}) }));
      if (own) dot.setAttribute("style", "fill: " + tone + "; stroke: " + own.halo);
      for (const path of paths) path.setAttribute("class", "reached");
      dot.setAttribute("cx", end[0]); dot.setAttribute("cy", end[1]); dot.setAttribute("class", "reached"); dot.setAttribute("r", 3.25); dot.dataset.open = dot.dataset.reached = "true"; svg.append(dot);
      for (let i = 1; i < route.length; i += 1) lines.push([route[i - 1], route[i]]); ends.push(end);
    }
  }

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

  // The compare page: its lines are in the board, and what is in the way is in the two frames.
  function board(board, changes, frames, scale) {
    const svg = board.querySelector(".leaders"), origin = board.getBoundingClientRect(), all = [...svg.querySelectorAll("path")], by = new Map(changes.map((change) => [String(change.n), change]));
    const move = (box, x = -origin.left, y = -origin.top, size = 1) => ({ left: x + box.left * size, top: y + box.top * size, right: x + box.right * size, bottom: y + box.bottom * size });
    const textIn = (root, skip) => { const inner = root.ownerDocument, walker = inner.createTreeWalker(root, 4), out = []; for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.data.trim() || node.parentElement.closest(skip)) continue; const range = inner.createRange(); range.selectNodeContents(node); out.push(...[...range.getClientRects()].filter((one) => one.width > 1)); } return out; };
    const outside = [...board.querySelectorAll("figcaption, .note-box")].flatMap((node) => textIn(node, "script").map((box) => move(box)));
    for (const side of ["before", "after"]) {
      const frame = frames[side], shown = move(frame.parentElement.getBoundingClientRect()), at = frame.getBoundingClientRect(), place = (box) => move(box, at.left - origin.left, at.top - origin.top, scale), inner = frame.contentWindow.document;
      const washes = [...inner.querySelectorAll(".critter-wash")], short = [];
      for (const dot of svg.querySelectorAll("circle")) {
        if (dot.dataset.side !== side) continue;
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
      draw(svg, short, [...outside, ...textIn(inner.body, "#critter-change-islands, script, style").map(place).map((box) => wider(box, 1)), ...painted(inner.body).map((rect) => ({ ...wider(place(rect), 1), solid: true }))], washes.filter((node) => node.dataset.container !== "true").map((node) => place(node.getBoundingClientRect())), (getComputedStyle(frame).backgroundColor.match(/[\d.]+/g) || []).slice(0, 3).map(Number));
    }
  }
  return { draw, board };
})();
