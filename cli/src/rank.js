// The page scores everything on one side of a pair against everything on the other, and keeps the best two for each. In
// this engine that is most of the time a long page takes, so rank.rs does the same sums. Only these very lines are
// replaced: in a page where they read otherwise, the page's own run.
globalThis.$quick = (() => {
  const best = $.rank, FEW = 3;
  const rank = (left, right, how, siblings) => {
    if (left.length < 2 || left.length * right.length < FEW * FEW) return null;
    const ids = new Map(), words = new Map(), id = (value) => { let at = ids.get(value); if (!at) ids.set(value, at = value ? ids.size + 1 : -ids.size - 1); return at; };
    const list = (text, out) => {
      if (typeof text !== "string" || !text) return out.push(0);
      let all = words.get(text); if (!all) words.set(text, all = [...new Set(text.toLowerCase().split(/\s+/))].map(id).sort((a, b) => a - b));
      out.push(all.length); for (const one of all) out.push(one);
    };
    const flat = (records) => {
      const out = [];
      for (const { identity: own, content, relativeRect: near, rect, siblingIndex } of records) {
        const text = typeof content === "string" ? content : content.text, at = [siblingIndex, near.x, near.y, near.width, near.height, rect.width, rect.height];
        if (!at.every(Number.isFinite)) return null;
        out.push(id(own.tag), ["div", "span", "section", "article", "main", "aside"].includes(own.tag) ? 1 : 0, id(own.testId), id(own.name), id(own.elementId), id(own.role), id(own.type),
          id(own.subtreeText), id(text), how ? id(typeof content === "string" ? content : JSON.stringify(content)) : 0, ...at);
        const classes = [...new Set(own.classes)].map(id).sort((a, b) => a - b); out.push(classes.length, ...classes); list(own.subtreeText, out); list(text, out);
      }
      return out;
    };
    const a = flat(left), b = a && flat(right); return b && best(how, siblings, a, b);
  };
  globalThis.G$rank = rank;
  globalThis.G$two = (all, at, from, name) => { const out = []; for (let i = at * 4; i < at * 4 + 4; i += 2) if (all[i] >= 0) out.push({ [name]: from[all[i]], score: all[i + 1] }); return out; };
  const swaps = [
    ["const proposals = [];\n            for (const a of left) {\n                const scores = right.map((b) => ({ b, score: scorePair(a, b, siblingCount) })).sort(",
      "const proposals = [], $all = G$rank(left, right, 0, siblingCount);\n            for (const [$at, a] of left.entries()) {\n                const scores = $all ? G$two($all, $at, right, 'b') : right.map((b) => ({ b, score: scorePair(a, b, siblingCount) })).sort("],
    ["for (const a of unmatchedReference) {\n            const ranked = unmatchedCandidate.map((b) =>",
      "const $all = G$rank(unmatchedReference, unmatchedCandidate, 1, 0), $back = G$rank(unmatchedCandidate, unmatchedReference, 1, 0);\n        for (const [$at, a] of unmatchedReference.entries()) {\n            const ranked = $all ? G$two($all, $at, unmatchedCandidate, 'record') : unmatchedCandidate.map((b) =>"],
    ["for (const b of unmatchedCandidate) {\n            const ranked = unmatchedReference.map((a) =>",
      "for (const [$at, b] of unmatchedCandidate.entries()) {\n            const ranked = $back ? G$two($back, $at, unmatchedReference, 'record') : unmatchedReference.map((a) =>"],
  ];
  // The same is asked of the same thing time and again: these answers are kept for as long as its page is as it is. See dom.js.
  const keeps = [["function matchRecords(reference, candidate) {", "function matchRecords(reference, candidate) { return G$matched(reference, candidate, $matchRecords); }\nfunction $matchRecords(reference, candidate) {"],
    // Of all the rules, those that say something about what is asked.
    ["for (const rule of authoredRules.get(document)) {", "for (const rule of G$kept(document.documentElement, 'writes ' + properties.join(), () => G$writing(authoredRules.get(document), properties))) {"],
    ["const wordsOn = (own) => {", "const wordsOn = (own) => G$kept(own, 'words', $wordsOn), $wordsOn = (own) => {"], ["const alike = (own) => firstClass(own)", "const alike = (own) => firstClass(own) ? G$kept(own.ownerDocument.documentElement, 'alike ' + own.tagName + ' ' + firstClass(own), () => $alike(own)) : G$kept(own, 'alike', $alike), $alike = (own) => firstClass(own)"],
    // Whether something is in the way is seen from where it is before asking what it is in.
    ["return !painted(frames, side).some((", "return !G$near(painted(frames, side), run).some(("]];
  // The same two lists are paired up by everyone who needs to know.
  const matched = new WeakMap();
  globalThis.G$matched = (left, right, find) => {
    let all = matched.get(left); if (!all) matched.set(left, all = new WeakMap());
    let own = all.get(right); if (!own) all.set(right, own = find(left, right)); return own;
  };
  globalThis.G$writing = (rules, names) => rules.filter((rule) => names.some((name) => rule.style.getPropertyValue(name)));
  const boxes = $.boxesNear;
  globalThis.G$near = (all, run) => {
    all.$held ??= boxes.hold(all.flatMap(({ box }) => [box.left, box.top, box.right, box.bottom]));
    return boxes.find(all.$held, run.left, run.top, run.right, run.bottom).map((at) => all[at]);
  };
  const quick = (script) => keeps.reduce((text, [from, to]) => text.replace(from, () => to), script);
  return (script) => swaps.every(([from]) => script.includes(from)) ? swaps.reduce((text, [from, to]) => text.replace(from, () => to), quick(script)) : quick(script);
})();
