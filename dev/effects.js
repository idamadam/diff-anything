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
  const words = (node) => { const text = String(node.innerText || node.value || node.getAttribute("aria-label") || "").trim().split("\n")[0].replace(/\s+/g, " "); return text.length > 30 ? text.slice(0, 27).trim() + "…" : text; };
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
  const RANK = { sideways: 1, cut: 1, covers: 1, faint: 1.5, wraps: 2, fewer: 2.2, drops: 2.4, kept: 2.6, uneven: 2.8, lines: 4, rows: 5, taller: 6 };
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
    const row = (property, before, after) => ({ property, before: String(before), after: String(after) }), only = (property) => ({ property });
    const callout = {
      sideways: (list) => ["Whole page", [row("Width", list[0].m, list[0].n)]], cut: (list) => [called(list), [row("Words", "all shown", "cut short")]],
      covers: (list) => [called(list), [row("Covers", "nothing", "“" + list[0].other + "”")]], faint: (list) => [called(list), [row("Contrast", list[0].from.toFixed(1), list[0].to.toFixed(1))]],
      wraps: (list) => [called(list), [row("Lines", list[0].m, list[0].n)]], drops: (list) => [called(list), [row("Sits", "beside", "under"), ]],
      fewer: (list) => ["Each row", [row("Height", list[0].m, list[0].n), row("Rows in view", list[0].x, list[0].y)]], kept: (list) => [called(list), [only("Same as before")]],
      uneven: (list) => [called(list), [row("Height", "same as the " + (noun || "one beside it"), Math.abs(list[0].by) + (list[0].by > 0 ? " shorter" : " taller"))]],
      lines: (list) => [called(list), [row("Lines", list[0].m, list[0].n)]], rows: (list) => ["Each row", [row("Height", list[0].m, list[0].n)]], taller: (list) => ["Whole page", [row("Height", list[0].m, list[0].n)]],
    };
    return [...found].map(([kind, list]) => ({ kind, needsALook: RANK[kind] <= 3, rank: RANK[kind], name: callout[kind](list)[0], rows: callout[kind](list)[1], ...(kind === "cut" ? { by: Math.max(...list.map((item) => item.by)) } : {}), about: list.filter((item) => item.now).map(({ was, now }) => ({ was, now })) })).sort((a, b) => a.rank - b.rank);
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
