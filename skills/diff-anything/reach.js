// On a picture somebody wrote on, a line that stopped at the picture's edge, because something was in its way, goes on
// to the thing it is about and ends there in the dot. It goes round words, pictures, bars
// and cards where there is a way round. Where there is none it goes straight in, over cards and pictures, between
// the words, and stays at the edge only when it would go over several of them.
window.diffAnythingReach = (() => {
  const DOTS = 9, STEP = 7, NEAR = 7, BESIDE = 5, ASIDE = 1, EDGE = 8, BENDS = 60, SECOND = 8, ROUND = 140, MARGIN = 30, STRIP = 24, FAR = 1e300;
  // How much of a line lies in a box. Asked for thousands of times for one line, so it makes nothing on the way.
  const inside = (a, b, box) => {
    const x = a[0], y = a[1], dx = b[0] - x, dy = b[1] - y; let from = 0, to = 1;
    if (Math.abs(dx) < 1e-6) { if (box.left > x || box.right < x) return 0; }
    else { let near = (box.left - x) / dx, far = (box.right - x) / dx; if (near > far) { const other = near; near = far; far = other; } if (near > from) from = near; if (far < to) to = far; if (from >= to) return 0; }
    if (Math.abs(dy) < 1e-6) { if (box.top > y || box.bottom < y) return 0; }
    else { let near = (box.top - y) / dy, far = (box.bottom - y) / dy; if (near > far) { const other = near; near = far; far = other; } if (near > from) from = near; if (far < to) to = far; if (from >= to) return 0; }
    return Math.hypot(x + dx * to - (x + dx * from), y + dy * to - (y + dy * from));
  };
  const turn = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]), crosses = ([a, b], [c, d]) => turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
  // How near a point is to a line.
  const off = (at, line) => { const x = at[0], y = at[1], x0 = line[0][0], y0 = line[0][1], x1 = line[1][0], y1 = line[1][1], dx = x1 - x0, dy = y1 - y0, share = Math.max(0, Math.min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy || 1))); return Math.hypot(x - x0 - share * dx, y - y0 - share * dy); };
  const wider = (box, by) => ({ left: box.left - by, top: box.top - by, right: box.right + by, bottom: box.bottom + by });
  const boxOf = ([[x0, y0], [x1, y1]]) => ({ left: Math.min(x0, x1), top: Math.min(y0, y1), right: Math.max(x0, x1), bottom: Math.max(y0, y1) }), meets = (a, b) => a.left <= b.right && a.right >= b.left && a.top <= b.bottom && a.bottom >= b.top;
  // A box of our own: what the page hands out works each side out again whenever it is asked.
  const plain = (box) => box && { left: box.left, top: box.top, right: box.right, bottom: box.bottom, solid: box.solid };
  const holds = (a, b) => a.left <= b.left + 1 && a.top <= b.top + 1 && a.right >= b.right - 1 && a.bottom >= b.bottom - 1;
  // The corners of a line that is drawn already: M, H, V and L are all there is.
  const points = (path) => { let at = [0, 0]; return [...path.getAttribute("d").matchAll(/([MLHV])([-\d.]+)(?: ([-\d.]+))?/g)].map(([, way, a, b]) => (at = way === "H" ? [+a, at[1]] : way === "V" ? [at[0], +a] : [+a, +b])); };

  // `short`: [{ dot, paths, box }], a line's dot, the lines that leave from it, and where its thing is. `shown`: the piece, as far as it shows. `lanes`: how
  // far up and down to look for a free way, where nobody knows what is in the way. `words`: boxes to
  // keep off. `marks`: other things that changed, where the line would seem to point. `ground`: what colour the piece is on, as
  // [r, g, b]. `more`: what else a stretch costs.
  function draw(svg, short, words, marks, ground, more = () => 0) {
    // A light piece on dark paper, or the other way round, has the colours of its own ground.
    const pale = !ground || ground.length < 3 || ground[0] * 0.3 + ground[1] * 0.59 + ground[2] * 0.11 > 128, own = pale !== document.documentElement.hasAttribute("data-dark") ? null : pale ? { halo: "#fff", line: "#71717a" } : { halo: "#17181c", line: "#b4b4bd" };
    const make = (name, attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", name); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); return node; };
    const lines = [...svg.querySelectorAll("path")].flatMap((path) => { const all = points(path); return all.slice(1).map((to, at) => Object.assign([all[at], to], { path })); }), ends = [...svg.querySelectorAll("circle")].filter((one) => !short.some(({ dot }) => dot === one)).map((one) => [+one.getAttribute("cx"), +one.getAttribute("cy")]);
    words = words.map(plain); marks = marks.map(plain);
    for (const { dot, paths, box: its, shown: whole, lanes } of short) {
      const box = plain(its), shown = plain(whole);
      const from = [+dot.getAttribute("cx"), +dot.getAttribute("cy")], start = paths.length ? points(paths[0])[0] : from;
      const others = marks.filter((mark) => !holds(mark, box) && !holds(box, mark)), region = wider({ left: Math.min(start[0], box.left), top: Math.min(start[1], box.top), right: Math.max(start[0], box.right), bottom: Math.max(start[1], box.bottom) }, ROUND), bounds = words.filter((word) => word.right - word.left > 1 && meets(word, region) && !(word.solid && (holds(word, box) || holds(box, word)))), beside = lines.filter((line) => !paths.includes(line.path) && meets(boxOf(line), region)).map((line) => ({ line, room: wider(boxOf(line), NEAR) }));
      // The edges of what it is in, and of the piece: a line that runs along one looks like part of it.
      const edges = [shown, ...words.filter((word) => word.solid && holds(word, box))], along = (a, b) => edges.some((edge) => (Math.abs(b[1] - a[1]) < 4 ? [edge.top, edge.bottom].some((y) => Math.abs(y - a[1]) < 5) && Math.min(Math.max(a[0], b[0]), edge.right) - Math.max(Math.min(a[0], b[0]), edge.left) > 8 : Math.abs(b[0] - a[0]) < 4 && [edge.left, edge.right].some((x) => Math.abs(x - a[0]) < 5) && Math.min(Math.max(a[1], b[1]), edge.bottom) - Math.max(Math.min(a[1], b[1]), edge.top) > 8));
      // What holds it is entered once: a line that leaves it again crosses its edge, such as the axis of a chart.
      const within = ([x, y], one, by = 1) => x >= one.left - by && x <= one.right + by && y >= one.top - by && y <= one.bottom + by, homes = edges.filter(Boolean), leaves = (a, b) => homes.some((one) => !within(b, one) && (within(a, one) || inside(a, b, one) > 1));
      // A line that goes level or upright, as most do, meets only what is in its own strip of the piece.
      const strips = [new Map(), new Map()], strip = (way, low) => { const key = Math.floor(low / STRIP); let all = strips[way].get(key); if (!all) strips[way].set(key, all = bounds.filter((word) => (way ? word.top : word.left) <= (key + 1) * STRIP && (way ? word.bottom : word.right) >= key * STRIP)); return all; };
      const nearby = (left, top, right, bottom) => (Math.floor(top / STRIP) === Math.floor(bottom / STRIP) ? strip(1, top) : Math.floor(left / STRIP) === Math.floor(right / STRIP) ? strip(0, left) : bounds);
      // Every part of a price only adds to it. So once it comes to `room`, where it can't win any more, the rest is not worked
      // out: FAR stands for it. The line that is found is the same.
      const price = (a, b, room = FAR) => {
        // Level and upright read as the lines outside do, so a slant has to be worth it.
        const long = Math.hypot(b[0] - a[0], b[1] - a[1]), left = Math.min(a[0], b[0]), right = Math.max(a[0], b[0]), top = Math.min(a[1], b[1]), bottom = Math.max(a[1], b[1]); let cost = Math.min(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])) < 1 ? long : long * 1.3 + 60;
        if (cost >= room) return FAR;
        for (const word of nearby(left, top, right, bottom)) { if (word.left > right || word.right < left || word.top > bottom || word.bottom < top) continue; const through = inside(a, b, word); if (through > 0 && (cost += 400 + through * 6) >= room) return FAR; }
        for (const mark of others) if (mark.left <= right && mark.right >= left && mark.top <= bottom && mark.bottom >= top) cost += inside(a, b, mark) * 1.5;
        if (cost >= room) return FAR;
        // Not over another line, nor so close beside one that the two look like one.
        for (const { line, room: near } of beside) { if (cost >= room) return FAR; if (near.left > right || near.right < left || near.top > bottom || near.bottom < top) continue; if (crosses([a, b], line)) cost += 400; for (let step = 8; step < long; step += 8) if (off([a[0] + (b[0] - a[0]) * step / long, a[1] + (b[1] - a[1]) * step / long], line) < NEAR) cost += 12; if (off(b, line) < NEAR) cost += 40; }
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
      // Nor along another line, nor by the dot of one: it would be read as going there.
      const dots = [...ends, ...short.filter((one) => one.dot !== dot && !one.dot.dataset.reached).map((one) => [+one.dot.getAttribute("cx"), +one.dot.getAttribute("cy")])];
      const crowds = (a, b, whole) => dots.some((one) => within(one, whole, NEAR) && off(one, [a, b]) < NEAR) || beside.some(({ line, room }) => { if (!meets(room, whole)) return false; let run = 0; const long = Math.hypot(b[0] - a[0], b[1] - a[1]); for (let step = 0; step <= long; step += 2) if (off([a[0] + (b[0] - a[0]) * step / long, a[1] + (b[1] - a[1]) * step / long], line) < 5) run += 2; return run > 14; });
      // No line is worth drawing over the piece itself, over another line, or at a slant.
      const level = (a, b) => Math.abs(b[0] - a[0]) <= 4 || Math.abs(b[1] - a[1]) <= 4;
      const clear = (a, b) => {
        if (!level(a, b)) return false; const whole = boxOf([a, b]);
        if (nearby(whole.left, whole.top, whole.right, whole.bottom).some((word) => meets(word, whole) && inside(a, b, word) > 1)) return false;
        return !along(a, b) && !leaves(a, b) && !beside.some(({ line, room }) => meets(room, whole) && crosses([a, b], line)) && !crowds(a, b, whole) && more(a, b) <= MARGIN;
      };
      // Most often there is no such way at all, and that is quick to see. Where there is one with a single bend, the best costs no
      // more than that, and nothing dearer has to be looked at.
      const far = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]); let cap = Infinity;
      for (const { to, extra } of places) if (far(start, to) + extra < cap && clear(start, to)) cap = Math.min(cap, price(start, to) + extra);
      for (const bend of bends) {
        const first = far(start, bend) + 14; let own = null;
        for (const { to, extra } of places) {
          if (first + far(bend, to) + extra >= cap) continue;
          own ??= clear(start, bend) ? price(start, bend) + 14 : FAR; if (own === FAR) break;
          if (clear(bend, to)) cap = Math.min(cap, own + extra + price(bend, to));
        }
      }
      if (cap === Infinity) {
        const known = new Map(), arrives = (bend) => { if (!known.has(bend)) known.set(bend, places.some(({ to }) => clear(bend, to))); return known.get(bend); };
        if (!bends.some((bend) => clear(start, bend) && bends.some((next) => next !== bend && level(bend, next) && known.get(next) !== false && clear(bend, next) && arrives(next)))) continue;
      }
      cap += 0.001;
      // What a place may still cost, with a little over for how sums are rounded. The way from a bend to an end is asked for
      // after every first bend: its price is kept, or that it was too much at some price.
      const limit = () => Math.min(best.cost, cap), left = (spent) => limit() - spent + 0.001, ways = new Map();
      const final = (bend, at, room) => {
        let all = ways.get(bend); if (!all) ways.set(bend, all = []);
        const own = all[at]; if (own && (own.cost < FAR || own.room >= room)) return own.cost;
        const cost = price(bend, places[at].to, room); all[at] = { cost, room }; return cost;
      };
      const last = (route, cost) => { const bend = route.at(-1); for (let at = 0; at < places.length; at += 1) { const { to, extra } = places[at]; if (cost + extra + Math.hypot(to[0] - bend[0], to[1] - bend[1]) < limit()) { const own = cost + extra + final(bend, at, left(cost + extra)); if (own < best.cost) offer([...route, to], own); } } };
      const firsts = bends.filter((bend) => Math.hypot(bend[0] - start[0], bend[1] - start[1]) < limit()).map((bend) => ({ bend, cost: price(start, bend, left(14)) + 14 })).sort((a, b) => a.cost - b.cost);
      for (const { bend, cost } of firsts) if (cost < limit()) last([start, bend], cost);
      if (best.cost > Math.hypot(best.route.at(-1)[0] - start[0], best.route.at(-1)[1] - start[1]) + 50) for (const { bend, cost } of firsts.filter((one, at) => at < SECOND || round.includes(one.bend))) for (const next of bends) if (next !== bend && cost + 14 + Math.hypot(next[0] - bend[0], next[1] - bend[1]) < limit()) { const both = cost + price(bend, next, left(cost + 14)) + 14; if (both < limit()) last([start, bend, next], both); }
      // Nor is one worth drawing a long way round.
      const long = (route) => route.slice(1).reduce((sum, to, at) => sum + Math.hypot(to[0] - route[at][0], to[1] - route[at][1]), 0), [first, ending] = [best.route[0], best.route.at(-1)];
      if (long(best.route) > long([first, ending]) * 1.7 + 60 || best.route.slice(1).some((to, at) => !clear(best.route[at], to))) continue;
      const { route } = best, end = route.at(-1), d = "M" + route.map((one) => one.map((n) => Math.round(n * 2) / 2).join(" ")).join("L");
      // It ends in the thing, so the dot moves there: over the line, with an edge of paper.
      const whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      svg.append(...paths, make("path", { class: "reached", d, ...whose, ...(own ? { style: "stroke: " + own.line + " !important" } : {}) }));
      if (own) dot.setAttribute("style", "fill: " + own.line + "; stroke: " + own.halo);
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

  // A line with no way round goes straight in from the edge, over cards and pictures, in the lane that meets the fewest words.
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
      const d = "M" + best.way.map((one) => flip(one).map((n) => Math.round(n * 2) / 2).join(" ")).join("L"), end = flip(best.way.at(-1)), whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      paths[0].remove(); svg.append(make({ class: "reached under", d: "M" + flip([best.way.at(-1)[0], down ? shown.top : shown.bottom]).join(" ") + "L" + end.join(" ") }), make({ class: "reached", d, ...whose }));
      dot.setAttribute("cx", end[0]); dot.setAttribute("cy", end[1]); dot.setAttribute("class", "reached"); dot.setAttribute("r", 3.25); dot.dataset.open = dot.dataset.reached = "true"; svg.append(dot);
    }
  }

  // Before anything goes round or slopes: every note is put where its line can run dead straight, from the note to the
  // thing. The line may meet its note at any height of it (or any place along it, for a note over or under the picture).
  // Things too close together for that get one square corner outside the picture.
  function straight(svg, list, along, room, gap) {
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
    // Square corners each have a lane of their own: of those going up the highest turns nearest the picture, of those going down the lowest.
    const { done } = ways[0], bent = done.filter(({ spot, at, grip }) => Math.abs(at + grip - spot.y) > 0.75), rising = bent.filter(({ spot, at, grip }) => at + grip < spot.y), falling = bent.filter((one) => !rising.includes(one)).reverse();
    for (const { item, spot, at, grip } of done) {
      const { path, dot, shown, far } = item, way = far ? 1 : -1, flip = ([x, y]) => (along === "x" ? [x, y] : [y, x]), half = (n) => Math.round(n - 0.5) + 0.5;
      const y = half(spot.y), end = item.end, one = bent.find((other) => other.item === item), lane = one ? Math.max(rising.indexOf(one), falling.indexOf(one)) : 0, corner = (far ? shown.right : shown.left) + way * (EDGE + 6 + lane * 6), to = half(at + grip);
      const route = one ? [[spot.x + way * 3.5, y], [corner, y], [corner, to], [end, to]] : [[spot.x + way * 3.5, y], [end, y]], whose = Object.fromEntries(["n", "side"].filter((key) => dot.dataset[key]).map((key) => ["data-" + key, dot.dataset[key]]));
      const make = (attributes) => { const node = document.createElementNS("http://www.w3.org/2000/svg", "path"); for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value); svg.append(node); };
      const line = (all) => "M" + all.map((point) => flip(point).join(" ")).join("L");
      path.remove(); if (!spot.short) make({ class: "reached under", d: line([[far ? shown.right : shown.left, y], [spot.x, y]]) }); make({ class: "reached", d: line(route), ...whose });
      const [cx, cy] = flip([spot.x, y]); dot.setAttribute("cx", cx); dot.setAttribute("cy", cy); dot.setAttribute("class", "reached"); dot.setAttribute("r", 3.25); dot.dataset.reached = "true"; dot.dataset.open = String(!spot.short); svg.append(dot);
      item.move(one ? at : at + y - spot.y);
    }
  }

  // The compare page: its lines are in the board, and what is in the way is in the two frames.
  function board(board, changes, frames, scale) {
    const svg = board.querySelector(".leaders"), origin = board.getBoundingClientRect(), all = [...svg.querySelectorAll("path")], by = new Map(changes.map((change) => [String(change.n), change]));
    const move = (box, x = -origin.left, y = -origin.top, size = 1) => ({ left: x + box.left * size, top: y + box.top * size, right: x + box.right * size, bottom: y + box.bottom * size });
    const textIn = (root, skip, apart) => { const inner = root.ownerDocument, walker = inner.createTreeWalker(root, 4), out = []; for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.data.trim() || node.parentElement.closest(skip)) continue; const range = inner.createRange(); if (apart) { for (const { index, 0: { length } } of node.data.matchAll(/[^\s\u00a0]+/g)) { range.setStart(node, index); range.setEnd(node, index + length); out.push(...range.getClientRects()); } continue; } range.selectNodeContents(node); out.push(...[...range.getClientRects()].filter((one) => one.width > 1)); } return out; };
    const outside = [...board.querySelectorAll("figcaption, .note-box")].flatMap((node) => textIn(node, "script").map((box) => move(box)));
    for (const side of ["before", "after"]) {
      const frame = frames[side], shown = move(frame.parentElement.getBoundingClientRect()), at = frame.getBoundingClientRect(), place = (box) => move(box, at.left - origin.left, at.top - origin.top, scale), inner = frame.contentWindow.document;
      const washes = [...inner.querySelectorAll(".critter-wash")], short = [];
      const dots = [...svg.querySelectorAll("circle")].filter((dot) => dot.dataset.side === side), boxOfThing = (n) => {
        const change = by.get(n), rect = change && change[side + "Rect"], wash = washes.find((node) => node.dataset.change === n); if (!rect && !wash) return null;
        const box = place(wash ? wash.getBoundingClientRect() : { left: rect.x, top: rect.y, right: rect.x + rect.width, bottom: rect.y + rect.height });
        for (const [low, high] of [["left", "right"], ["top", "bottom"]]) { box[low] = Math.min(shown[high], Math.max(shown[low], box[low])); box[high] = Math.max(shown[low], Math.min(shown[high], box[high])); } return box;
      };
      const words = [...textIn(inner.body, "#critter-change-islands, script, style", true).map(place), ...painted(inner.body).map((rect) => ({ ...place(rect), solid: true }))];
      const marks = washes.filter((node) => node.dataset.container !== "true").map((node) => place(node.getBoundingClientRect()));
      const lines = all.filter((path) => path.isConnected && path.dataset.side === side), notes = [...board.querySelectorAll(".note-box")].map((node) => ({ node, at: move(node.getBoundingClientRect()), about: (node.dataset.about || "").split(" "), beside: Boolean(node.closest(".notes")) }));
      const rows = { beside: [], over: [], under: [] };
      for (const { node, at, about, beside } of notes) {
        // Its line is the one about it that ends at it.
        const path = lines.find((line) => { const [x, y] = points(line).at(-1); return about.includes(line.dataset.n) && x > at.left - 16 && x < at.right + 16 && y > at.top - 16 && y < at.bottom + 16; }); if (!path) continue;
        const dot = dots.find((one) => one.dataset.n === path.dataset.n), box = boxOfThing(path.dataset.n); if (!dot || !box || dot.dataset.reached || lines.filter((line) => line.dataset.n === path.dataset.n).length > 1) continue;
        if (beside) { const size = at.bottom - at.top, grips = [9.5]; for (let y = 28.5; y < size - 6; y += 19) grips.push(y); rows.beside.push({ path, dot, box, words, marks, shown, far: true, size, grips, end: at.left - 8, move: (y) => { node.style.top = parseFloat(node.style.top) + y - at.top + "px"; } }); continue; }
        const over = at.bottom < shown.top, turned = (one) => ({ left: one.top, right: one.bottom, top: one.left, bottom: one.right, solid: one.solid }), size = at.right - at.left;
        rows[over ? "over" : "under"].push({ path, dot, box: turned(box), words: words.map(turned), marks: marks.map(turned), shown: turned(shown), far: !over, size, home: at.left, grips: [0.5, 0.25, 0.75, 0.1, 0.9].map((share) => size * share), end: points(path).at(-1)[1], move: (x) => { node.style.left = parseFloat(node.style.left) + x - at.left + "px"; } });
      }
      const holder = board.querySelector(".notes");
      // Beside: up to where the page starts, and as far down as it takes.
      if (rows.beside.length === notes.filter(({ beside }) => beside).length && (side === "after")) straight(svg, rows.beside, "x", [move(holder.getBoundingClientRect()).top, 1e6], 14);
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
      const way = [[...outside, ...textIn(inner.body, "#critter-change-islands, script, style").map(place).map((box) => wider(box, 1)), ...painted(inner.body).map((rect) => ({ ...wider(place(rect), 1), solid: true }))], washes.filter((node) => node.dataset.container !== "true").map((node) => place(node.getBoundingClientRect())), (getComputedStyle(frame).backgroundColor.match(/[\d.]+/g) || []).slice(0, 3).map(Number)];
      draw(svg, short, ...way);
      // Between two words of a sentence there is room for a line, so here each word is its own box.
      if (short.some(({ dot }) => !dot.dataset.reached)) lane(svg, short, [...textIn(inner.body, "#critter-change-islands, script, style", true).map(place), ...way[0].filter((word) => word.solid)]);
    }
  }
  return { draw, board, straight };
})();
