  // What a drawing did, read off the two of them: the bars of a chart, a line on a map, the colours of a picture, a
  // piece on a board. Their parts have no words on them, so matched one by one they say nothing, or something untrue.
  // Only what was measured is said: which way the bars run, not what they stand for.
  const readDrawings = (() => {
  const kindOf = (own) => own.tagName + " " + String(own.getAttribute("class") || "").trim().split(/\s+/)[0];
  const words = (own) => own.textContent.replace(/\s+/g, " ").trim();
  const short = (text) => (text.length > 30 ? text.slice(0, 26).trim() + "…" : text);
  const viewOf = (own) => own.ownerDocument.defaultView;
  const paint = (own) => {
    const style = viewOf(own).getComputedStyle(own), clear = (value) => !value || value === "none" || /^transparent$|, 0\)$/.test(value);
    if (!own.ownerSVGElement) return { fill: clear(style.backgroundColor) ? "" : style.backgroundColor, stroke: "" };
    return { fill: clear(style.fill) || own.tagName === "line" ? "" : style.fill, stroke: clear(style.stroke) || !parseFloat(style.strokeWidth) ? "" : style.stroke };
  };
  // A colour in one plain word.
  const colourWord = (value) => {
    const [r, g, b] = (String(value).match(/[0-9.]+/g) || [0, 0, 0]).map((one) => Number(one) / 255), high = Math.max(r, g, b), low = Math.min(r, g, b), light = (high + low) / 2, vivid = high - low;
    if (light < 0.13 && vivid < 0.15) return "black"; if (light > 0.94) return "white"; if (vivid < 0.1) return "grey";
    const hue = (60 * (high === r ? ((g - b) / vivid + 6) % 6 : high === g ? (b - r) / vivid + 2 : (r - g) / vivid + 4) + 360) % 360;
    if (hue >= 20 && hue < 62 && vivid < 0.36) return light > 0.55 ? "beige" : "brown";
    return hue < 16 || hue >= 344 ? "red" : hue < 42 ? (light < 0.36 ? "brown" : "orange") : hue < 66 ? "yellow" : hue < 165 ? "green" : hue < 196 ? "teal" : hue < 250 ? "blue" : hue < 292 ? "purple" : "pink";
  };
  const shapeWord = (own) => {
    const { fill, stroke } = paint(own), tag = own.tagName.toLowerCase();
    if (!own.ownerSVGElement) { const box = own.getBoundingClientRect(), round = parseFloat(viewOf(own).getComputedStyle(own).borderTopLeftRadius) || 0; return Math.abs(box.width - box.height) < 1.5 && (round >= box.width / 2 - 1 || viewOf(own).getComputedStyle(own).borderTopLeftRadius === "50%") ? "circle" : ""; }
    return tag === "line" || (/^(path|polyline)$/.test(tag) && stroke && !fill) ? "line" : tag === "circle" ? "circle" : tag === "ellipse" ? "oval" : tag === "rect" ? "box" : /^(path|polygon|polyline)$/.test(tag) ? "shape" : "";
  };
  const nameShape = (own) => { const noun = shapeWord(own), { fill, stroke } = paint(own); return noun && own.ownerSVGElement && (stroke || fill) ? "The " + colourWord(noun === "line" ? stroke : fill || stroke) + " " + noun : noun ? "The " + noun : ""; };

  // ---- charts
  // The points of a line, where it goes from point to point in even steps, as a line of data does.
  const pointsOf = (own) => {
    const text = own.tagName.toLowerCase() === "polyline" ? "M" + (own.getAttribute("points") || "") : own.getAttribute("d") || "", out = []; let at = [0, 0];
    for (const [, letter, rest] of text.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)) {
      const all = (rest.match(/-?[0-9]*\.?[0-9]+(?:e-?[0-9]+)?/g) || []).map(Number), take = { M: 2, L: 2, T: 2, H: 1, V: 1, C: 6, S: 4, Q: 4 }[letter.toUpperCase()]; if (/z/i.test(letter)) return []; if (!take) return [];
      for (let index = 0; index + take <= all.length; index += take) { const end = all.slice(index, index + take), near = letter !== letter.toUpperCase(), big = letter.toUpperCase(), [x, y] = big === "H" ? [end[0], near ? 0 : at[1]] : big === "V" ? [near ? 0 : at[0], end[0]] : end.slice(-2); at = near ? [at[0] + x, at[1] + y] : [x, y]; out.push(at); }
    }
    const steps = out.slice(1).map((point, index) => point[0] - out[index][0]);
    return out.length >= 5 && steps.every((step) => step > 0) && Math.max(...steps) < Math.min(...steps) * 1.5 ? out : [];
  };
  const chartsIn = (doc) => {
    const found = [], groups = new Map(), near = (list, of, by = 1.5) => Math.max(...list.map(of)) - Math.min(...list.map(of)) <= by;
    for (const own of doc.body.querySelectorAll("*")) {
      if (own.closest("#critter-change-islands") || /^(style|script|text|tspan|svg|g|defs|title)$/i.test(own.tagName) || own.children.length || words(own)) continue;
      const box = own.getBoundingClientRect(); if (box.width < 1 || box.height < 1) continue;
      if (own.ownerSVGElement && /^(path|polyline)$/i.test(own.tagName) && shapeWord(own) === "line") {
        const points = pointsOf(own), svg = own.ownerSVGElement; if (points.length && box.width > svg.getBoundingClientRect().width * 0.5) { const view = svg.viewBox.baseVal, room = (view && view.height) || svg.getBoundingClientRect().height, foot = ((view && view.y) || 0) + room; found.push({ kind: "line", holder: svg, parts: [own], values: points.map((point) => foot - point[1]), room }); }
        continue;
      }
      // A bar in a drawing may sit in a group of its own with its label: then it is known by that label already.
      const holder = own.ownerSVGElement && own.parentElement.tagName === "g" && !words(own.parentElement) ? own.ownerSVGElement : own.parentElement, key = kindOf(own);
      if (!groups.has(holder)) groups.set(holder, new Map()); const kinds = groups.get(holder); if (!kinds.has(key)) kinds.set(key, []); kinds.get(key).push({ own, box });
    }
    for (const [holder, kinds] of groups) for (const all of kinds.values()) {
      if (all.length < 3) continue; if (all[0].own.ownerSVGElement && all[0].own.tagName !== "rect") continue;
      const box = (item) => item.box, up = near(all, (item) => box(item).bottom) && near(all, (item) => box(item).width) && !near(all, (item) => box(item).height), along = near(all, (item) => box(item).left) && near(all, (item) => box(item).height) && !near(all, (item) => box(item).width);
      if (up === along) continue;
      const parts = [...all].sort((a, b) => (up ? a.box.left - b.box.left : a.box.top - b.box.top)); if (parts.slice(1).some((item, index) => (up ? item.box.left - parts[index].box.left : item.box.top - parts[index].box.top) < 1)) continue;
      found.push({ kind: "bars", up, holder, parts: parts.map((item) => item.own), values: parts.map((item) => (up ? item.box.height : item.box.width)) });
    }
    // Called by the words over it, as far out as it is still the only chart there.
    for (const chart of found) {
      chart.name = ""; const over = (node) => Boolean(chart.holder.compareDocumentPosition(node) & 2) && !node.contains(chart.holder), line = (own) => (own.innerText || own.textContent).trim().split("\n")[0].replace(/\s+/g, " ").trim();
      for (let up = chart.holder.parentElement, level = 0; up && level < 5 && !chart.name; up = up.parentElement, level += 1) {
        if (found.some((other) => other.holder !== chart.holder && up.contains(other.holder))) break;
        const head = [...up.querySelectorAll("h1, h2, h3, h4, h5, h6, figcaption, caption, legend")].find((one) => over(one) && words(one)); if (head) { chart.name = line(head); break; }
        const walker = doc.createTreeWalker(up, 4); for (let node = walker.nextNode(); node; node = walker.nextNode()) if (node.textContent.trim() && over(node) && !/^(SCRIPT|STYLE)$/i.test(node.parentElement.tagName)) { chart.name = node.textContent.replace(/\s+/g, " ").trim(); break; }
        if (up === doc.body) break;
      }
    }
    return found;
  };
  // What is written by each bar: its name under it or before it, and the number over it, in it or past its end.
  // Only where every bar has a name of its own.
  const readBars = (chart) => {
    if (chart.kind !== "bars" || chart.read !== undefined) return chart.read; chart.read = null;
    const from = chart.holder.ownerSVGElement || chart.holder, area = from.tagName.toLowerCase() === "svg" ? from : from.parentElement, doc = from.ownerDocument, walker = doc.createTreeWalker(area, 4), texts = [];
    for (let node = walker.nextNode(); node; node = walker.nextNode()) { if (!node.textContent.trim() || /^(SCRIPT|STYLE)$/i.test(node.parentElement.tagName)) continue; const range = doc.createRange(); range.selectNodeContents(node); const box = range.getBoundingClientRect(); if (box.width) texts.push({ text: node.textContent.replace(/\s+/g, " ").trim(), x: box.left + box.width / 2, y: box.top + box.height / 2, tall: box.height }); }
    const boxes = chart.parts.map((part) => part.getBoundingClientRect()), step = boxes.length > 1 ? (chart.up ? boxes[1].left - boxes[0].left : boxes[1].top - boxes[0].top) : 0, nearest = (list, far) => list.map((one) => ({ one, far: far(one) })).filter(({ far: by }) => by >= 0).sort((p, q) => p.far - q.far)[0];
    const read = boxes.map((box) => {
      const mine = texts.filter((one) => (chart.up ? Math.abs(one.x - (box.left + box.width / 2)) : Math.abs(one.y - (box.top + box.height / 2))) < step / 2);
      const name = nearest(mine, (one) => (chart.up ? one.y - box.bottom : box.left - one.x)), number = nearest(mine.filter((one) => /^[^a-z]*[0-9][0-9.,]*[^a-z]{0,3}[a-z%]{0,3}$/i.test(one.text) && (!name || one !== name.one)), (one) => (chart.up ? Math.abs(box.top - one.y) : Math.abs(one.x - box.right)));
      return { name: name && name.far < name.one.tall * 2.5 + (chart.up ? 0 : 200) ? name.one.text : "", number: number && number.far < number.one.tall * 2.5 ? number.one.text : "" };
    });
    if (read.every((one) => one.name) && new Set(read.map((one) => one.name)).size === read.length) chart.read = read;
    return chart.read;
  };
  // Bars are judged against their own height, a line against the height it has to move in.
  const trendOf = ({ values, kind, room }) => {
    const n = values.length, middle = (n - 1) / 2, mean = values.reduce((sum, one) => sum + one, 0) / n, against = kind === "line" ? room * 0.55 : mean || 1, slope = values.reduce((sum, one, index) => sum + (index - middle) * (one - mean), 0) / values.reduce((sum, _, index) => sum + (index - middle) ** 2, 0), rise = (slope * (n - 1)) / against;
    const over = Math.sqrt(values.reduce((sum, one, index) => sum + (one - mean - slope * (index - middle)) ** 2, 0) / n) / against;
    return Math.abs(rise) < (kind === "line" ? 0.2 : 0.3) ? (over < 0.12 ? "level" : "mixed") : Math.abs(rise) < over * 2 ? "mixed" : rise > 0 ? "climbs" : "falls";
  };
  const NOW = { climbs: "Climbs now", falls: "Falls now", level: "Level now", mixed: "Goes up and down now" }, WAS = { climbs: "was climbing", falls: "was falling", level: "was level", mixed: "went up and down" };
  // `unmarked` where the numbers on the chart are not marked on the picture themselves.
  const sayChart = (was, now, unmarked) => {
    const [p, q] = [readBars(was), readBars(now)];
    if (p && q) {
      const came = q.filter((one) => !p.some((other) => other.name === one.name)), went = p.filter((one) => !q.some((other) => other.name === one.name)), both = q.map((one, index) => ({ now: one, was: p.find((other) => other.name === one.name), at: index })).filter((one) => one.was);
      const said = [...came.map((one) => one.name + " added" + (unmarked && one.number ? ", " + one.number : "")), ...went.map((one) => one.name + " removed")].map((property) => ({ property })), moved = both.filter((one) => one.now.number && one.was.number && one.now.number !== one.was.number);
      if (both.length > 1 && unmarked && (moved.length || said.length) && moved.length <= 4 && said.length <= 3) return [...moved.map((one) => ({ property: one.now.name, before: one.was.number, after: one.now.number })), ...said];
      if (both.length > 1 && said.length && said.length <= 3 && came.length !== q.length) return said;
    }
    const rows = [], [x, y] = [trendOf(was), trendOf(now)], bars = was.kind === "bars", size = (value) => Math.round(value) + "px";
    if (bars && was.values.length !== now.values.length) rows.push({ property: "Bars", before: String(was.values.length), after: String(now.values.length) });
    // Bars that lie down have an order of their own: they do not climb.
    if (x !== y && (!bars || now.up) && ![x, y].includes("mixed")) rows.push({ property: NOW[y] + ", " + WAS[x] });
    if (bars && was.values.length === now.values.length) {
      const n = now.values.length, more = now.values.filter((one, index) => one - was.values[index] > 1).length, less = now.values.filter((one, index) => was.values[index] - one > 1).length, [longer, shorter] = now.up ? ["taller", "shorter"] : ["longer", "shorter"];
      if (more === n) rows.push({ property: "Every bar is " + longer }); else if (less === n) rows.push({ property: "Every bar is " + shorter }); else if (more + less && !rows.some((row) => / now, /.test(row.property))) rows.push({ property: [more && more + (more === 1 ? " bar " : " bars ") + longer, less && less + (more ? " " : less === 1 ? " bar " : " bars ") + shorter].filter(Boolean).join(", ") });
      const [m, k] = [Math.max(...was.values), Math.max(...now.values)]; if (Math.abs(m - k) > 1) rows.push({ property: now.up ? "Tallest bar" : "Longest bar", before: size(m), after: size(k) });
    } else if (!bars) {
      const [a, b] = [was, now].map((one) => one.values[one.values.length - 1] / one.room); if (Math.abs(a - b) > 0.04) rows.push({ property: b > a ? "Ends higher" : "Ends lower" }); else if (!rows.length && was.values.some((one, index) => Math.abs(one - now.values[index]) > 1)) rows.push({ property: "Same ends, a different way between" });
    }
    if (p && q && p.length === q.length && rows.some((row) => /^(Tallest|Longest)/.test(row.property))) { const top = (chart, read) => read[chart.values.indexOf(Math.max(...chart.values))].name, [x1, y1] = [top(was, p), top(now, q)]; const row = rows.find((one) => /^(Tallest|Longest)/.test(one.property)); if (x1 !== y1) Object.assign(row, { property: row.property.split(" ")[0] + " is " + y1 + ", was " + x1, before: undefined, after: undefined }); }
    return rows;
  };
  const oneOf = (list) => { const all = [...new Set(list)]; return all.length === 1 ? all[0] : ""; };

  return Object.assign(function readDrawings(result, recorded) {
    const elements = { before: recorded.before.elements, after: recorded.after.elements }, docs = {}; for (const side of ["before", "after"]) { const one = [...elements[side].values()][0]; if (!one) return; docs[side] = one.ownerDocument; }
    const own = (change, side) => elements[side].get(change[side + "Id"]), said = new Set(), extra = [], charts = [];
    const plain = (note) => !note.written, take = (n) => said.add(n), note = (named, changes, rows) => extra.push({ kind: "changed", title: "Drawing", named, changes, rows });

    const seen = { before: chartsIn(docs.before), after: chartsIn(docs.after) }, pairs = [];
    for (const now of seen.after) { const like = (one) => one.kind === now.kind && one.up === now.up, same = seen.before.filter((one) => like(one) && one.name === now.name), twins = seen.after.filter((one) => like(one) && one.name === now.name); const was = same.length && same.length === twins.length ? same[twins.indexOf(now)] : seen.before.filter(like).length === 1 && seen.after.filter(like).length === 1 ? seen.before.find(like) : null; if (was) pairs.push({ was, now }); }
    const looks = pairs.map(({ was, now }) => { const by = (chart) => oneOf(chart.parts.map((part) => (chart.kind === "line" ? paint(part).stroke : paint(part).fill))), [x, y] = [by(was), by(now)]; return x && y && x !== y ? { property: was.kind === "bars" ? "Bars" : "Line", before: x, after: y, color: true } : null; });
    const all = pairs.length > 1 && looks.every((look) => look && look.before === looks[0].before && look.after === looks[0].after), inside = (chart, node) => node && (chart.parts.includes(node) || node === chart.holder || (chart.holder.contains(node) && !words(node) && chart.parts.some((part) => node.contains(part))));
    const about = pairs.map(({ was, now }) => result.changes.filter((change) => inside(now, own(change, "after")) || (!own(change, "after") && inside(was, own(change, "before")))));
    // What a chart is on is a thing of its own: only the parts of the chart are spoken for.
    pairs.forEach(({ was, now }, index) => {
      const mine = about[index].filter((change) => own(change, "after")).map((change) => change.n); if (!mine.length) return;
      const rows = [...(looks[index] && !all ? [looks[index]] : []), ...sayChart(was, now, about[index].some((change) => own(change, "after") === now.holder || (now.holder.ownerSVGElement && own(change, "after") === now.holder.ownerSVGElement)))]; about[index].forEach((change) => take(change.n));
      const named = now.name ? "“" + short(now.name) + "” " + (/\b(chart|graph)\b/i.test(now.name) ? "" : "chart") : "The chart"; if (rows.length) note(named.trim(), mine, rows);
      charts.push({ name: now.name, kind: now.kind, before: was.values.map(Math.round), after: now.values.map(Math.round), says: rows.map((row) => (row.before === undefined ? row.property : row.property + " " + row.before + " → " + row.after)) });
    });
    if (all) { const mine = about.flat().filter((change) => own(change, "after")).map((change) => change.n); if (mine.length) note(pairs.length === 2 ? "Both charts" : "All " + pairs.length + " charts", mine, [looks[0]]); }

    // ---- a line or a shape that went and one just like it that came: the same one, drawn another way
    const loose = (side, kind) => result.changes.filter((change) => change.kind === kind && !said.has(change.n) && own(change, side) && own(change, side).ownerSVGElement && !words(own(change, side)) && shapeWord(own(change, side)) && !own(change, side).children.length);
    const fresh = loose("after", "added"), look = (node) => shapeWord(node) + JSON.stringify(paint(node));
    for (const gone of loose("before", "removed")) {
      const was = own(gone, "before"), like = fresh.filter((change) => look(own(change, "after")) === look(was)); if (like.length !== 1 || loose("before", "removed").filter((one) => look(own(one, "before")) === look(was)).length !== 1) continue;
      const now = own(like[0], "after"); take(gone.n); take(like[0].n); note(nameShape(now), [like[0].n], [{ property: shapeWord(now) === "line" ? "Runs a different way" : "Drawn differently" }]);
    }

    // ---- a picture: its colours, and how many of its shapes are drawn differently
    const shapes = (svg) => [...svg.querySelectorAll("path, circle, ellipse, rect, line, polygon, polyline")].filter((one) => !one.closest("defs, clipPath, mask, symbol"));
    for (const one of result.notes) {
      if (!plain(one) || one.changes.length !== 1 || !one.rows.some((row) => /redrawn/i.test(row.property || "")) || said.has(one.changes[0])) continue;
      const change = result.changes.find((item) => item.n === one.changes[0]), [was, now] = [own(change, "before"), own(change, "after")]; if (!was || !now || now.tagName.toLowerCase() !== "svg") continue;
      const [a, b] = [shapes(was), shapes(now)]; if (!a.length || !b.length) continue; const rows = [];
      if (a.length !== b.length) {
        // With shapes that came or went they cannot be paired, but a colour that is gone and one that is new can.
        const all = (list) => { const count = new Map(); for (const node of list) for (const value of new Set(Object.values(paint(node)))) if (value) count.set(value, (count.get(value) || 0) + 1); return count; }, [p, q] = [all(a), all(b)], only = (one, other) => [...one].filter(([value]) => !other.has(value)).sort((x, y) => y[1] - x[1]).map(([value]) => value), [lost, came] = [only(p, q), only(q, p)];
        if (lost.length && lost.length === came.length && lost.length <= 2) lost.forEach((value, index) => rows.push({ property: lost.length === 1 ? "Colour" : "Colour " + (index + 1), before: value, after: came[index], color: true }));
        rows.push({ property: "Shapes", before: String(a.length), after: String(b.length) });
      }
      else {
        const colours = new Map(); let moved = 0; const form = (node) => node.tagName + [...node.attributes].filter(({ name }) => !/^(fill|stroke|style|class|id|opacity)$/.test(name)).map(({ name, value }) => name + value).join() + (node.closest("g") ? node.closest("g").getAttribute("transform") : "");
        a.forEach((node, index) => { const [x, y] = [paint(node), paint(b[index])]; for (const part of ["fill", "stroke"]) if (x[part] && y[part] && x[part] !== y[part]) { const key = x[part] + ">" + y[part]; colours.set(key, { before: x[part], after: y[part], count: ((colours.get(key) || {}).count || 0) + 1 }); } if (form(node) !== form(b[index])) moved += 1; });
        for (const { before, after, count } of [...colours.values()].sort((p, q) => q.count - p.count).slice(0, 3)) rows.push({ property: count === 1 ? "1 shape" : count === a.length ? "Every shape" : count + " shapes", before, after, color: true });
        if (moved) rows.push({ property: moved === a.length ? "Every shape drawn differently" : moved + (moved === 1 ? " shape" : " shapes") + " drawn differently" });
      }
      if (rows.length) one.rows = [...rows, ...one.rows.filter((row) => !/redrawn/i.test(row.property || ""))];
    }

    // ---- a line that is still there and runs another way: how tall it is now follows from that
    for (const one of result.notes) if (plain(one) && one.changes.length === 1 && one.rows.some((row) => /redrawn/i.test(row.property || ""))) {
      const change = result.changes.find((item) => item.n === one.changes[0]), now = own(change, "after"); if (now && now.ownerSVGElement && shapeWord(now)) one.rows = [{ property: shapeWord(now) === "line" ? "Runs a different way" : "Drawn differently" }, ...one.rows.filter((row) => !/redrawn|height|width|size/i.test(row.property || ""))];
    }

    // ---- a picture made of squares: how many changed colour, and from what to what
    const squares = (doc) => { const out = []; for (const holder of doc.body.querySelectorAll("*")) { const kids = [...holder.children]; if (kids.length < 16 || holder.ownerSVGElement || kids.some((kid) => kid.children.length || words(kid))) continue; const boxes = kids.map((kid) => kid.getBoundingClientRect()), across = new Set(boxes.map((box) => Math.round(box.left))).size, down = new Set(boxes.map((box) => Math.round(box.top))).size; if (across >= 3 && down >= 3 && across * down === kids.length) out.push({ holder, kids, across, down }); } return out; };
    const [grids, fresh_] = [squares(docs.before), squares(docs.after)];
    if (grids.length && grids.length === fresh_.length) grids.forEach((was, index) => {
      const now = fresh_[index]; if (was.across !== now.across || was.down !== now.down) return; const mine = result.changes.filter((change) => (own(change, "after") ? now.kids.includes(own(change, "after")) : was.kids.includes(own(change, "before")))), at = mine.filter((change) => own(change, "after")); if (!at.length) return;
      const pairs = new Map(); let count = 0; was.kids.forEach((kid, place) => { const [x, y] = [paint(kid).fill, paint(now.kids[place]).fill]; if (x === y) return; count += 1; const key = x + ">" + y; pairs.set(key, { before: x || "transparent", after: y || "transparent", count: ((pairs.get(key) || {}).count || 0) + 1 }); }); if (!count) return;
      for (const change of mine) take(change.n); const say = (n) => n + (n === 1 ? " square" : " squares");
      note("The " + was.across + " by " + was.down + " grid", at.map((change) => change.n), pairs.size <= 4 ? [...pairs.values()].sort((p, q) => q.count - p.count).map(({ before, after, count: n }) => ({ property: say(n), before, after, color: true })) : [{ property: say(count) + " changed colour" }]);
    });

    // ---- a piece that went from one square of a board to another
    const square = (node) => { for (let cell = node; cell && cell.parentElement && cell !== cell.ownerDocument.body; cell = cell.parentElement) { const kin = [...cell.parentElement.children]; if (kin.length < 9) continue; const boxes = kin.map((one) => one.getBoundingClientRect()), across = [...new Set(boxes.map((box) => Math.round(box.left)))].sort((p, q) => p - q), down = [...new Set(boxes.map((box) => Math.round(box.top)))].sort((p, q) => p - q); if (across.length < 3 || down.length < 3 || across.length * down.length !== kin.length || Math.max(...boxes.map((box) => box.width)) - Math.min(...boxes.map((box) => box.width)) > 2) return null; const box = cell.getBoundingClientRect(); return [down.indexOf(Math.round(box.top)) + 1, across.indexOf(Math.round(box.left)) + 1]; } return null; };
    const went = result.notes.filter((one) => plain(one) && one.rows.length && one.rows.every((row) => /^Moved/.test(row.property || ""))).flatMap((one) => one.changes).map((n) => result.changes.find((change) => change.n === n)).map((change) => ({ change, from: own(change, "before") && square(own(change, "before")), to: own(change, "after") && square(own(change, "after")) })).filter(({ from, to }) => from && to && String(from) !== String(to));
    if (went.length && went.length <= 6) for (const { change, from, to } of went) { const it = own(change, "after"), says = "“" + short(words(it)) + "”", twin = went.some((one) => one.change !== change && words(own(one.change, "after")) === words(it)), tint = colourWord(viewOf(it).getComputedStyle(it).color); take(change.n); note(twin ? tint[0].toUpperCase() + tint.slice(1) + " " + says : says, [change.n], [{ property: from[0] === to[0] ? "Row " + to[0] + ", from column " + from[1] + " to " + to[1] : from[1] === to[1] ? "Column " + to[1] + ", from row " + from[0] + " to " + to[0] : "From row " + from[0] + ", column " + from[1] + " to row " + to[0] + ", column " + to[1] }]); }

    if (charts.length) result.charts = charts;
    if (!said.size) return;
    result.notes = [...result.notes.flatMap((one) => { if (!plain(one)) return [one]; const left = one.changes.filter((n) => !said.has(n)); return left.length === one.changes.length ? [one] : left.length ? [{ ...one, changes: left }] : []; }), ...extra];
  }, { nameShape });
  })();
