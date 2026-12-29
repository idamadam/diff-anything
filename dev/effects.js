  // What a change did to the things around it. Read off the two renderings and never typed by anyone: words that
  // wrap or are cut short, a thing pushed to a line of its own, fewer rows in view, words that got hard to read.
  // Each one is a fact in the same shape as a measured change: a name, rows of old and new, and what it is about.
  const { effects, pairUp, secondLook } = (() => {
  const VISIBLE = (node) => { const box = node.getBoundingClientRect(); return box.width > 0.5 && box.height > 0.5 && node.ownerDocument.defaultView.getComputedStyle(node).visibility !== "hidden"; };
  const ownText = (node) => [...node.childNodes].some((child) => child.nodeType === 3 && child.textContent.trim());
  // How one of them looks: read off the element, and for its lettering off what holds the words, so that a value
  // nobody can see (a weight its own label overrides) is not counted.
  const differ = (was, now) => {
    const look = (node) => {
      const view = node.ownerDocument.defaultView, style = view.getComputedStyle(node), out = {};
      const letters = [node, ...node.querySelectorAll("*")].find((one) => ownText(one) || /^(INPUT|SELECT|TEXTAREA)$/.test(one.tagName)), type = letters && view.getComputedStyle(letters), four = (name, end = "") => { const [t, r, b, l] = ["Top", "Right", "Bottom", "Left"].map((side) => style[name + side + end]); return t === b && r === l ? (t === r ? t : t + " " + r) : [t, r, b, l].join(" "); };
      const clear = (colour) => /^transparent$|, 0\)$/.test(colour);
      out["Background"] = style.backgroundImage !== "none" ? style.backgroundImage : clear(style.backgroundColor) ? "none" : style.backgroundColor;
      if (type) Object.assign(out, { "Text colour": type.color, "Font size": type.fontSize, "Weight": type.fontWeight, "Typeface": type.fontFamily.split(",")[0].replace(/["']/g, ""), "Letter spacing": type.letterSpacing, "Case": type.textTransform });
      const line = four("border", "Width"); out["Border"] = /[1-9]/.test(line) ? line : "none"; out["Border colour"] = /[1-9]/.test(line) && !clear(style.borderTopColor) ? style.borderTopColor : "none";
      out["Radius"] = style.borderTopLeftRadius === style.borderBottomRightRadius ? style.borderTopLeftRadius : [style.borderTopLeftRadius, style.borderTopRightRadius, style.borderBottomRightRadius, style.borderBottomLeftRadius].join(" ");
      out["Padding"] = four("padding"); out["Shadow"] = style.boxShadow; out["Gap"] = /flex|grid/.test(style.display) ? style.gap : "none"; out["Opacity"] = style.opacity; out["Minimum height"] = style.minHeight;
      return out;
    };
    const [x, y] = [look(was), look(now)], bare = (value) => String(value).replace(/([0-9])px\b/g, "$1");
    const found = Object.keys({ ...x, ...y }).filter((key) => (x[key] || "none") !== (y[key] || "none")).map((key) => ({ property: key, before: bare(x[key] || "none"), after: bare(y[key] || "none"), ...(/colour|Background/.test(key) ? { color: true } : {}) }));
    // Lettering that changed colour where a border drawn in the same colour did is one change.
    return found.filter((item) => item.property !== "Border colour" || !found.some((other) => other.property === "Background" && other.before === item.before && other.after === item.after));
  };
  const words = (node) => { const text = String(node.innerText || node.value || node.getAttribute("aria-label") || "").trim().split("\n")[0].replace(/\s+/g, " "); return text.length > 30 ? text.slice(0, 27).replace(/[\ud800-\udbff]$/, "").trim() + "…" : text; };
  const linesOf = (node) => { const range = node.ownerDocument.createRange(); range.selectNodeContents(node); const tops = []; for (const box of range.getClientRects()) if (box.width > 0 && !tops.some((top) => Math.abs(top - box.top) < box.height * 0.6)) tops.push(box.top); return tops.length; };
  const level = (one, two) => { const [a, b] = [one.getBoundingClientRect(), two.getBoundingClientRect()]; return b.top < a.bottom - 2 && a.top < b.bottom - 2; };
  const meet = (one, two) => { const [a, b] = [one.getBoundingClientRect(), two.getBoundingClientRect()]; return Math.min(a.right, b.right) - Math.max(a.left, b.left) > 2 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 2; };
  const numbers = (value) => (String(value).match(/[0-9.]+/g) || []).map(Number);
  const lit = (colour) => { const [r, g, b] = colour.map((part) => { const value = part / 255; return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const reads = (node) => {
    const view = node.ownerDocument.defaultView, ink = numbers(view.getComputedStyle(node).color);
    if (ink.length < 3 || ink[3] < 0.95) return null;
    for (let at = node; at; at = at.parentElement) {
      const style = view.getComputedStyle(at); if (style.backgroundImage !== "none" || Number(style.opacity) < 0.95) return null;
      const ground = numbers(style.backgroundColor); if (ground.length < 3 || ground[3] === 0) continue; if (ground[3] < 0.95) return null;
      const [x, y] = [lit(ink.slice(0, 3)), lit(ground.slice(0, 3))]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
    }
    // Nothing behind it has a colour: it is on the white of the page.
    const x = lit(ink.slice(0, 3)); return 1.05 / (x + 0.05);
  };
  // What a thing paints itself (its fill and its edges) against what is behind it: { shows, own }. Null wherever that
  // cannot be told for certain: a picture or a gradient, something see-through, a neighbour that lies over or under it.
  const rgb = (colour) => { const parts = numbers(colour); return parts.length < 3 || /^color|^okl|^la[bc]|^lch/.test(colour) ? null : parts.length < 4 ? [...parts, 1] : parts; };
  const apart = (one, two) => Math.max(...[0, 1, 2].map((at) => Math.abs(one[at] - two[at])));
  const paintOf = (node) => {
    const view = node.ownerDocument.defaultView, look = (at) => view.getComputedStyle(at), style = look(node), box = node.getBoundingClientRect();
    if (style.backgroundImage !== "none" || style.boxShadow !== "none" || (style.outlineStyle !== "none" && parseFloat(style.outlineWidth) > 0) || (style.filter || "none") !== "none" || (style.backdropFilter || "none") !== "none") return null;
    const fill = rgb(style.backgroundColor), edges = ["Top", "Right", "Bottom", "Left"].filter((side) => parseFloat(style["border" + side + "Width"]) > 0 && !/none|hidden/.test(style["border" + side + "Style"])).map((side) => rgb(style["border" + side + "Color"]));
    if (!fill || edges.some((edge) => !edge)) return null;
    const own = [...(fill[3] ? [fill] : []), ...edges.filter((edge) => edge[3])]; if (!own.length) return { shows: null, own };
    // What is behind it is the nearest filled thing round it that reaches further than it does.
    let ground = [255, 255, 255, 1];
    for (let at = node; at; at = at.parentElement) {
      const seen = look(at); if (Number(seen.opacity) < 0.95 || (seen.mixBlendMode || "normal") !== "normal" || (seen.transform || "none") !== "none") return null; if (at === node) continue;
      const wide = at.getBoundingClientRect(), root = at === node.ownerDocument.body || at === node.ownerDocument.documentElement;
      if (seen.backgroundImage !== "none") return null; const colour = rgb(seen.backgroundColor); if (!colour) return null; if (!colour[3]) continue; if (colour[3] < 0.95) return null;
      if (!root && wide.left > box.left - 1 && wide.right < box.right + 1 && wide.top > box.top - 1 && wide.bottom < box.bottom + 1) return null;
      ground = colour; break;
    }
    const on = (colour) => [0, 1, 2].map((at) => colour[at] * colour[3] + ground[at] * (1 - colour[3])), far = Math.max(...own.map((colour) => apart(on(colour), ground)));
    return { shows: far, own, ground: ground.slice(0, 3), colour: on(own.reduce((most, one) => (apart(on(one), ground) > apart(on(most), ground) ? one : most))) };
  };
  // Whether something else is painted where it is: over it, or between it and what it sits in.
  const amid = (node) => {
    const box = node.getBoundingClientRect(), view = node.ownerDocument.defaultView;
    for (let at = node; at.parentElement; at = at.parentElement) for (const beside of at.parentElement.children) {
      if (beside === at || beside.id === "critter-change-islands" || /^(STYLE|SCRIPT)$/.test(beside.tagName) || !meet(node, beside)) continue;
      if ([beside, ...beside.querySelectorAll("*")].some((one) => { if (!VISIBLE(one) || !meet(node, one)) return false; const style = view.getComputedStyle(one); return style.backgroundImage !== "none" || !/^transparent$|, 0\)$/.test(style.backgroundColor) || one.ownerSVGElement || /^(IMG|SVG|CANVAS|VIDEO)$/i.test(one.tagName); })) return true;
    }
    // Nor is it seen where something inside it fills it from edge to edge.
    return [...node.querySelectorAll("*")].some((one) => { const own = one.getBoundingClientRect(), style = view.getComputedStyle(one); return own.left < box.left + 1 && own.right > box.right - 1 && own.top < box.top + 1 && own.bottom > box.bottom - 1 && (style.backgroundImage !== "none" || !/^transparent$|, 0\)$/.test(style.backgroundColor) || /^(IMG|SVG|CANVAS|VIDEO)$/i.test(one.tagName)); });
  };
  // Whether anything in it still shows: words, a picture, a field, or something with a colour of its own.
  const holds = (node, ground) => ownText(node) || [...node.querySelectorAll("*")].some((one) => VISIBLE(one) && (ownText(one) || /^(IMG|SVG|CANVAS|VIDEO|INPUT|SELECT|TEXTAREA)$/i.test(one.tagName) || (() => { const paint = paintOf(one); return !paint || paint.shows > 3; })()));
  // What to call a thing with no words of its own: its shape, and the words it is beside.
  const shapeOf = (node) => { const { width, height } = node.getBoundingClientRect(), [long, thin] = [Math.max(width, height), Math.min(width, height)]; return thin <= 2.5 ? "line" : long <= 20 ? "dot" : thin <= 28 && long / thin > 5 ? "bar" : "box"; };
  const besideOf = (node) => { const words = (one) => { const line = String(one.innerText || "").split("\n").map((part) => part.trim().replace(/\s+/g, " ")).find((part) => /\p{L}/u.test(part)) || ""; return line.length > 30 ? line.slice(0, 27).replace(/[\ud800-\udbff]$/, "").trim() + "…" : line; }; if (words(node)) return words(node); for (let at = node.parentElement; at && at !== node.ownerDocument.body; at = at.parentElement) if (words(at)) return words(at); return ""; };
  // A box a person can see the edges of: a fill of its own, an edge all round, a shadow.
  const edged = (node) => {
    const style = node.ownerDocument.defaultView.getComputedStyle(node); if (style.boxShadow !== "none" && !/inset/.test(style.boxShadow)) return true;
    const paint = paintOf(node); if (!paint || paint.shows === null || paint.shows <= 3) return false;
    if (["Top", "Right", "Bottom", "Left"].every((side) => parseFloat(style["border" + side + "Width"]) > 0 && !/none|hidden/.test(style["border" + side + "Style"]) && !/^transparent$|, 0\)$/.test(style["border" + side + "Color"]))) return true;
    const fill = rgb(style.backgroundColor); return fill && fill[3] > 0.95 && apart(fill, paint.ground) > 3;
  };
  // Where the thing itself shows: its own box if that can be seen, else its words. A line of words is a little shorter
  // than the room its letters are given.
  const extent = (node, letters = false) => {
    if (!letters && (edged(node) || /^(IMG|SVG|CANVAS|VIDEO|INPUT|SELECT|TEXTAREA|BUTTON)$/i.test(node.tagName))) return node.getBoundingClientRect(); if (!ownText(node)) return null;
    const lines = [...node.childNodes].filter((child) => child.nodeType === 3 && child.textContent.trim()).flatMap((child) => { const range = node.ownerDocument.createRange(); range.selectNodeContents(child); return [...range.getClientRects()].filter((one) => one.width > 0); }); if (!lines.length) return null;
    return { left: Math.min(...lines.map((one) => one.left)), right: Math.max(...lines.map((one) => one.right)), top: Math.min(...lines.map((one) => one.top + one.height * 0.2)), bottom: Math.max(...lines.map((one) => one.bottom - one.height * 0.2)) };
  };
  // The box it is laid out in, or null where it is placed by hand, hangs out on purpose, or is clipped on the way.
  const boxRound = (node) => {
    const view = node.ownerDocument.defaultView, body = node.ownerDocument.body;
    for (let at = node; at && at !== body && at !== node.ownerDocument.documentElement; at = at.parentElement) {
      const style = view.getComputedStyle(at); if (at !== node && edged(at)) return /visible/.test(style.overflowX) && /visible/.test(style.overflowY) ? at : null;
      if (/absolute|fixed|sticky/.test(style.position) || style.transform !== "none" || Number(style.opacity) < 0.1 || (at !== node && !(/visible/.test(style.overflowX) && /visible/.test(style.overflowY))) || ["Top", "Right", "Bottom", "Left"].some((side) => parseFloat(style["margin" + side]) < 0)) return null;
      if (style.position === "relative" && ["top", "right", "bottom", "left"].some((side) => parseFloat(style[side]))) return null;
    }
    return null;
  };
  const past = (box, round) => { const out = round.getBoundingClientRect(); return { right: box.right - out.right, left: out.left - box.left, bottom: box.bottom - out.bottom, top: out.top - box.top }; };
  const RANK = { sideways: 1, cut: 1, covers: 1, outside: 1.3, unseen: 1.4, faint: 1.5, wraps: 2, fewer: 2.2, drops: 2.4, kept: 2.6, uneven: 2.8, lines: 4, rows: 5, taller: 6 };
  // Which element is which on the two sides. A change of style leaves the markup alone, and then things pair up by
  // their place in it. Else the engine matches them.
  const pairUp = (pair) => {
    if (pair.pairs) return pair.pairs;
    const sides = ["before", "after"].map((side) => pair.frames[side].contentWindow), found = [], ours = "#critter-change-islands, #critter-change-islands *, style";
    const all = sides.map((view) => [...view.document.body.querySelectorAll("*")].filter((node) => !node.matches(ours)));
    if (all[0].length === all[1].length && all[0].every((node, index) => node.tagName === all[1][index].tagName && !((node.textContent || "") !== (all[1][index].textContent || "") && !node.children.length))) all[0].forEach((node, index) => found.push([node, all[1][index]]));
    else for (const [from, to] of DiffAnything.engine.matchRecords(pair.recorded.before.records, pair.recorded.after.records).pairs) { const [was, now] = [pair.recorded.before.elements.get(from), pair.recorded.after.elements.get(to)]; if (was && now && now !== sides[1].document.body) found.push([was, now]); }
    return (pair.pairs = found);
  };
  // `component` is a selector for the thing that was changed on purpose, `changedSomewhere` whether any of them was.
  function effects(pair, component, changedSomewhere, uneven = Boolean(component)) {
    const pairs = pairUp(pair), was_of = new Map(pairs.map(([was, now]) => [now, was])), wide = pair.frames.after.offsetWidth, noun = component && /(^|[ .-])(btn|button)/i.test(component) ? "button" : "";
    const found = new Map(), add = (kind, now, more = {}) => { if (!found.has(kind)) found.set(kind, []); found.get(kind).push({ now, was: was_of.get(now), ...more }); };
    const doc = pair.frames.after.contentWindow.document, old = pair.frames.before.contentWindow.document;
    const parts = new Set(component ? doc.querySelectorAll(component) : pair.changes.filter((item) => !item.consequence && item.details.some((detail) => !/^(Text|Line height|Size|Moved|Position)$/.test(detail.property))).map((item) => pair.recorded.after.elements.get(item.afterId)).filter((node) => node && !node.querySelector("p, h1, h2, h3, li, button"))), inPart = (node) => { for (let at = node; at; at = at.parentElement) if (parts.has(at)) return at; return null; };
    if (doc.documentElement.scrollWidth > wide + 1 && !/hidden|clip/.test(doc.defaultView.getComputedStyle(doc.body).overflowX) && old.documentElement.scrollWidth <= wide + 1) {
      // The one that reaches furthest out is the one to point at.
      const out = [...doc.body.querySelectorAll("*")].filter(VISIBLE).reduce((most, node) => (!most || node.getBoundingClientRect().right > most.getBoundingClientRect().right + 0.5 ? node : most), null);
      add("sideways", out, { m: wide, n: doc.documentElement.scrollWidth });
    }
    for (const [was, now] of pairs) {
      if (!VISIBLE(now) || !VISIBLE(was) || now.ownerSVGElement) continue;
      const part = inPart(now), style = doc.defaultView.getComputedStyle(now);
      const clipped = (node, seen) => (seen.overflowX !== "visible" && node.scrollWidth > node.clientWidth + 1) || (/hidden|clip/.test(seen.overflowY) && ownText(node) && node.scrollHeight > node.clientHeight + 2);
      // Words that only spread into the padding are all still there: they are cut when they pass the edge itself,
      // or the padding where they end in dots.
      const lost = (node) => { const range = doc.createRange(); range.selectNodeContents(node); const lines = [...range.getClientRects()].filter((one) => one.width > 0); if (!lines.length) return true; const box = node.getBoundingClientRect(), left = box.left + node.clientLeft, top = box.top + node.clientTop, dots = style.textOverflow !== "clip" && !/flex|grid/.test(style.display) ? parseFloat(style.paddingRight) || 0 : 0; return lines.some((one) => one.left < left - 1 || one.right > left + node.clientWidth - dots + 1 || one.bottom > top + node.clientHeight + 2 || one.top < top - 2); };
      if ((ownText(now) || parts.has(now)) && clipped(now, style) && lost(now) && !clipped(was, old.defaultView.getComputedStyle(was)) && words(now)) { add("cut", now, { name: words(now), by: Math.max(now.scrollWidth - now.clientWidth, now.scrollHeight - now.clientHeight) }); continue; }
      if (ownText(now)) {
        const [m, n] = [linesOf(was), linesOf(now)];
        if (n > m) add(part ? "wraps" : "lines", part || now, { name: words(part || now), m, n });
        if (part) { const [x, y] = [reads(was), reads(now)], need = parseFloat(style.fontSize) >= 24 || (parseFloat(style.fontSize) >= 18.6 && Number(style.fontWeight) >= 700) ? 3 : 4.5; if (x && y && x >= need && y < need) add("faint", part, { name: words(part), from: x, to: y }); }
      }
      const [next, after] = [was.nextElementSibling, now.nextElementSibling];
      if (next && after && was_of.get(after) === next && VISIBLE(after) && VISIBLE(next) && level(was, next) && !level(now, after) && after.getBoundingClientRect().top >= now.getBoundingClientRect().bottom - 2) add("drops", after, { name: words(after), by: words(now) });
    }
    // A thing that showed and now has the colour of what is behind it. Its own colour may not have changed at all.
    for (const [was, now] of pairs) {
      if (now.ownerSVGElement || /^(BODY|HTML|IMG|SVG|CANVAS|VIDEO|INPUT|SELECT|TEXTAREA|IFRAME)$/i.test(now.tagName) || !VISIBLE(now) || !VISIBLE(was)) continue;
      const after = paintOf(now); if (!after || after.shows === null || after.shows > 3) continue;
      const before = paintOf(was); if (!before || before.shows === null || before.shows < 8 || amid(was) || amid(now)) continue;
      const full = holds(now); if (full && String(before.own) !== String(after.own)) continue;
      add("unseen", now, { name: besideOf(now), shape: shapeOf(now), full });
    }
    // The ones with nothing left to see come first: they are what it is called by, and where it points.
    if (found.has("unseen")) found.get("unseen").sort((a, b) => a.full - b.full);
    // A thing that was inside its box and now reaches past an edge of it. The outermost one says it for what it holds.
    for (const [was, now] of pairs) {
      if (now.ownerSVGElement || !VISIBLE(now) || !VISIBLE(was) || (found.get("outside") || []).some((item) => item.now.contains(now))) continue;
      // Its words against its own box, then it against the box it sits in.
      const seen = doc.defaultView.getComputedStyle(now), own = ownText(now) && /visible/.test(seen.overflowX) && /visible/.test(seen.overflowY) && edged(now) && [extent(was, true), was, extent(now, true), now];
      const round = extent(now) && boxRound(now), old = round && was_of.get(round), around = old && old.contains(was) && [extent(was), old, extent(now), round];
      for (const [first, out, box, holder] of [own, around].filter(Boolean)) {
        if (!first || !box) continue; const [then, here] = [past(first, out), past(box, holder)], side = Object.keys(here).filter((name) => here[name] >= 3 && then[name] <= 1).sort((a, b) => here[b] - here[a])[0];
        if (side) { add("outside", now, { name: words(now), side, by: Math.round(here[side]) }); break; }
      }
    }
    // The component over something it did not touch before.
    const leaves = pairs.filter(([was, now]) => ownText(now) && VISIBLE(now) && VISIBLE(was));
    for (const part of parts) { const was = was_of.get(part); if (!was || !VISIBLE(part) || !VISIBLE(was)) continue; for (const [oldLeaf, leaf] of leaves) if (!part.contains(leaf) && !leaf.contains(part) && meet(part, leaf) && !meet(was, oldLeaf)) { add("covers", part, { name: words(part), other: words(leaf) }); break; } }
    // A box beside it, a field say, that was as tall as it and no longer is.
    const boxed = (node) => { const style = node.ownerDocument.defaultView.getComputedStyle(node); return parseFloat(style.borderTopWidth) > 0 && parseFloat(style.borderBottomWidth) > 0; }, tall = (node) => node.getBoundingClientRect().height;
    for (const part of uneven ? parts : []) { const was = was_of.get(part); if (!was || !VISIBLE(part) || !VISIBLE(was)) continue; for (const beside of part.parentElement.children) { const old = was_of.get(beside); if (parts.has(beside) || !old || old.parentElement !== was.parentElement || !VISIBLE(beside) || !VISIBLE(old) || !boxed(beside) || !level(was, old) || !level(part, beside) || Math.abs(tall(was) - tall(old)) > 0.6) continue; const by = Math.round(tall(part) - tall(beside)); if (Math.abs(by) >= 2) add("uneven", beside, { name: words(beside), by }); } }
    // Alike things in a row that grew, and how many of them still show.
    const done = new Map();
    for (const [was, now] of pairs) {
      const holder = now.parentElement, kind = now.tagName + "|" + now.className; if (!holder || (done.get(holder) || new Set()).has(kind)) continue; done.set(holder, (done.get(holder) || new Set()).add(kind));
      const kin = [...holder.children].filter((child) => child.tagName === now.tagName && child.className === now.className && was_of.get(child) && VISIBLE(child)); if (kin.length < 3) continue;
      const height = (node) => Math.round(node.getBoundingClientRect().height), [m, n] = [height(was_of.get(kin[0])), height(kin[0])];
      if (n <= m || level(kin[0], kin[1])) continue;
      const clip = (node) => { for (let at = node.parentElement; at; at = at.parentElement) if (/hidden|clip|auto|scroll/.test(at.ownerDocument.defaultView.getComputedStyle(at).overflowY)) return at.getBoundingClientRect().bottom + 1; return Infinity; };
      const shown = (list) => { const floor = clip(list[0]); return list.filter((node) => node.getBoundingClientRect().bottom <= floor).length; };
      const [x, y] = [shown(kin.map((node) => was_of.get(node))), shown(kin)];
      if (y < x) add("fewer", kin[0], { m, n, x, y }); else add("rows", kin[0], { m, n });
    }
    if (component && changedSomewhere) for (const now of parts) { const was = was_of.get(now); if (was && VISIBLE(now) && !differ(was, now).length && Math.abs(was.getBoundingClientRect().height - now.getBoundingClientRect().height) < 1) add("kept", now, { name: words(now) || "One" }); }
    const one = (item) => (item.name ? (item.now && parts.has(item.now) ? item.name + (noun ? " " + noun : "") : "“" + item.name + "”") : "");
    const called = (list) => { const names = [...new Set(list.map(one))]; return names[0] + (names.length > 1 ? " and " + (names.length - 1) + " more" : ""); };
    const things = (list) => { const alike = list.every((item) => item.shape === list[0].shape) ? list[0].shape : "box", many = list.length > 1 ? (alike === "box" ? "boxes" : alike + "s") : alike, names = [...new Set(list.map((item) => item.name).filter(Boolean))]; return names.length > 2 ? names.slice(0, 2).join(", ") + " and " + (list.length - 2) + " more " + many : names.length ? names.join(" and ") + " " + many : list.length > 1 ? list.length + " " + many : "One " + alike; };
    const unseen = (list) => { const whole = list.filter((item) => !item.full), some = list.filter((item) => item.full); return [things(whole.length ? whole : some), [row(whole.length ? "Visible" : "Background visible", "yes", "no"), ...(whole.length && some.length ? [row("Background visible", some.length + " more", "none of them")] : [])]]; };
    const row = (property, before, after) => ({ property, before: String(before), after: String(after) }), only = (property) => ({ property });
    const callout = {
      sideways: (list) => ["Whole page", [row("Width", list[0].m, list[0].n)]], cut: (list) => [called(list), [row("Words", "all shown", "cut short")]],
      covers: (list) => [called(list), [row("Covers", "nothing", "“" + list[0].other + "”")]], faint: (list) => [called(list), [row("Contrast", list[0].from.toFixed(1), list[0].to.toFixed(1))]],
      outside: (list) => [called(list), [row("Past the " + list[0].side + " edge of its box", 0, list[0].by)]], unseen,
      wraps: (list) => [called(list), [row("Lines", list[0].m, list[0].n)]], drops: (list) => [called(list), [row("Sits", "beside", "under"), ]],
      fewer: (list) => ["Each row", [row("Height", list[0].m, list[0].n), row("Rows in view", list[0].x, list[0].y)]], kept: (list) => [called(list), [only("Same as before")]],
      uneven: (list) => [called(list), [row("Height", "same as the " + (noun || "one beside it"), Math.abs(list[0].by) + (list[0].by > 0 ? " shorter" : " taller"))]],
      lines: (list) => [called(list), [row("Lines", list[0].m, list[0].n)]], rows: (list) => ["Each row", [row("Height", list[0].m, list[0].n)]], taller: (list) => ["Whole page", [row("Height", list[0].m, list[0].n)]],
    };
    return [...found].map(([kind, list]) => ({ kind, needsALook: RANK[kind] <= 3, rank: RANK[kind], name: callout[kind](list)[0], rows: callout[kind](list)[1], ...(kind === "cut" ? { by: Math.max(...list.map((item) => item.by)) } : {}), about: list.filter((item) => item.now && !(kind === "unseen" && item.full && !list[0].full)).map(({ was, now }) => ({ was, now })) })).sort((a, b) => a.rank - b.rank);
  }
  // A changed word that is a fact (a number, a time, a price, a not), and words that fell under what can be read.
  const FACT = /[0-9$€£¥%]|^(am|pm|a\.m\.|p\.m\.|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|half|double|twice|once|not|no|never|only|free|must|may|cannot|can.t|won.t|don.t|before|after|until|monday|tuesday|wednesday|thursday|friday|saturday|sunday|january|february|march|april|may|june|july|august|september|october|november|december)$/i;
  function secondLook(pair) {
    const out = [];
    for (const change of pair.changes) {
      if (change.consequence) continue; const [was, now] = [pair.recorded.before.elements.get(change.beforeId), pair.recorded.after.elements.get(change.afterId)]; if (!was || !now || !was.isConnected || !now.isConnected) continue;
      if (change.words && [...change.words.removed, ...change.words.added].some((run) => run.split(/\s+/).some((word) => FACT.test(word.replace(/^[(“"']+|[.,;:!?)”"']+$/g, ""))))) out.push({ n: change.n, what: words(now), why: "A fact changed in the words", from: change.words.removed.join(", "), to: change.words.added.join(", ") });
      for (const node of [now, ...now.querySelectorAll("*")].filter(ownText)) { const twin = node === now ? was : null; if (!twin) continue; const [x, y] = [reads(twin), reads(node)], style = node.ownerDocument.defaultView.getComputedStyle(node), need = parseFloat(style.fontSize) >= 24 || (parseFloat(style.fontSize) >= 18.6 && Number(style.fontWeight) >= 700) ? 3 : 4.5; if (x && y && y < need && y < x - 0.05) out.push({ n: change.n, what: words(node), why: "Harder to read: needs " + need + " to 1 against what is behind it", from: x.toFixed(1), to: y.toFixed(1) }); }
    }
    return out;
  }
  return { effects, pairUp, secondLook };
  })();
