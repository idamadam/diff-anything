// Reads today's version and an idea as they are laid out: the words that are on them, which of today's an idea no longer
// has, and the thing that somebody's words point at. Runs in each page by itself.
globalThis.Ideas = (() => {
  const LEFT_OUT = /^(script|style|title|template|noscript|head)$/i, PRESS = "a, button, input, select, textarea, summary, [role=button], [role=tab], [role=link], [onclick]";
  const clean = (text) => String(text ?? "").replace(/\s+/g, " ").trim();
  const key = (text) => clean(text).toLowerCase().replace(/[‘’]/g, "'").replace(/[“”]/g, '"').replace(/[‐‑–—−]/g, "-");
  const bare = (text) => key(text).replace(/^[\s.,:;·•|]+|[\s.,:;·•|]+$/g, "");
  const seen = new Map(), shown = (node) => {
    if (!node || node.nodeType !== 1) return true; if (seen.has(node)) return seen.get(node);
    const own = !LEFT_OUT.test(node.localName) && getComputedStyle(node).display !== "none" && shown(node.parentElement); seen.set(node, own); return own;
  };
  const visible = (node) => shown(node) && getComputedStyle(node).visibility !== "hidden";
  const all = [document.body, ...document.body.querySelectorAll("*")].filter(visible);
  const said = (node) => (/^(input|textarea)$/.test(node.localName) ? (/^(checkbox|radio|hidden)$/.test(node.type) ? "" : node.value || node.getAttribute("placeholder")) : node.localName === "img" ? node.getAttribute("alt") : "") || "";
  // The words of a thing with everything in it, as somebody reads it.
  const textOf = (node) => (node.nodeType === 3 ? node.data : node.nodeType !== 1 || !visible(node) ? "" : said(node) + [...node.childNodes].map((one) => (one.nodeType === 1 && getComputedStyle(one).display === "inline" ? textOf(one) : " " + textOf(one) + " ")).join(""));
  const has = (whole, part) => {
    if (!part) return false; const letter = /[\p{L}\p{N}]/u;
    for (let at = whole.indexOf(part); at >= 0; at = whole.indexOf(part, at + 1)) {
      const before = whole[at - 1] || " ", after = whole.slice(at + part.length, at + part.length + 2);
      if (!(letter.test(before) && letter.test(part[0])) && !(letter.test(part.at(-1)) && (letter.test(after[0] || " ") || /^[.,]\p{N}/u.test(after)))) return true;
    }
    return false;
  };
  // Only a control that says this and no more: a row that can be pressed is not gone with one of its figures.
  const presses = (node, own) => { const control = node.closest(PRESS); return Boolean(control) && (control === node || bare(textOf(control)) === bare(own)); };
  // One entry for each thing that has words of its own. A symbol with no words goes by the name it gives itself.
  const list = () => all.flatMap((node) => {
    const own = clean([...node.childNodes].filter((one) => one.nodeType === 3).map((one) => one.data).join(" ")) || clean(said(node)) || (clean(textOf(node)) ? "" : clean(node.getAttribute("aria-label")));
    return own && /[\p{L}\p{N}]/u.test(own) ? [{ words: own, press: presses(node, own), node }] : [];
  });
  const path = (node) => { const out = []; for (let at = node; at && at.localName !== "body"; at = at.parentElement) out.unshift(at.localName.replace(/[^\w-]/g, "\\$&") + ":nth-child(" + ([...at.parentElement.children].indexOf(at) + 1) + ")"); return ["body", ...out].join(" > "); };
  // The smallest thing that says this.
  const find = (words) => {
    const want = bare(words), fits = all.filter((node) => node !== document.body && (has(key(textOf(node)), want) || has(key(node.getAttribute("aria-label")), want))); if (!fits.length) return null;
    const size = new Map(fits.map((node) => [node, clean(textOf(node)).length])), least = Math.min(...size.values()), small = fits.filter((node) => size.get(node) === least);
    return small.find((node) => !small.some((other) => other !== node && node.contains(other)));
  };
  const today = () => list().map(({ words, press }) => ({ words, press, key: key(words) }));
  // `was` is what today() said. Each of `wants` is { words } or { selector }.
  const idea = (was, wants) => {
    const now = list(), whole = key(textOf(document.body)) + " \n " + now.map((one) => key(one.words)).join(" \n "), kept = was.map((one) => has(whole, bare(one.words)));
    const pressed = now.filter((one) => one.press).map((one) => key(one.words)).join(" \n "), gone = [], still = [], once = new Set();
    was.forEach((one, at) => { const own = key(one.words); if (once.has(own)) return; once.add(own); if (!kept[at]) gone.push(one); else if (one.press && !has(pressed, bare(one.words))) still.push(one.words); });
    // Where something gone was: what stands there now, between the same two neighbours. Else the nearest one that is left.
    const spot = (at) => {
      const near = (step) => { for (let next = at + step; was[next]; next += step) if (kept[next]) { const place = now.findIndex((one) => has(key(one.words), bare(was[next].words))); if (place >= 0) return place; } return step < 0 ? -1 : now.length; };
      const [from, to] = [near(-1), near(1)], own = new Set(was.map((one) => key(one.words))), fresh = now.slice(from + 1, to).find((one) => !own.has(key(one.words)));
      // Things that changed places have no between: then the one that is about as far down as it was.
      const down = (at / was.length) * now.length, [one, two] = [from, to].filter((place) => now[place]).sort((a, b) => Math.abs(a - down) - Math.abs(b - down));
      return ((from < to && fresh) || (from < to ? now[from] || now[to] : now[one ?? two]) || {}).node || null;
    };
    const often = {}; for (const one of now) often[key(one.words)] = (often[key(one.words)] || 0) + 1;
    return { gone, still, often, tall: document.documentElement.scrollHeight, wide: document.documentElement.scrollWidth, places: wants.map((want) => {
      const spotted = (node) => ({ path: path(node), down: node.getBoundingClientRect().top, ends: node.getBoundingClientRect().bottom });
      if (want.selector) { try { const node = [...document.querySelectorAll(want.selector)].find(visible); return node ? spotted(node) : null; } catch (error) { return null; } }
      const node = find(want.words); if (node) return spotted(node);
      const at = was.findIndex((one) => has(key(one.words), bare(want.words))); if (at < 0) return null; const near = spot(at); return near && { ...spotted(near), gone: true };
    }) };
  };
  return { today, idea };
})();
