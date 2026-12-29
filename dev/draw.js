// The drawing layer and public surface of the kit. Reduced by hand from the
// drawing inside Critter's interaction relay (cli/src/viewer-server/
// interaction-relay.ts), which is embedded in a template string there and
// cannot be imported. Kept: outlines, tags, in-place word marks, padding and
// gap bands. Left out: hover, scroll syncing, tag collision handling, Point,
// the bench. PALETTE, wordChanges, editSignature and the engine's functions
// are defined above this file in the generated kit.

const ROOT_ID = "critter-change-islands";

const OVERLAY_CSS = `
#${ROOT_ID} .critter-wash { position: absolute; box-sizing: border-box; border: var(--critter-line, 1px) solid ${PALETTE.change.tint.replace("0.12", "0.6")}; border-radius: 6px; }
/* Where a moved element used to be. */
#${ROOT_ID} .critter-wash[data-kind="was-here"] { border: var(--critter-line, 1px) dashed ${PALETTE.change.tint.replace("0.12", "0.75")}; background: ${PALETTE.change.tint.replace("0.12", "0.05")}; }
#${ROOT_ID} .critter-wash[data-kind="added"], #${ROOT_ID} .critter-wash[data-kind="only-b"] { border-color: ${PALETTE.added.solid}; background: ${PALETTE.added.tint}; }
#${ROOT_ID} .critter-wash[data-kind="removed"], #${ROOT_ID} .critter-wash[data-kind="only-a"] { border: 1.5px dashed ${PALETTE.removed.solid}; background: repeating-linear-gradient(135deg, ${PALETTE.removed.hatch} 0 1px, transparent 1px 10px), ${PALETTE.removed.wash}; }
#${ROOT_ID} .critter-wash[data-drawn="true"] { border-color: transparent; background: none; }
/* Words changed and so did something else: the outline is what the values point at. */
#${ROOT_ID} .critter-wash[data-drawn="true"][data-values="true"] { border-color: ${PALETTE.change.tint.replace("0.12", "0.6")}; }
#${ROOT_ID} .critter-wash[data-container="true"] { border-color: ${PALETTE.change.tint.replace("0.12", "0.4")}; background: none; }
/* Tags: Critter's chips, one per changed property, name then old → new. */
#${ROOT_ID} .critter-change-tag { position: absolute; display: inline-flex; align-items: center; gap: 4px; color: ${PALETTE.ink};
  font: 400 11px/16px ui-sans-serif, system-ui, sans-serif; letter-spacing: 0; text-transform: none; white-space: nowrap; }
#${ROOT_ID} .critter-change-tag[data-wrap="true"] { flex-wrap: wrap; row-gap: 4px; white-space: normal; }
#${ROOT_ID} .critter-change-tag[data-place="below"] { left: -2px; top: calc(100% + 4px); }
#${ROOT_ID} .critter-change-tag[data-place="below-right"] { right: -2px; top: calc(100% + 4px); }
#${ROOT_ID} .critter-change-tag[data-place="above"] { left: -2px; bottom: calc(100% + 4px); }
#${ROOT_ID} .critter-change-tag[data-place="above-right"] { right: -2px; bottom: calc(100% + 4px); }
#${ROOT_ID} .critter-change-tag[data-place="right"] { left: calc(100% + 6px); top: calc(50% - 12px); }
#${ROOT_ID} .critter-change-tag[data-place="edge"] { left: 10px; top: -12px; }
#${ROOT_ID} .critter-change-tag[data-place="edge-right"] { right: 10px; top: -12px; }
#${ROOT_ID} .critter-tag-chip { display: inline-flex; align-items: center; gap: 5px; padding: 3px 8px; border-radius: 4px; background: ${PALETTE.surface}; border: 1px solid ${PALETTE.change.solid}; }
#${ROOT_ID} .critter-change-tag[data-kind="added"] .critter-tag-chip { background: ${PALETTE.added.surface}; border-color: ${PALETTE.added.solid}; color: ${PALETTE.added.text}; }
#${ROOT_ID} .critter-change-tag[data-kind="removed"] .critter-tag-chip { background: ${PALETTE.removed.surface}; border-color: ${PALETTE.removed.solid}; color: ${PALETTE.removed.text}; }
#${ROOT_ID} .critter-tag-name { font-weight: 500; }
#${ROOT_ID} .critter-tag-old, #${ROOT_ID} .critter-tag-new { display: inline-flex; align-items: center; gap: 5px; font-variant-numeric: tabular-nums; }
#${ROOT_ID} .critter-tag-arrow, #${ROOT_ID} .critter-tag-more { color: ${PALETTE.inkMuted}; }
#${ROOT_ID} .critter-tag-swatch { display: inline-block; width: 12px; height: 12px; border-radius: 2px; box-shadow: 0 0 0 1px ${PALETTE.swatchEdge}; }
`;

function clearMarks(targetWindow) {
  try { targetWindow.document.getElementById(ROOT_ID)?.remove(); } catch {}
}

// A layer over the whole page. It covers exactly the page's own scroll area
// and clips to it, so drawing never changes the page's layout.
function overlayRoot(targetWindow, extra = 0) {
  const document = targetWindow.document;
  clearMarks(targetWindow);
  const root = document.createElement("div");
  root.id = ROOT_ID;
  const page = document.documentElement;
  Object.assign(root.style, {
    position: "absolute", left: "0", top: "0",
    width: Math.max(page.scrollWidth, page.clientWidth) + "px", height: Math.max(page.scrollHeight, page.clientHeight) + extra + "px",
    zIndex: "2147483647", pointerEvents: "none", overflow: "clip",
  });
  const styles = document.createElement("style");
  styles.textContent = OVERLAY_CSS;
  root.appendChild(styles);
  document.documentElement.appendChild(root);
  return root;
}

function annotationBox(root, rect, style) {
  const document = root.ownerDocument;
  const view = document.defaultView;
  const node = document.createElement("div");
  node.className = "critter-annotation";
  Object.assign(node.style, { position: "absolute", left: rect.x + view.scrollX + "px", top: rect.y + view.scrollY + "px",
    width: Math.max(0, rect.width) + "px", height: Math.max(0, rect.height) + "px", boxSizing: "border-box", pointerEvents: "none" }, style);
  root.appendChild(node);
  return node;
}

function paddingOf(element) {
  const style = element.ownerDocument.defaultView.getComputedStyle(element);
  return ["Top", "Right", "Bottom", "Left"].map((side) => parseFloat(style["padding" + side]) || 0);
}

// Padding bands on one version. On the newer one, the added depth is shaded
// darker and the old content edge is a dashed line.
function drawPadding(root, element, previous) {
  const style = element.ownerDocument.defaultView.getComputedStyle(element);
  const rect = element.getBoundingClientRect();
  const border = ["Top", "Right", "Bottom", "Left"].map((side) => parseFloat(style["border" + side + "Width"]) || 0);
  const pad = paddingOf(element);
  const old = previous ? paddingOf(previous) : null;
  const inner = { x: rect.left + border[3], y: rect.top + border[0], width: rect.width - border[1] - border[3], height: rect.height - border[0] - border[2] };
  const tint = { background: PALETTE.padding.tint };
  const bands = [
    { x: inner.x, y: inner.y, width: inner.width, height: pad[0] },
    { x: inner.x + inner.width - pad[1], y: inner.y + pad[0], width: pad[1], height: inner.height - pad[0] - pad[2] },
    { x: inner.x, y: inner.y + inner.height - pad[2], width: inner.width, height: pad[2] },
    { x: inner.x, y: inner.y + pad[0], width: pad[3], height: inner.height - pad[0] - pad[2] },
  ];
  for (const band of bands) annotationBox(root, band, tint);
  if (!old) return;
  const extra = pad.map((value, index) => Math.max(0, value - old[index]));
  const strong = { background: PALETTE.padding.strong };
  if (extra[0]) annotationBox(root, { x: inner.x + pad[3] - extra[3], y: inner.y + old[0], width: inner.width - pad[3] - pad[1] + extra[3] + extra[1], height: extra[0] }, strong);
  if (extra[2]) annotationBox(root, { x: inner.x + pad[3] - extra[3], y: inner.y + inner.height - pad[2], width: inner.width - pad[3] - pad[1] + extra[3] + extra[1], height: extra[2] }, strong);
  if (extra[3]) annotationBox(root, { x: inner.x + old[3], y: inner.y + pad[0], width: extra[3], height: inner.height - pad[0] - pad[2] }, strong);
  if (extra[1]) annotationBox(root, { x: inner.x + inner.width - pad[1], y: inner.y + pad[0], width: extra[1], height: inner.height - pad[0] - pad[2] }, strong);
  annotationBox(root, { x: inner.x + old[3], y: inner.y + old[0], width: inner.width - old[1] - old[3], height: inner.height - old[0] - old[2] }, { border: "1px dashed " + PALETTE.padding.edge, borderRadius: "2px" });
}

function gapOf(element) {
  const style = element.ownerDocument.defaultView.getComputedStyle(element);
  return { column: parseFloat(style.columnGap) || 0, row: parseFloat(style.rowGap) || 0 };
}

// Gap bands between children; on the newer version the added width is a
// solid strip in the middle of each band.
function drawGap(root, element, previous) {
  const children = [...element.children].map((child) => child.getBoundingClientRect()).filter((rect) => rect.width > 0 && rect.height > 0);
  const gap = gapOf(element);
  const old = previous ? gapOf(previous) : null;
  for (let index = 1; index < children.length; index += 1) {
    const a = children[index - 1];
    const b = children[index];
    const sameRow = a.top < b.bottom && b.top < a.bottom && b.left >= a.right - 1;
    const band = sameRow
      ? { x: a.right, y: Math.max(a.top, b.top), width: b.left - a.right, height: Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) }
      : b.top >= a.bottom - 1 ? { x: Math.max(a.left, b.left), y: a.bottom, width: Math.min(a.right, b.right) - Math.max(a.left, b.left), height: b.top - a.bottom } : null;
    if (!band || band.width <= 0 || band.height <= 0) continue;
    annotationBox(root, band, { background: `repeating-linear-gradient(45deg, ${PALETTE.gap.tint} 0 4px, ${PALETTE.gap.faint} 4px 8px)` });
    const now = sameRow ? gap.column : gap.row;
    const before = old ? (sameRow ? old.column : old.row) : null;
    if (before !== null && now > before) {
      const extra = now - before;
      annotationBox(root, sameRow
        ? { x: band.x + (band.width - extra) / 2, y: band.y, width: extra, height: band.height }
        : { x: band.x, y: band.y + (band.height - extra) / 2, width: band.width, height: extra }, { background: PALETTE.gap.strong });
    }
  }
}

// An element's own words, in reading order, untruncated.
function ownWords(element) {
  let value = "";
  for (const node of element.childNodes) if (node.nodeType === 3) value += " " + node.textContent;
  return value.trim().replace(/\s+/g, " ");
}

// Which words to mark on each side. Copy that kept almost none of its words
// was rewritten: the few that survive by chance ("the", "to") are not worth
// picking out, so the whole of it is marked.
// Words that match by coincidence ("what", "for a") cut a rewrite into confetti. A run of kept
// words no longer than the change on each side of it is part of the change. This is the semantic
// cleanup of Fraser, "Diff Strategies" (neil.fraser.name/writing/diff), on words.
// Two words or more that stayed together, one of them saying something ("The garden", "on the door"), are the same
// words again and no coincidence.
const COMMON = new Set("about after also been before from have here into just more only over some than that them then there these they this what when where which will with your".split(" "));
const stayed = (words) => words.length > 1 && words.some((word) => { const bare = word.toLowerCase().replace(/[^\p{L}\p{N}]/gu, ""); return bare.length > 3 && !COMMON.has(bare); });
function withoutChaff(a, b, removed, added) {
  const [gone, come] = [new Set(removed), new Set(added)];
  const runs = [];
  for (let i = 0, j = 0; i < a.length || j < b.length;) {
    const run = { a0: i, b0: j };
    run.kept = i < a.length && j < b.length && !gone.has(i) && !come.has(j);
    if (run.kept) while (i < a.length && j < b.length && !gone.has(i) && !come.has(j)) { i += 1; j += 1; }
    else { while (i < a.length && gone.has(i)) i += 1; while (j < b.length && come.has(j)) j += 1; }
    if (run.a0 === i && run.b0 === j) break;
    runs.push({ ...run, a1: i, b1: j });
  }
  const size = (words, from, to) => words.slice(from, to).join(" ").length;
  const weight = (run) => Math.max(size(a, run.a0, run.a1), size(b, run.b0, run.b1));
  for (let at = 1; at < runs.length - 1; at += 1) {
    if (!runs[at].kept || runs[at - 1].kept || runs[at + 1].kept) continue;
    // Edits grow as they join up, so without this a long passage nobody touched would go too.
    if (runs[at].a1 - runs[at].a0 > 4 || stayed(a.slice(runs[at].a0, runs[at].a1))) continue;
    if (weight(runs[at]) > weight(runs[at - 1]) || weight(runs[at]) > weight(runs[at + 1])) continue;
    runs.splice(at - 1, 3, { kept: false, a0: runs[at - 1].a0, b0: runs[at - 1].b0, a1: runs[at + 1].a1, b1: runs[at + 1].b1 });
    at = 0;
  }
  const out = { removed: [], added: [] };
  for (const run of runs) if (!run.kept) {
    for (let i = run.a0; i < run.a1; i += 1) out.removed.push(i);
    for (let j = run.b0; j < run.b1; j += 1) out.added.push(j);
  }
  return out;
}

// A comma that came or went with the words round it is not a change to the word it hangs on.
const bareWord = (word) => word.replace(/[.,;:]+$/, "") || word;

// Where each sentence of a run of words starts and ends. "9 a.m. on Friday" is not two.
function sentencesOf(words) {
  const out = [];
  let from = 0;
  words.forEach((word, index) => {
    const next = words[index + 1];
    if (next !== undefined && (!/[.!?][)”"'’]*$/.test(word) || /^([a-z]\.)+$/i.test(word) || !/^[(“"'‘]*[A-Z0-9$€£]/.test(next))) return;
    out.push([from, index + 1]);
    from = index + 1;
  });
  return out;
}

// The words that went and came between two runs of them. Commas only count when nothing else changed.
function runMarks(a, b, loosely = false) {
  const loose = [a, b].map((words) => words.map(bareWord).join(" "));
  const raw = loose[0] === loose[1] && !loosely ? wordChanges(a.join(" "), b.join(" ")) : wordChanges(loose[0], loose[1]);
  return { raw, marks: a.length > 2000 || b.length > 2000 ? raw : withoutChaff(a, b, raw.removed, raw.added) };
}

// Sentences are paired before their words are compared, so that a sentence that was dropped is struck whole, and the
// words left over from it are not taken for part of the next one.
function pairSentences(a, b) {
  const [left, right] = [sentencesOf(a), sentencesOf(b)];
  if ((left.length < 2 && right.length < 2) || left.length > 200 || right.length > 200) return null;
  const like = (one, two) => {
    const [x, y] = [a.slice(...one).map(bareWord), b.slice(...two).map(bareWord)];
    const gone = wordChanges(x.join(" "), y.join(" ")).removed.length;
    const share = (x.length - gone) * 2 / (x.length + y.length);
    return share >= 0.4 ? share : 0;
  };
  // Between two as alike as each other, the one in the same place.
  const score = left.map((one, i) => right.map((two, j) => { const share = like(one, two); return share && share + (i === j ? 0.12 : 0); }));
  const best = Array.from({ length: left.length + 1 }, () => new Array(right.length + 1).fill(0));
  for (let i = left.length - 1; i >= 0; i -= 1) for (let j = right.length - 1; j >= 0; j -= 1) best[i][j] = Math.max(best[i + 1][j], best[i][j + 1], score[i][j] ? score[i][j] + best[i + 1][j + 1] : 0);
  const pairs = [];
  for (let i = 0, j = 0; i < left.length && j < right.length;) {
    if (score[i][j] && Math.abs(best[i][j] - score[i][j] - best[i + 1][j + 1]) < 1e-9) { pairs.push([left[i], right[j]]); i += 1; j += 1; }
    else if (best[i + 1][j] >= best[i][j + 1]) i += 1;
    else j += 1;
  }
  return pairs.length ? pairs : null;
}

function wordMarks(beforeText, afterText) {
  const a = beforeText.split(" ").filter(Boolean);
  const b = afterText.split(" ").filter(Boolean);
  const longer = Math.max(a.length, b.length);
  const pairs = longer > 2000 ? null : pairSentences(a, b);
  let { raw, marks: { removed, added } } = runMarks(a, b);
  const loosely = a.map(bareWord).join(" ") !== b.map(bareWord).join(" ");
  if (pairs) {
    const [gone, come, rawGone] = [new Set(a.keys()), new Set(b.keys()), new Set(a.keys())];
    for (const [[a0, a1], [b0, b1]] of pairs) {
      const inside = runMarks(a.slice(a0, a1), b.slice(b0, b1), loosely);
      const [went, came, rawWent] = [inside.marks.removed, inside.marks.added, inside.raw.removed].map((list) => new Set(list));
      for (let at = a0; at < a1; at += 1) { if (!went.has(at - a0)) gone.delete(at); if (!rawWent.has(at - a0)) rawGone.delete(at); }
      for (let at = b0; at < b1; at += 1) if (!came.has(at - b0)) come.delete(at);
    }
    [removed, added, raw] = [[...gone], [...come], { ...raw, removed: raw.removed.length < rawGone.size ? raw.removed : [...rawGone] }];
  }
  // Whether it was rewritten is judged on every word that survived, before the coincidences are taken out.
  const kept = a.length - raw.removed.length;
  const share = Number((kept / Math.max(a.length, 1)).toFixed(2));
  // Words added to the end of a short line are not a rewrite: the line is still there.
  // Nor is one that kept a few words together: those stay unmarked, and the rest is.
  const held = (() => { const gone = new Set(removed); let run = []; for (let at = 0; at <= a.length; at += 1) { if (at < a.length && !gone.has(at)) { run.push(a[at]); continue; } if (stayed(run)) return true; run = []; } return false; })();
  if (longer >= 6 && kept / longer < 0.3 && removed.length && added.length && !(held && longer <= 16)) return { a, b, removed: a.map((word, index) => index), added: b.map((word, index) => index), rewritten: true, kept: share };
  return { a, b, removed, added, rewritten: false, kept: share, held: held && longer <= 16 };
}

// The same as one text, in reading order: what stayed, what went, what came.
function wordRuns(beforeText, afterText) {
  const { a, b, removed, added, held } = wordMarks(...[beforeText, afterText].map((text) => text.replace(/\s+/g, " ").trim()));
  const [gone, come] = [new Set(removed), new Set(added)];
  const runs = [];
  const push = (kind, word) => { const last = runs[runs.length - 1]; if (last && last.kind === kind) last.words.push(word); else runs.push({ kind, words: [word] }); };
  if (!held && a.length - gone.size < Math.min(a.length, b.length) * 0.4) return [a.length && { kind: "del", words: a }, b.length && { kind: "ins", words: b }].filter(Boolean);
  const [starts, begins] = [a, b].map((words) => new Set(sentencesOf(words).map(([from]) => from)));
  for (let i = 0, j = 0; i < a.length || j < b.length;) {
    // The end of one sentence comes before the start of the next, whichever of them went.
    if (gone.has(i) && !(starts.has(i) && come.has(j) && !begins.has(j))) push("del", a[i++]);
    else if (come.has(j)) push("ins", b[j++]);
    else if (gone.has(i)) push("del", a[i++]);
    else { push("same", b[j] ?? a[i]); i += 1; j += 1; }
  }
  return runs;
}

// The colour a word mark is drawn in: the usual red or teal, unless what the words sit on hides it (red on an
// orange ticket, teal on an indigo button). Then a light or a dark shade of it, whichever can be told from both
// the ground and the lettering.
function markInk(element, side) {
  const usual = side === "after" ? PALETTE.added.solid : PALETTE.removed.strike;
  const numbers = (colour) => {
    const hex = /^#([0-9a-f]{6})$/i.exec(colour);
    if (hex) return [0, 2, 4].map((at) => parseInt(hex[1].slice(at, at + 2), 16));
    const found = /^rgba?\(([^)]+)\)/.exec(colour);
    if (!found) return null;
    const parts = found[1].split(/[ ,/]+/).map(Number);
    return parts.length > 3 && parts[3] < 0.5 ? null : parts.slice(0, 3);
  };
  const light = (rgb) => { const [r, g, b] = rgb.map((value) => { const part = value / 255; return part <= 0.03928 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const contrast = (a, b) => { const [x, y] = [light(a), light(b)]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const view = element.ownerDocument.defaultView;
  let ground = null;
  for (let at = element; at && !ground; at = at.parentElement) {
    const style = view.getComputedStyle(at);
    // A gradient is judged by the first of its colours, a photograph not at all.
    const painted = style.backgroundImage !== "none" ? (/rgba?\([^)]+\)/.exec(style.backgroundImage) || [""])[0] : style.backgroundColor;
    if (style.backgroundImage !== "none" && !painted) return usual;
    ground = numbers(painted);
  }
  const words = numbers(view.getComputedStyle(element).color), mark = numbers(usual);
  if (!ground || !mark || contrast(mark, ground) >= 2.8) return usual;
  const toward = (end, share) => "#" + mark.map((part) => Math.round(part * (1 - share) + end * share).toString(16).padStart(2, "0")).join("");
  const own = /^(#0d9488|rgba\(220, 38, 38, 0\.85\))$/.test(usual);
  const shades = !own ? [toward(255, 0.72), toward(0, 0.75)] : side === "after" ? ["#7ff0dc", "#042f2e"] : ["#ffc9c9", "#450a0a"];
  const reads = (shade) => Math.min(contrast(numbers(shade), ground), words ? contrast(numbers(shade), words) * 2.2 : 99);
  return shades.sort((a, b) => reads(b) - reads(a))[0];
}

// Where an element's text stops being seen: inside whatever cuts it off, itself or something round it. Null when
// nothing does. Text cut short with an ellipsis ends inside the padding, other text at the edge.
function seenPart(element) {
  const view = element.ownerDocument.defaultView, page = element.ownerDocument.body;
  let seen = null;
  for (let at = element; at && at !== page && at.nodeType === 1; at = at.parentElement) {
    const style = view.getComputedStyle(at), cuts = [style.overflowX, style.overflowY].map((value) => /hidden|clip|auto|scroll/.test(value));
    if (style.display === "inline" || !(cuts[0] || cuts[1]) || (at.scrollWidth <= at.clientWidth && at.scrollHeight <= at.clientHeight)) continue;
    const box = at.getBoundingClientRect(), inset = (edge) => (parseFloat(style["border" + edge + "Width"]) || 0) + (style.textOverflow === "ellipsis" ? parseFloat(style["padding" + edge]) || 0 : 0);
    const own = { left: cuts[0] ? box.left + inset("Left") : -Infinity, right: cuts[0] ? box.right - inset("Right") : Infinity, top: cuts[1] ? box.top + (parseFloat(style.borderTopWidth) || 0) : -Infinity, bottom: cuts[1] ? box.bottom - (parseFloat(style.borderBottomWidth) || 0) : Infinity };
    seen = seen ? { left: Math.max(seen.left, own.left), right: Math.min(seen.right, own.right), top: Math.max(seen.top, own.top), bottom: Math.min(seen.bottom, own.bottom) } : own;
  }
  return seen;
}

// The boxes of a run of words, no further than they can be seen. A browser gives text cut short with an ellipsis
// twice, once as it shows and once in full: that is one box.
function seenBoxes(range, seen) {
  const boxes = [...range.getClientRects()].filter((box) => box.width >= 1);
  if (!seen) return boxes;
  const cut = boxes.map((box) => { const left = Math.max(box.left, seen.left), right = Math.min(box.right, seen.right), top = Math.max(box.top, seen.top), bottom = Math.min(box.bottom, seen.bottom); return { left, right, top, bottom, width: right - left, height: bottom - top, whole: box.height }; }).filter((box) => box.width >= 1 && box.height >= box.whole * 0.5);
  return cut.filter((box, index) => !cut.some((other, at) => at !== index && other.left <= box.left + 0.5 && other.right >= box.right - 0.5 && Math.abs(other.top - box.top) < 1 && (other.width > box.width + 0.5 || at < index)));
}

// Mark words in an element's own text; words are matched in reading order,
// and words next to each other are marked as one run.
function markWords(root, element, indices, style, strike) {
  const document = element.ownerDocument;
  const wanted = new Set(indices), seen = seenPart(element);
  let wordIndex = 0;
  const paint = (node, start, end) => {
    const range = document.createRange();
    range.setStart(node, start);
    range.setEnd(node, end);
    for (const box of seenBoxes(range, seen)) {
      annotationBox(root, { x: box.left - 1, y: box.top, width: box.width + 2, height: box.height }, style);
      if (strike) annotationBox(root, { x: box.left - 1, y: box.top + box.height * 0.55, width: box.width + 2, height: 1.5 }, { background: markInk(element, "before") });
    }
  };
  for (const node of element.childNodes) {
    if (node.nodeType !== 3) continue;
    const text = node.textContent;
    let cursor = 0;
    let run = null;
    while (cursor < text.length) {
      while (cursor < text.length && text[cursor].trim() === "") cursor += 1;
      if (cursor >= text.length) break;
      let end = cursor;
      while (end < text.length && text[end].trim() !== "") end += 1;
      if (wanted.has(wordIndex)) run = run ? [run[0], end] : [cursor, end];
      else if (run) { paint(node, run[0], run[1]); run = null; }
      wordIndex += 1;
      cursor = end;
    }
    if (run) paint(node, run[0], run[1]);
  }
}

// Every word in a thing that was added or removed, marked as a changed word
// is: green and underlined where it is new, struck through where it is gone.
function markAll(root, element, side) {
  const document = element.ownerDocument;
  const walker = document.createTreeWalker(element, 4);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (!node.textContent.trim()) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    for (const box of range.getClientRects()) {
      if (box.width < 1) continue;
      const rect = { x: box.left - 1, y: box.top, width: box.width + 2, height: box.height };
      const ink = markInk(node.parentElement, side);
      if (side === "after") annotationBox(root, rect, { background: PALETTE.added.tint, borderBottom: "2px solid " + ink, borderRadius: "2px" });
      else {
        annotationBox(root, rect, { background: PALETTE.removed.tint, borderRadius: "2px" });
        annotationBox(root, { ...rect, y: box.top + box.height * 0.55, height: 1.5 }, { background: ink });
      }
    }
  }
}

// Plain copy is outlined around its words, not the full width of its block.
function textBounds(element, rect) {
  try {
    if (!element || !element.textContent.trim()) return rect;
    const view = element.ownerDocument.defaultView;
    const style = view.getComputedStyle(element);
    if (!transparent(style.backgroundColor) || style.backgroundImage !== "none" || parseFloat(style.borderLeftWidth) || parseFloat(style.borderTopWidth)) return rect;
    if ([...element.children].some((child) => !view.getComputedStyle(child).display.startsWith("inline"))) return rect;
    const range = element.ownerDocument.createRange();
    range.selectNodeContents(element);
    const words = range.getBoundingClientRect();
    const box = element.getBoundingClientRect();
    if (!words.width || words.width >= box.width - 8) return rect;
    return { x: rect.x + (words.left - box.left), y: rect.y + (words.top - box.top), width: words.width, height: words.height };
  } catch { return rect; }
}

// The first colour in a value, as hex where it is a plain rgb(): shorter in
// a tag, and how a designer names a colour.
function colourOf(value) {
  const colour = (String(value || "none").match(/[a-z]+\([^)]*\)|\S+/) || ["none"])[0];
  const rgb = /^rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)$/.exec(colour);
  return rgb ? "#" + rgb.slice(1).map((part) => Number(part).toString(16).padStart(2, "0")).join("") : colour;
}

function tidyValue(detail, value) {
  let text = String(value ?? "none");
  if (detail.property === "Link") text = text.replace(/[?#].*$/, "").split("/").filter(Boolean).pop() || text;
  if (detail.property === "Text") text = text.replace(/^“|”$/g, "");
  else text = text.replace(/-?\d+\.\d{3,}/g, (number) => String(Math.round(Number(number) * 100) / 100)).replace(/([0-9])px/g, "$1");
  return text.length > 24 ? text.slice(0, 23) + "…" : text;
}

// The details worth showing as values: not the words (they are marked on the
// text itself) and not what merely follows from another change.
function valueDetails(change) {
  return (change.details || []).filter((detail) => detail.property !== "Text" && !detail.follows);
}

// One chip per changed property, as in Critter: the property name, then
// old → new. Colours are swatches. Copy edits are drawn on the words
// themselves and get no chip.
function tagFor(document, change) {
  const cell = (className, ...nodes) => { const node = document.createElement("span"); node.className = className; node.append(...nodes); return node; };
  const tag = cell("critter-change-tag");
  tag.dataset.kind = change.kind;
  if (change.kind === "added") tag.appendChild(cell("critter-tag-chip", cell("critter-tag-name", "New")));
  else if (change.kind === "removed") tag.appendChild(cell("critter-tag-chip", cell("critter-tag-name", "Removed")));
  const details = valueDetails(change);
  const value = (className, detail, raw) => {
    const node = cell(className);
    if (detail.color) {
      const colour = colourOf(raw);
      const swatch = cell("critter-tag-swatch");
      swatch.style.background = colour === "none"
        ? `linear-gradient(135deg, ${PALETTE.surface} 45%, ${PALETTE.removed.solid} 45%, ${PALETTE.removed.solid} 55%, ${PALETTE.surface} 55%)` : colour;
      node.append(swatch, colour === "none" ? "" : colour);
    } else node.textContent = tidyValue(detail, raw);
    return node;
  };
  for (const detail of details.slice(0, 4)) {
    const chip = cell("critter-tag-chip", cell("critter-tag-name", detail.property.replace("color", "colour")));
    if (detail.before !== undefined && detail.after !== undefined) {
      chip.append(value("critter-tag-old", detail, detail.before), cell("critter-tag-arrow", "→"), value("critter-tag-new", detail, detail.after));
    }
    tag.appendChild(chip);
  }
  if (details.length > 4) tag.appendChild(cell("critter-tag-chip critter-tag-more", "+" + (details.length - 4) + " more"));
  if (tag.children.length) return tag;
  if ((change.details || []).some((detail) => detail.property === "Text")) return null;
  tag.appendChild(cell("critter-tag-chip", cell("critter-tag-name", change.label || "Changed")));
  return tag;
}

// Critter shows one tag at a time, on hover. A flat picture shows them all,
// so each tag takes the place around its element where it covers the least:
// other tags count most, then text and images, and it must stay on the page.
const TAG_PLACES = ["right", "below", "above", "below-right", "above-right", "edge-right", "edge"];

function overlapArea(a, b) {
  const width = Math.min(a.right, b.right) - Math.max(a.left, b.left);
  const height = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
  return width > 0 && height > 0 ? width * height : 0;
}

// Where a side's text and pictures actually are: one box per line of text,
// so the empty end of a short last line counts as free space.
function contentBoxes(recorded) {
  const boxes = [];
  if (!recorded || !recorded.elements) return boxes;
  for (const entry of recorded.records) {
    if (!entry.directContent) continue;
    const element = recorded.elements.get(entry.id);
    if (!element) continue;
    let hadText = false;
    for (const node of element.childNodes) {
      if (node.nodeType !== 3 || !node.textContent.trim()) continue;
      const range = element.ownerDocument.createRange();
      range.selectNodeContents(node);
      for (const box of range.getClientRects()) boxes.push(box);
      hadText = true;
    }
    if (!hadText) boxes.push(element.getBoundingClientRect());
  }
  return boxes;
}

function placeTags(root, recorded) {
  const page = root.getBoundingClientRect();
  const content = contentBoxes(recorded);
  const placed = [];
  // Other changed elements: a tag sitting on one reads as belonging to it.
  const marked = [...root.querySelectorAll(".critter-wash")].filter((marker) => marker.dataset.container !== "true");
  // Small elements have the fewest places to put a tag, so they choose first.
  const tags = [...root.querySelectorAll(".critter-change-tag")].sort((a, b) => {
    const [x, y] = [a.parentElement.getBoundingClientRect(), b.parentElement.getBoundingClientRect()];
    return x.width * x.height - y.width * y.height;
  });
  for (const tag of tags) {
    // A tag on something that wraps other changes sits on its border, clear of what is inside.
    const places = tag.parentElement.dataset.container === "true" ? ["edge", "edge-right", ...TAG_PLACES] : TAG_PLACES;
    tag.dataset.place = places[0];
    if (tag.getBoundingClientRect().width > page.width - 8) { tag.dataset.wrap = "true"; tag.style.maxWidth = Math.max(80, page.width - 16) + "px"; }
    const others = marked.filter((marker) => marker !== tag.parentElement).map((marker) => marker.getBoundingClientRect());
    let best = null;
    for (const place of places) {
      tag.dataset.place = place;
      tag.style.transform = "";
      const box = tag.getBoundingClientRect();
      const off = Math.max(0, page.left - box.left) + Math.max(0, box.right - page.right);
      const outside = box.top < page.top || box.bottom > page.bottom;
      const cost = (outside ? 1e9 : 0) + off * 200 +
        placed.reduce((sum, other) => sum + overlapArea(box, other), 0) * 20 +
        // Padded, so a tag right beside another change counts too: it would read as that one's.
        others.reduce((sum, other) => sum + overlapArea({ left: box.left - 4, right: box.right + 4, top: box.top - 6, bottom: box.bottom + 6 }, other), 0) * 15 +
        content.reduce((sum, other) => sum + overlapArea(box, other), 0) * 10;
      if (!best || cost < best.cost) best = { place, cost };
    }
    tag.dataset.place = best.place;
    // Slide back in if it still runs past a side edge.
    const box = tag.getBoundingClientRect();
    const shift = box.left < page.left + 2 ? page.left + 2 - box.left : box.right > page.right - 2 ? page.right - 2 - box.right : 0;
    if (shift) tag.style.transform = `translateX(${shift}px)`;
    placed.push(tag.getBoundingClientRect());
  }
}

// Draw one side's marks. `side` is "before" or "after"; `recorded` is what
// record() returned for that window, and `other` what it returned for the
// other one (needed for word marks and the old padding and gap).
function draw(targetWindow, result, side, recorded, other, options = {}) {
  // Value tags go on the newer side only; the older side keeps its outline.
  // "Removed" is the one tag the older side carries. options.tags = false
  // draws no tags at all.
  const tags = options.tags !== false;
  // A tag can hang below the last element, so the layer gets a little room.
  const root = overlayRoot(targetWindow, tags ? 30 : 0);
  // Shown smaller than life, lines are drawn thicker so they come out the same.
  if (options.scale && options.scale < 1) root.style.setProperty("--critter-line", (1 / options.scale).toFixed(2) + "px");
  const document = targetWindow.document;
  // Things removed in a run (a column's cells, a row of chips) carry one
  // "Removed" tag, on the first: the rest touch it and are outlined the same.
  const untagged = new Set();
  const gone = result.changes.filter((change) => change.kind === "removed" && change.beforeRect && !change.consequence);
  const near = (a, b) => Math.abs(a - b) <= 2;
  gone.forEach((change, index) => {
    const rect = change.beforeRect;
    if (gone.slice(0, index).some((earlier) => {
      const other = earlier.beforeRect;
      const column = near(other.x, rect.x) && near(other.width, rect.width) && rect.y - (other.y + other.height) <= 24 && rect.y >= other.y;
      const row = near(other.y, rect.y) && near(other.height, rect.height) && rect.x - (other.x + other.width) <= 24 && rect.x >= other.x;
      return column || row;
    })) untagged.add(change.n);
  });
  for (const change of result.changes) {
    const rect = side === "before" ? change.beforeRect : change.afterRect;
    // What only moved because something else changed is not marked.
    if (!rect || change.consequence) continue;
    const own = recorded && recorded.elements.get(side === "before" ? change.beforeId : change.afterId);
    const opposite = other && other.elements.get(side === "before" ? change.afterId : change.beforeId);
    const properties = (change.details || []).map((detail) => detail.property);
    const bands = options.bands === true;
    const drawn = properties.some((property) => property === "Text" || (bands && ["Padding", "Gap"].includes(property)));
    try {
      if (bands && own && properties.includes("Padding")) drawPadding(root, own, side === "after" ? opposite : null);
      if (bands && own && properties.includes("Gap")) drawGap(root, own, side === "after" ? opposite : null);
      if (own && opposite && properties.includes("Text")) {
        const beforeElement = side === "before" ? own : opposite;
        const afterElement = side === "before" ? opposite : own;
        const { removed, added } = wordMarks(ownWords(beforeElement), ownWords(afterElement));
        if (side === "after") markWords(root, own, added, { background: PALETTE.added.tint, borderBottom: "2px solid " + markInk(own, "after"), borderRadius: "2px" }, false);
        else markWords(root, own, removed, { background: PALETTE.removed.tint, borderRadius: "2px" }, true);
      }
      // options.words = "whole": what was added or removed is marked on its words too.
      if (options.words === "whole" && own && change.kind === (side === "after" ? "added" : "removed")) markAll(root, own, side);
    } catch {}
    const bounds = textBounds(own, rect);
    const marker = document.createElement("div");
    marker.className = "critter-wash";
    marker.dataset.kind = change.kind;
    marker.dataset.change = String(change.n);
    if (drawn) marker.dataset.drawn = "true";
    // options.outlines = false keeps this side to its word marks and what was
    // added or removed, for when the other side carries the explanation.
    const plain = options.outlines === false && change.kind !== "added" && change.kind !== "removed";
    if (plain && change.move && side === "before") marker.dataset.kind = "was-here";
    else if (plain || change.partOf || change.unmarked) marker.dataset.drawn = "true";
    else if (valueDetails(change).length) marker.dataset.values = "true";
    // The outline follows the element's own corners.
    if (own && change.kind !== "removed" && Math.abs(bounds.width - rect.width) < 1 && Math.abs(bounds.height - rect.height) < 1) {
      const radius = parseFloat(targetWindow.getComputedStyle(own).borderTopLeftRadius) || 0;
      marker.style.borderRadius = Math.min(radius + 4, (bounds.height + 8) / 2) + "px";
    }
    // An outline around other changes is context, so it is drawn lighter.
    if (!drawn && !plain && result.changes.some((other) => {
      const inner = side === "before" ? other.beforeRect : other.afterRect;
      return other !== change && inner && inner.x >= rect.x - 1 && inner.y >= rect.y - 1 &&
        inner.x + inner.width <= rect.x + rect.width + 1 && inner.y + inner.height <= rect.y + rect.height + 1 &&
        inner.width * inner.height < rect.width * rect.height;
    })) marker.dataset.container = "true";
    Object.assign(marker.style, {
      left: bounds.x + targetWindow.scrollX - 4 + "px", top: bounds.y + targetWindow.scrollY - 4 + "px",
      width: bounds.width + 8 + "px", height: bounds.height + 8 + "px",
    });
    const wantsTag = tags && (side === "after" ? change.kind !== "removed" : change.kind === "removed" && !untagged.has(change.n));
    const tag = wantsTag ? tagFor(document, change) : null;
    if (tag) marker.appendChild(tag);
    root.appendChild(marker);
  }
  if (tags) placeTags(root, recorded);
  return root;
}

// A drawing that carries words (a chart, a plan, a diagram) is read part by part.
function record(targetWindow, maxRecords) {
  return collectSemanticRecords(targetWindow, maxRecords, { drawings: true });
}

function describeElement(recorded, id) {
  const entry = id && recorded.records.find((item) => item.id === id);
  if (!entry) return undefined;
  const element = recorded.elements ? recorded.elements.get(id) : null;
  const text = element ? ownWords(element) || entry.identity.subtreeText : entry.identity.subtreeText;
  const name = entry.identity.tag + (entry.identity.elementId ? "#" + entry.identity.elementId : entry.identity.classes.length ? "." + entry.identity.classes[0] : "");
  return {
    name,
    tag: entry.identity.tag,
    ...(entry.identity.elementId ? { id: entry.identity.elementId } : {}),
    ...(entry.identity.classes.length ? { classes: entry.identity.classes.slice(0, 4) } : {}),
    text: text.length > 160 ? text.slice(0, 159) + "…" : text,
    ownText: Boolean(element && ownWords(element)),
    ...(!(element && ownWords(element)) && !(entry.identity.classes.length || entry.identity.elementId) && insideOfEntry(recorded, entry) ? { inside: insideOfEntry(recorded, entry) } : {}),
    // With no words of its own, what it sits in tells it from its twins.
    ...(text ? {} : (() => {
      const parent = recorded.records.find((item) => item.id === entry.parentId);
      const around = parent ? parent.identity.subtreeText : "";
      return around ? { within: around.length > 60 ? around.slice(0, 59).replace(/[\ud800-\udbff]$/, "") + "…" : around } : {};
    })()),
  };
}

// The name of the nearest thing around an element that has a name of its own.
function insideOfEntry(recorded, start) {
  let entry = start;
  for (let step = 0; entry && entry.parentId && step < 4; step += 1) {
    entry = recorded.records.find((item) => item.id === entry.parentId);
    if (!entry) break;
    const identity = entry.identity;
    const name = nameOf({ tag: identity.tag, id: identity.elementId, classes: identity.classes, ownText: false, text: "" });
    if (name && name !== "Box" && name !== "Text" && name !== "Page") return name;
  }
  return "";
}

// A four-sided value that changed on some sides is stated as those sides
// alone, with their names; the full values stay under `allSides`.
const SIDE_NAMES = ["top", "right", "bottom", "left"];
function fourSides(parts) {
  return parts.length === 1 ? [parts[0], parts[0], parts[0], parts[0]] : parts.length === 2 ? [parts[0], parts[1], parts[0], parts[1]]
    : parts.length === 3 ? [parts[0], parts[1], parts[2], parts[1]] : parts.slice(0, 4);
}
function changedPart(detail) {
  if (detail.before === undefined || detail.after === undefined || detail.property === "Text") return detail;
  const parts = (value) => String(value).match(/[a-z]+\([^)]*\)|\S+/g) || [];
  let a = parts(detail.before);
  let b = parts(detail.after);
  const boxed = ["Padding", "Margin", "Border", "Border color"].includes(detail.property);
  if (boxed && a.length && b.length && (a.length > 1 || b.length > 1)) { a = fourSides(a); b = fourSides(b); }
  if (a.length !== b.length || a.length < 2) return detail;
  const differing = a.map((part, index) => index).filter((index) => a[index] !== b[index]);
  if (!differing.length) return detail;
  const unique = (values) => values.filter((value, index) => values.indexOf(value) === index).join(" ");
  if (differing.length === a.length) {
    // Every side changed: say it once if every side changed the same way.
    return boxed && unique(a).split(" ").length === 1 && unique(b).split(" ").length === 1 ? { ...detail, before: a[0], after: b[0] } : detail;
  }
  const key = differing.join("");
  const side = !boxed ? "" : key === "02" ? "top and bottom" : key === "13" ? "left and right" : differing.map((index) => SIDE_NAMES[index]).join(", ").replace(/, ([a-z]+)$/, " and $1");
  return { ...detail, ...(side ? { side, sides: differing } : {}), before: boxed ? unique(differing.map((index) => a[index])) : differing.map((index) => a[index]).join(" "),
    after: boxed ? unique(differing.map((index) => b[index])) : differing.map((index) => b[index]).join(" "), allSides: { before: detail.before, after: detail.after } };
}

// Values as written in the page's own style rules, for what a computed style
// cannot say: that a margin is auto, that someone set a height. Rules are
// read in order and the last one that matches wins, which ignores
// specificity, so this is used to explain a measured change, never alone.
const authoredRules = new WeakMap();
function authored(element, properties) {
  const out = {};
  try {
    const document = element.ownerDocument;
    if (!authoredRules.has(document)) {
      const rules = [];
      for (const sheet of document.styleSheets) {
        let list;
        try { list = sheet.cssRules; } catch { continue; }
        for (const rule of list) if (rule.selectorText && rule.style) rules.push(rule);
      }
      authoredRules.set(document, rules.length > 1500 ? [] : rules);
    }
    const take = (style) => { for (const property of properties) { const value = style.getPropertyValue(property); if (value) out[property] = value.trim(); } };
    for (const rule of authoredRules.get(document)) { try { if (element.matches(rule.selectorText)) take(rule.style); } catch {} }
    take(element.style);
  } catch {}
  return out;
}

// Changes the engine measures but does not put a value to: how text is set
// (case, alignment, underline, italic), how a container lays out its
// children, and a size someone wrote down.
const TEXT_EXTRAS = [["textTransform", "Case"], ["textAlign", "Alignment"], ["textDecorationLine", "Underline"], ["fontStyle", "Italic"]];
const BOX_EXTRAS = [["position", "Position"], ["flexDirection", "Direction"], ["justifyContent", "Justify"], ["alignItems", "Align items"]];
const SIZE_EXTRAS = [["height", "Height", "height"], ["min-height", "Min height", "height"], ["max-height", "Max height", "height"],
  ["width", "Width", "width"], ["min-width", "Min width", "width"], ["max-width", "Max width", "width"]];
function extraDetails(beforeElement, afterElement, beforeRect, afterRect, parents) {
  const details = [];
  try {
    const a = beforeElement.ownerDocument.defaultView.getComputedStyle(beforeElement);
    const b = afterElement.ownerDocument.defaultView.getComputedStyle(afterElement);
    const [parentA, parentB] = parents.map((parent) => parent ? parent.ownerDocument.defaultView.getComputedStyle(parent) : null);
    // A switch, tab or option that says it was turned on or off. The engine reads this from form controls only.
    for (const [name, on, off] of [["aria-checked", "Now on", "Now off"], ["aria-selected", "Now selected", "No longer selected"]]) {
      const [was, now] = [beforeElement.getAttribute(name), afterElement.getAttribute(name)];
      if (was !== now && (was === "true" || now === "true")) details.push({ property: now === "true" ? on : off });
    }
    const tidy = (value) => String(value).replace("start", "left").replace("end", "right").replace("flex-", "");
    if (ownWords(beforeElement) && ownWords(afterElement)) {
      for (const [property, name] of TEXT_EXTRAS) {
        if (a[property] === b[property]) continue;
        // Inherited from a parent that changed the same way: the parent's to report.
        if (parentA && parentB && parentA[property] === a[property] && parentB[property] === b[property] && ownWords(parents[0]) && ownWords(parents[1])) continue;
        details.push({ property: name, before: tidy(a[property]), after: tidy(b[property]) });
      }
    }
    // What is typed in a field is not text of its own, so the engine does not look at its lettering.
    if (/^(INPUT|SELECT|TEXTAREA)$/.test(beforeElement.tagName) && !/^(checkbox|radio|range|color|file|hidden)$/.test(afterElement.type || "")) {
      for (const [property, name] of [["fontSize", "Font size"], ["fontWeight", "Weight"], ["color", "Text color"]]) if (a[property] !== b[property]) details.push({ property: name, before: a[property].replace(/px$/, ""), after: b[property], ...(name === "Text color" ? { color: true } : {}) });
    }
    const lays = (style) => /flex|grid/.test(style.display);
    for (const [property, name] of BOX_EXTRAS) {
      if (a[property] === b[property] || (property !== "position" && !lays(a) && !lays(b))) continue;
      details.push({ property: name, before: tidy(a[property]), after: tidy(b[property]) });
    }
    const names = SIZE_EXTRAS.map((item) => item[0]);
    const [wroteA, wroteB] = [authored(beforeElement, names), authored(afterElement, names)];
    for (const [property, name, axis] of SIZE_EXTRAS) {
      if ((wroteA[property] || "") === (wroteB[property] || "") || Math.abs(beforeRect[axis] - afterRect[axis]) < 1) continue;
      details.push({ property: name, before: wroteA[property] || "not set", after: wroteB[property] || "not set" });
    }
    // The engine looks at a margin when the element itself moves, so the space under or after something,
    // which moves only its neighbours, is found here. Written values decide: a margin in em follows the type.
    const edges = ["margin-top", "margin-right", "margin-bottom", "margin-left"];
    const [spaceA, spaceB] = [authored(beforeElement, edges), authored(afterElement, edges)];
    const zero = (value) => (!value || /^0[a-z%]*$/.test(value) ? "0" : value);
    if (a.margin !== b.margin && edges.some((edge) => zero(spaceA[edge]) !== zero(spaceB[edge]) && spaceA[edge] !== "auto" && spaceB[edge] !== "auto")) details.push(changedPart({ property: "Margin", before: a.margin, after: b.margin }));
    // A shape in a drawing is as large as its own numbers make it. Words and groups are as large as what is in them.
    if (beforeElement.ownerSVGElement && afterElement.ownerSVGElement && !/^(text|tspan|g|a|svg)$/i.test(afterElement.tagName)) {
      for (const [axis, name] of [["width", "Width"], ["height", "Height"]]) {
        if (Math.abs(beforeRect[axis] - afterRect[axis]) > 2) details.push({ property: name, before: String(Math.round(beforeRect[axis])), after: String(Math.round(afterRect[axis])) });
      }
    }
  } catch {}
  return details;
}

// Things the engine sees change and puts no value to, or does not look at, that a
// person can see: how heavy a shadow is, how a border is drawn, a gradient's
// colours, a filter, a clip, a turn or a nudge, what the style sheet draws before
// and after an element, and a field's placeholder.
const shadowText = (value) => {
  if (!value || value === "none") return "none";
  const first = value.split(/,(?![^(]*\))/)[0];
  const colour = (first.match(/[a-z]+\([^)]*\)|#[0-9a-f]+/i) || [""])[0];
  const alpha = /^rgba\(.*,\s*([\d.]+)\)$/.exec(colour);
  const lengths = first.replace(colour, "").trim().split(/\s+/).filter((part) => /^-?[\d.]+px$/.test(part)).map((part) => String(Math.round(parseFloat(part) * 10) / 10));
  // Offset down, then blur, then how strong it is: "12 / 32, 35%".
  return `${lengths[1]} / ${lengths[2]}, ${Math.round((alpha ? Number(alpha[1]) : 1) * 100)}%`;
};
const drawnBy = (element, pseudo) => {
  const style = element.ownerDocument.defaultView.getComputedStyle(element, pseudo);
  const none = !style || style.content === "none" || style.content === "normal";
  const words = none ? "" : (/^"((?:[^"\\]|\\.)*)"/.exec(style.content) || ["", ""])[1].trim();
  return { none, words, image: none ? "" : style.content };
};
function visualDetails(beforeElement, afterElement) {
  const details = [];
  const add = (property, before, after, more) => details.push({ property, before, after, ...more });
  try {
    const a = beforeElement.ownerDocument.defaultView.getComputedStyle(beforeElement);
    const b = afterElement.ownerDocument.defaultView.getComputedStyle(afterElement);
    if (a.boxShadow !== b.boxShadow && a.boxShadow !== "none" && b.boxShadow !== "none") {
      const [from, to] = [shadowText(a.boxShadow), shadowText(b.boxShadow)];
      // The same numbers with another colour or a further layer: say that it changed.
      if (from === to) details.push({ property: "Shadow changed" }); else add("Shadow", from, to);
    }
    const sides = ["Top", "Right", "Bottom", "Left"];
    const line = (style) => [...new Set(sides.filter((side) => parseFloat(style[`border${side}Width`]) > 0).map((side) => style[`border${side}Style`]))].join(" ");
    if (line(a) && line(b) && line(a) !== line(b)) add("Border style", line(a), line(b));
    const gradient = (style) => (/gradient/.test(style.backgroundImage) ? { css: style.backgroundImage, stops: (style.backgroundImage.match(/rgba?\([^)]*\)|#[0-9a-f]{3,8}\b/gi) || []).map(colourOf) } : null);
    const [was, now] = [gradient(a), gradient(b)];
    // To or from a flat colour is told with the background, further on.
    if (was && now && was.css !== now.css) add("Background", "gradient", "gradient", { color: true, beforeGradient: was, afterGradient: now });
    if (a.filter !== b.filter) add("Filter", a.filter, b.filter);
    if (a.backdropFilter !== b.backdropFilter) add("Backdrop filter", a.backdropFilter || "none", b.backdropFilter || "none");
    if (a.mixBlendMode !== b.mixBlendMode) add("Blend", a.mixBlendMode, b.mixBlendMode);
    if (a.clipPath !== b.clipPath) add("Clip", a.clipPath, b.clipPath);
    if (!beforeElement.ownerSVGElement && !afterElement.ownerSVGElement) {
      // A distance written as a share of the element's size moves when the size does, so only what someone wrote counts.
      const names = ["transform", "translate", "rotate", "scale"];
      const [wroteA, wroteB] = [authored(beforeElement, names), authored(afterElement, names)];
      const wrote = names.some((name) => (wroteA[name] || "none") !== (wroteB[name] || "none"));
      const set = (style) => names.map((name) => style[name]).join("|");
      if (wrote && set(a) !== set(b)) {
        const read = (style, view) => {
          const box = new view.DOMMatrix(style.transform === "none" ? "" : style.transform);
          const degrees = (value) => { const turn = /^(-?[\d.e+-]+)deg$/.exec(value || ""); return turn ? Number(turn[1]) : 0; };
          const [x = 0, y = 0] = style.translate && style.translate !== "none" ? style.translate.split(" ").map(parseFloat) : [];
          return { turn: Math.round(Math.atan2(box.b, box.a) * 180 / Math.PI + degrees(style.rotate)), size: Math.round(Math.hypot(box.a, box.b) * (style.scale && style.scale !== "none" ? parseFloat(style.scale) : 1) * 100),
            x: Math.round(box.e + (x || 0)), y: Math.round(box.f + (y || 0)) };
        };
        const [from, to] = [read(a, beforeElement.ownerDocument.defaultView), read(b, afterElement.ownerDocument.defaultView)];
        const count = details.length;
        if (from.turn !== to.turn) add("Rotation", from.turn + "°", to.turn + "°");
        if (from.size !== to.size) add("Scale", from.size + "%", to.size + "%");
        const way = (at) => [at.y && Math.abs(at.y) + (at.y < 0 ? " up" : " down"), at.x && Math.abs(at.x) + (at.x < 0 ? " left" : " right")].filter(Boolean).join(", ") || "in place";
        if (way(from) !== way(to)) add("Nudged", way(from), way(to));
        if (details.length === count) details.push({ property: "Transform changed" });
      }
    }
    for (const [pseudo, name] of [["::before", "Drawn before it"], ["::after", "Drawn after it"]]) {
      const [from, to] = [drawnBy(beforeElement, pseudo), drawnBy(afterElement, pseudo)];
      const say = (mark) => (mark.none ? "none" : mark.words ? "“" + mark.words + "”" : "a shape");
      if (say(from) !== say(to)) add(name, say(from), say(to));
    }
    // Only a placeholder that shows: one behind a typed value cannot be seen.
    const hint = (element) => (/^(INPUT|TEXTAREA)$/.test(element.tagName) && !element.value ? element.getAttribute("placeholder") || "" : null);
    const [hintA, hintB] = [hint(beforeElement), hint(afterElement)];
    if (hintA !== null && hintB !== null && hintA !== hintB) add("Placeholder", hintA ? "“" + hintA + "”" : "none", hintB ? "“" + hintB + "”" : "none");
  } catch {}
  return details;
}

function hasAutoMargin(element) {
  return Object.values(authored(element, ["margin-top", "margin-right", "margin-bottom", "margin-left"])).includes("auto");
}

// A short name for an element or a group, from its words: its own, or its heading's.
function wordsFor(element, limit = 28) {
  if (!element) return "";
  const heading = ownWords(element) ? null : element.querySelector("h1, h2, h3, h4, h5, h6, legend, [role=heading], label, strong, b");
  const text = (ownWords(element) || (heading ? heading.textContent : element.textContent) || "").trim().replace(/\s+/g, " ");
  return text.length > limit ? text.slice(0, limit - 1).trimEnd() + "…" : text;
}

// The elements that changed place: among their siblings, or into another
// container. Order is read by eye (top to bottom, then left to right), so a
// reorder done in CSS counts and a shift caused by something else does not.
function findMoves(before, after, pairs) {
  const moves = new Map();
  const B = new Map(before.records.map((item) => [item.id, item]));
  const A = new Map(after.records.map((item) => [item.id, item]));
  const reverse = new Map([...pairs].map(([b, a]) => [a, b]));
  const children = (records) => { const map = new Map(); for (const item of records) { if (!item.parentId) continue; if (!map.has(item.parentId)) map.set(item.parentId, []); map.get(item.parentId).push(item); } return map; };
  const kidsB = children(before.records);
  const kidsA = children(after.records);
  const eye = (x, y) => {
    const overlap = Math.min(x.rect.y + x.rect.height, y.rect.y + y.rect.height) - Math.max(x.rect.y, y.rect.y);
    return overlap > Math.min(x.rect.height, y.rect.height) / 2 ? x.rect.x - y.rect.x : x.rect.y - y.rect.y;
  };
  const live = (recorded, id) => recorded.elements ? recorded.elements.get(id) : null;
  // The group a row belongs to is named by the nearest heading around it.
  const groupName = (recorded, id, map) => {
    for (let entry = map.get(id), step = 0; entry && step < 3; entry = map.get(entry.parentId), step += 1) {
      const element = live(recorded, entry.id);
      const heading = element && element.querySelector("h1, h2, h3, h4, h5, h6, legend, [role=heading]");
      if (heading && heading.textContent.trim()) return wordsFor(heading);
    }
    return "";
  };
  for (const [bId, aId] of pairs) {
    const [b, a] = [B.get(bId), A.get(aId)];
    if (!b || !a || !b.parentId || !a.parentId) continue;
    // Into another container: both containers exist on both sides.
    if (pairs.get(b.parentId) !== a.parentId && pairs.has(b.parentId) && reverse.has(a.parentId)) {
      const [from, to] = [groupName(before, b.parentId, B), groupName(after, a.parentId, A)];
      moves.set(aId, { beforeId: bId, text: from && to && from !== to ? "Moved from " + from + " to " + to : "Moved to another group" });
    }
  }
  // Out of a container that did not survive, into one that was there before and was not around it.
  for (const [bId, aId] of pairs) {
    const [b, a] = [B.get(bId), A.get(aId)];
    if (moves.has(aId) || !b || !a || !b.parentId || !a.parentId || pairs.has(b.parentId) || !reverse.has(a.parentId)) continue;
    let around = b.parentId;
    for (let step = 0; around && step < 40 && around !== reverse.get(a.parentId); step += 1) around = B.get(around) && B.get(around).parentId;
    if (around !== reverse.get(a.parentId)) moves.set(aId, { beforeId: bId, text: "Moved to another group" });
  }
  for (const [parentB, parentA] of pairs) {
    const left = (kidsB.get(parentB) || []).filter((item) => pairs.has(item.id) && A.get(pairs.get(item.id)).parentId === parentA).sort(eye).map((item) => pairs.get(item.id));
    if (left.length < 2 || left.length > 80) continue;
    const here = new Set(left);
    const right = (kidsA.get(parentA) || []).filter((item) => here.has(item.id)).sort(eye).map((item) => item.id);
    if (left.join("|") === right.join("|")) continue;
    // The longest run of children still in the same order stayed; the rest moved.
    const table = Array.from({ length: left.length + 1 }, () => new Array(right.length + 1).fill(0));
    for (let i = left.length - 1; i >= 0; i -= 1) for (let j = right.length - 1; j >= 0; j -= 1) table[i][j] = left[i] === right[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1]);
    const stayed = new Set();
    for (let i = 0, j = 0; i < left.length && j < right.length;) {
      // On a tie the one that came forward is the one that moved: "Privacy moved up", not "Notifications moved down".
      if (left[i] === right[j]) { stayed.add(left[i]); i += 1; j += 1; } else if (table[i + 1][j] > table[i][j + 1]) i += 1; else j += 1;
    }
    const all = (kidsA.get(parentA) || []).slice().sort(eye);
    for (const aId of right) {
      if (stayed.has(aId) || moves.has(aId)) continue;
      const [b, a] = [B.get(reverse.get(aId)), A.get(aId)];
      const [dx, dy] = [a.relativeRect.x - b.relativeRect.x, a.relativeRect.y - b.relativeRect.y];
      const way = Math.abs(dy) >= Math.abs(dx) ? (dy < 0 ? "up" : "down") : (dx < 0 ? "left" : "right");
      const previous = all[all.findIndex((item) => item.id === aId) - 1];
      const after_ = previous ? wordsFor(live(after, previous.id), 24) : "";
      moves.set(aId, { beforeId: reverse.get(aId), text: "Moved " + way + (previous ? (after_ ? ", now after “" + after_ + "”" : "") : ", now first") });
    }
  }
  return moves;
}

// A thing whose own words went, or that got its first, has no type on one side: "Font size 16 -> none" is no change of
// type, only the words again. Often they just moved into a <strong>.
const TYPE = ["Text color", "Font size", "Weight", "Font", "Font family", "Line height", "Letter spacing"];
function unspoken(detail) { return TYPE.includes(detail.property) && [detail.before, detail.after].some((value) => !value || value === "none"); }

// Compare two recordings. Returns plain data: every change with its kind,
// exact before and after values, and which element it is on.
function diff(before, after, viewport) {
  const size = viewport || { width: 1280, height: 800 };
  const summary = diffSemanticRecords(before.records, after.records, size, { each: true });
  // Recordings that were stored and loaded again have no live elements.
  const liveIn = (recorded) => (id) => (id && recorded.elements && recorded.elements.get(id)) || null;
  const [liveB, liveA] = [liveIn(before), liveIn(after)];
  const changes = summary.regions.map((region) => {
    const change = {
      n: 0,
      kind: region.kind,
      label: region.label,
      details: (region.details || []).filter((detail) => !unspoken(detail)).map(changedPart),
      ...(region.referenceId ? { before: describeElement(before, region.referenceId) } : {}),
      ...(region.candidateId ? { after: describeElement(after, region.candidateId) } : {}),
      beforeId: region.referenceId, afterId: region.candidateId,
      beforeRect: region.referenceRect, afterRect: region.candidateRect,
    };
    const [beforeElement, afterElement] = [liveB(region.referenceId), liveA(region.candidateId)];
    if (beforeElement && afterElement && change.details.some((detail) => detail.property === "Text")) {
      const marks = wordMarks(ownWords(beforeElement), ownWords(afterElement));
      const runs = (words, indices) => {
        const out = [];
        indices.forEach((value, position) => {
          if (position && indices[position - 1] === value - 1) out[out.length - 1] += " " + words[value];
          else out.push(words[value]);
        });
        return out;
      };
      change.words = { removed: runs(marks.a, marks.removed), added: runs(marks.b, marks.added), kept: marks.kept, ...(marks.rewritten ? { rewritten: true } : {}) };
    }
    return change;
  });

  // What the engine has no value for, and what changed place.
  let readable = false;
  if (before.elements && after.elements) {
    const pairs = matchRecords(before.records, after.records).pairs;
    const moves = findMoves(before, after, pairs);
    const [recordB, recordA] = [new Map(before.records.map((item) => [item.id, item])), new Map(after.records.map((item) => [item.id, item]))];
    const byAfter = new Map(changes.filter((change) => change.afterId).map((change) => [change.afterId, change]));
    const layoutNames = [...BOX_EXTRAS, ...SIZE_EXTRAS].map((item) => item[1]).concat("Margin");
    for (const [bId, aId] of pairs.size <= 4000 ? pairs : []) {
      const [beforeElement, afterElement] = [liveB(bId), liveA(aId)];
      if (!beforeElement || !afterElement) continue;
      const [b, a] = [recordB.get(bId), recordA.get(aId)];
      const extra = extraDetails(beforeElement, afterElement, b.rect, a.rect, [liveB(b.parentId), liveA(a.parentId)]);
      extra.push(...visualDetails(beforeElement, afterElement));
      const move = moves.get(aId);
      let change = byAfter.get(aId);
      if (change && change.details.some((detail) => detail.property === "Margin")) extra.splice(0, extra.length, ...extra.filter((detail) => detail.property !== "Margin"));
      if (!extra.length && !move) continue;
      if (!change) {
        change = { n: 0, kind: move || extra.some((detail) => layoutNames.includes(detail.property)) ? "layout" : "appearance", label: move ? "Moved" : "Changed", details: [],
          before: describeElement(before, bId), after: describeElement(after, aId), beforeId: bId, afterId: aId, beforeRect: b.rect, afterRect: a.rect };
        changes.push(change);
        byAfter.set(aId, change);
      }
      // A size someone wrote down replaces the measured box size.
      if (extra.some((detail) => SIZE_EXTRAS.some((item) => item[1] === detail.property))) change.details = change.details.filter((detail) => detail.property !== "Size");
      // A gradient that became another one: the engine has it as a flat colour, or not at all.
      if (extra.some((detail) => detail.beforeGradient && detail.afterGradient)) change.details = change.details.filter((detail) => detail.property !== "Background" && detail.property !== "Background image");
      // What a control now says about itself comes before how it looks.
      const says = extra.filter((detail) => /^(Now on|Now off|Now selected|No longer selected)$/.test(detail.property));
      change.details.unshift(...says);
      change.details.push(...extra.filter((detail) => !says.includes(detail)));
      if (move) change.move = { text: move.text };
    }
    // The same content under another tag (an h3 that became an h2, a p that became a div) is the same
    // thing. Trees are matched by tag first, so it arrives here as gone and come: join it up, and say
    // only what looks different. The same goes for a drawing whose markup changed and look did not.
    {
      const LOOKS = [["color", "Text colour", true], ["fontSize", "Font size"], ["fontWeight", "Weight"], ["fontStyle", "Style"], ["fontFamily", "Font"], ["lineHeight", "Line height"], ["letterSpacing", "Letter spacing"], ["textAlign", "Text align"],
        ["textTransform", "Case"], ["textDecorationLine", "Decoration"], ["backgroundColor", "Background", true], ["backgroundImage", "Background image"], ["borderRadius", "Radius"], ["border", "Border"], ["padding", "Padding"], ["boxShadow", "Shadow"], ["opacity", "Opacity"]];
      const looks = (beforeElement, afterElement) => {
        const [a, b] = [beforeElement, afterElement].map((element) => element.ownerDocument.defaultView.getComputedStyle(element));
        return LOOKS.filter(([name]) => a[name] !== b[name]).map(([name, property, color]) => ({ property, before: a[name], after: b[name], ...(color ? { color: true } : {}) }));
      };
      const inside = (element) => element.innerHTML.replace(/\s+/g, " ").trim();
      const drop = new Set();
      const gone = changes.filter((change) => change.kind === "removed" && liveB(change.beforeId));
      const come = changes.filter((change) => change.kind === "added" && liveA(change.afterId));
      for (const removed of gone) {
        const was = liveB(removed.beforeId);
        const same = (change, live, id) => live(change[id]).tagName !== was.tagName && inside(live(change[id])) === inside(was);
        if (!inside(was)) continue;
        const [mine, theirs] = [gone.filter((change) => inside(liveB(change.beforeId)) === inside(was)), come.filter((change) => same(change, liveA, "afterId"))];
        if (mine.length !== 1 || theirs.length !== 1) continue;
        const added = theirs[0];
        const [b, a] = [recordB.get(removed.beforeId), recordA.get(added.afterId)];
        if (!b || !a || (b.parentId && a.parentId && pairs.has(b.parentId) && pairs.get(b.parentId) !== a.parentId)) continue;
        drop.add(removed).add(added);
        const details = looks(was, liveA(added.afterId));
        if (details.length) changes.push({ n: 0, kind: "appearance", label: "Changed", details, before: removed.before, after: added.after, beforeId: removed.beforeId, afterId: added.afterId, beforeRect: removed.beforeRect, afterRect: added.afterRect });
      }
      const drawn = (element) => {
        const copy = element.cloneNode(true);
        for (const part of [copy, ...copy.querySelectorAll("*")]) for (const { name } of [...part.attributes]) if (/^(class|id|role|focusable|tabindex|aria-.*|data-.*)$/.test(name)) part.removeAttribute(name);
        const paint = [element, ...element.querySelectorAll("*")].map((part) => { const style = part.ownerDocument.defaultView.getComputedStyle(part); return [style.fill, style.stroke, style.strokeWidth, style.opacity, style.display, style.transform, style.width, style.height].join("|"); });
        return copy.outerHTML.replace(/\s+/g, " ") + paint.join(";");
      };
      for (const change of changes) {
        const [was, now] = [liveB(change.beforeId), liveA(change.afterId)];
        if (!was || !now || change.move || String(was.tagName).toLowerCase() !== "svg" || String(now.tagName).toLowerCase() !== "svg") continue;
        if (change.details.every((detail) => detail.unnamed || /redrawn/i.test(detail.property)) && drawn(was) === drawn(now)) drop.add(change);
      }
      if (drop.size) changes.splice(0, changes.length, ...changes.filter((change) => !drop.has(change)));
    }
    // One short piece of text gone and one arrived, the same kind of element
    // under the same parent, and no other candidate: it was replaced, which
    // reads better as one change than as a removal and an addition.
    {
      const kindOf = (record) => [record.identity.tag, ...record.identity.classes].join(".");
      const gone = changes.filter((change) => change.kind === "removed" && change.before && change.before.ownText && change.before.text.length <= 40 && recordB.get(change.beforeId));
      const come = changes.filter((change) => change.kind === "added" && change.after && change.after.ownText && change.after.text.length <= 40 && recordA.get(change.afterId));
      for (const removed of gone) {
        const b = recordB.get(removed.beforeId);
        const parent = pairs.get(b.parentId);
        if (!parent) continue;
        const twins = (list, records, id, key, where) => list.filter((change) => { const record = records.get(change[id]); return record.parentId === where && kindOf(record) === key; });
        const [mine, theirs] = [twins(gone, recordB, "beforeId", kindOf(b), b.parentId), twins(come, recordA, "afterId", kindOf(b), parent)];
        if (mine.length !== 1 || theirs.length !== 1 || !changes.includes(theirs[0])) continue;
        const added = theirs[0];
        changes.splice(changes.indexOf(added), 1);
        come.splice(come.indexOf(added), 1);
        Object.assign(removed, { kind: "content", label: "Replaced", replaced: true, after: added.after, afterId: added.afterId, afterRect: added.afterRect,
          details: [{ property: "Text", before: "“" + removed.before.text + "”", after: "“" + added.after.text + "”" }],
          words: { removed: [removed.before.text], added: [added.after.text], kept: 0 } });
      }
    }
    const anyone = changes.map((change) => liveA(change.afterId) || liveB(change.beforeId)).find(Boolean);
    readable = Boolean(anyone && (authored(anyone, []), (authoredRules.get(anyone.ownerDocument) || []).length));
  }

  const [everyB, everyA] = [new Map(before.records.map((item) => [item.id, item])), new Map(after.records.map((item) => [item.id, item]))];
  changes.forEach((change, index) => {
    change.n = index + 1;
    const [beforeElement, afterElement] = [liveB(change.beforeId), liveA(change.afterId)];
    // A line height that scaled with the font size was not edited; it followed.
    const fontSize = change.details.find((detail) => detail.property === "Font size");
    const leading = change.details.find((detail) => detail.property === "Line height");
    if (fontSize && leading) {
      const ratio = (detail) => parseFloat(detail.after) / parseFloat(detail.before);
      if (Math.abs(ratio(fontSize) - ratio(leading)) < 0.02) leading.follows = "Font size";
    }
    const spacing = change.details.find((detail) => detail.property === "Letter spacing");
    if (fontSize && spacing) {
      const ratio = (detail) => parseFloat(detail.after) / parseFloat(detail.before);
      if (Math.abs(ratio(fontSize) - ratio(spacing)) < 0.02) spacing.follows = "Font size";
    }
    // An auto margin takes up whatever room there is: it changes when anything does.
    const margin = change.details.find((detail) => detail.property === "Margin");
    if (margin && [beforeElement, afterElement].some((element) => element && hasAutoMargin(element))) margin.follows = "an auto margin";
    // A border that appeared on one side: its colour is that side's colour.
    const border = change.details.find((detail) => detail.property === "Border" && detail.sides);
    const borderColour = change.details.find((detail) => detail.property === "Border color");
    if (border && borderColour && !String(borderColour.before || "").trim()) {
      const all = fourSides(String(borderColour.after).match(/[a-z]+\([^)]*\)|\S+/g) || []);
      if (all.length === 4) Object.assign(borderColour, { allSides: { before: borderColour.before, after: borderColour.after }, before: "none", after: all[border.sides[0]], side: border.side });
    }
    // A flat colour that became a gradient, or the reverse, is one change to the background.
    const image = change.details.find((detail) => detail.property === "Background image");
    if (image && /gradient/.test(String(image.before) + String(image.after))) {
      const gradient = (element) => {
        try {
          const css = element.ownerDocument.defaultView.getComputedStyle(element).backgroundImage;
          return /gradient/.test(css) ? { css, stops: (css.match(/rgba?\([^)]*\)|#[0-9a-f]{3,8}\b/gi) || []).map(colourOf) } : null;
        } catch { return null; }
      };
      const [was, now] = [beforeElement && gradient(beforeElement), afterElement && gradient(afterElement)];
      const flat = change.details.find((detail) => detail.property === "Background");
      const merged = { property: "Background", color: true, before: was ? "gradient" : flat ? flat.before : "none", after: now ? "gradient" : flat ? flat.after : "none",
        ...(was ? { beforeGradient: was } : {}), ...(now ? { afterGradient: now } : {}) };
      change.details = [merged, ...change.details.filter((detail) => detail !== image && detail !== flat)];
    }
    // A part of a drawing is where its coordinates put it: nothing pushes it. So a shift of its own is a move,
    // unless the shape that holds it changed size, which carries its label along.
    const drawingOf = (element) => { if (!element || !element.ownerSVGElement) return null; let root = element.ownerSVGElement; while (root.ownerSVGElement) root = root.ownerSVGElement; return root; };
    const [rootB, rootA] = [drawingOf(beforeElement), drawingOf(afterElement)];
    if (rootB && rootA && change.beforeRect && change.afterRect) {
      const [b, a] = [change.beforeRect, change.afterRect];
      const [originB, originA] = [rootB.getBoundingClientRect(), rootA.getBoundingClientRect()];
      // Words are anchored at their start, middle or end: the edge that moved least is the one that says.
      const least = (...deltas) => deltas.reduce((best, delta) => (Math.abs(delta) < Math.abs(best) ? delta : best));
      const [x0, y0] = [(a.x - originA.left) - (b.x - originB.left), (a.y - originA.top) - (b.y - originB.top)];
      const [dx, dy] = [least(x0, x0 + (a.width - b.width) / 2, x0 + a.width - b.width), least(y0, y0 + (a.height - b.height) / 2, y0 + a.height - b.height)];
      change.details = change.details.filter((detail) => detail.property !== "Size");
      const sized = change.details.some((detail) => detail.property === "Width" || detail.property === "Height");
      const [holderB, holderA] = [everyB.get((everyB.get(change.beforeId) || {}).parentId), everyA.get((everyA.get(change.afterId) || {}).parentId)];
      const carried = holderB && holderA && (Math.abs(holderA.rect.width - holderB.rect.width) > 2 || Math.abs(holderA.rect.height - holderB.rect.height) > 2);
      if (!(change.move && /^Moved from /.test(change.move.text))) {
        // One that changed its place in the order of its neighbours was put somewhere else. One that kept it slid.
        const reordered = Boolean(change.move);
        delete change.move;
        if (!sized && !carried && (Math.abs(dx) > 2 || Math.abs(dy) > 2)) {
          change.move = { text: "Moved " + (Math.abs(dy) >= Math.abs(dx) ? (dy < 0 ? "up" : "down") : (dx < 0 ? "left" : "right")) };
          if (!reordered) change.slid = rootA;
        }
      }
    }
    // The engine saw this change and nothing above could say what it was. Say that much: a picture that
    // counts no changes when one was seen is worse than one that cannot name it.
    if (change.before && change.after && !change.move && !change.details.length && change.kind !== "layout") change.details.push({ property: change.label, unnamed: true });
    // It moved or changed size and nothing of its own explains why: something
    // else pushed it. It stays in the data, and is not marked or noted.
    // A box size nobody wrote down is the result of something else.
    if (readable) for (const detail of change.details) if (detail.property === "Size") detail.follows = "the layout";
    if (change.kind === "layout" && !change.move && !change.details.some((detail) => detail.property === "Text") && !valueDetails(change).length) change.consequence = true;
  });

  // A drawing where many parts slid without changing their order was laid out again (a fifth bar squeezes the
  // other four along). Those slides follow from that. A few parts sliding are moves someone made.
  {
    const slides = new Map();
    for (const change of changes) if (change.slid) slides.set(change.slid, [...(slides.get(change.slid) || []), change]);
    for (const [root, list] of slides) {
      const parts = after.records.filter((item) => { const element = liveIn(after)(item.id); return element && element.ownerSVGElement && root.contains(element); }).length;
      const only = list.filter((change) => !change.details.length);
      if (list.length > Math.max(3, parts / 4)) for (const change of only) { delete change.move; change.consequence = true; }
    }
    for (const change of changes) delete change.slid;
  }

  // Numbers are handles, so they must not depend on anything that varies
  // from one screen to the next. Changes are numbered in the order their
  // elements come in the document; a removed element sits where it was. What
  // was only pushed about comes last: whether a sub-pixel shift counts can
  // differ between screens, and that must not renumber the real changes.
  {
    const [orderB, orderA] = [new Map(before.records.map((item, index) => [item.id, index])), new Map(after.records.map((item, index) => [item.id, index]))];
    const matched = new Map();
    for (const change of changes) if (change.beforeId && change.afterId) matched.set(change.beforeId, change.afterId);
    let pairs = null;
    try { pairs = matchRecords(before.records, after.records).pairs; } catch {}
    const place = (change) => {
      if (change.afterId && orderA.has(change.afterId)) return [orderA.get(change.afterId), 0, 0];
      // Removed: just after the nearest element before it that is still there.
      const at = orderB.get(change.beforeId) ?? 0;
      for (let index = at - 1; index >= 0; index -= 1) {
        const partner = (pairs && pairs.get(before.records[index].id)) || matched.get(before.records[index].id);
        if (partner && orderA.has(partner)) return [orderA.get(partner), 1, at];
      }
      return [-1, 1, at];
    };
    const placed = new Map(changes.map((change) => [change, [change.consequence ? 1 : 0, ...place(change)]]));
    changes.sort((x, y) => { const [a, b] = [placed.get(x), placed.get(y)]; return a[0] - b[0] || a[1] - b[1] || a[2] - b[2] || a[3] - b[3]; });
    changes.forEach((change, index) => { change.n = index + 1; });
  }

  // Text whose only change is its colour, on a surface whose own colour
  // changed, was recoloured to stay readable: it is part of that change.
  if (after.records) {
    const parentOf = new Map(after.records.map((item) => [item.id, item.parentId]));
    const light = (value) => {
      const hex = /^#([0-9a-f]{6})$/i.exec(colourOf(value));
      if (!hex) return null;
      const [r, g, b] = [0, 2, 4].map((at) => parseInt(hex[1].slice(at, at + 2), 16) / 255);
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const flipped = (change) => change.details.some((detail) => detail.property === "Background" && !detail.afterGradient && !detail.beforeGradient &&
      light(detail.before) !== null && light(detail.after) !== null && Math.abs(light(detail.before) - light(detail.after)) > 0.35);
    const surfaces = new Map(changes.filter((change) => change.afterId && flipped(change)).map((change) => [change.afterId, change]));
    for (const change of changes) {
      const measured = valueDetails(change);
      if (change.consequence || change.move || !change.afterId || !measured.length || !measured.every((detail) => detail.property === "Text color") || change.details.some((detail) => detail.property === "Text")) continue;
      for (let id = parentOf.get(change.afterId), step = 0; id && step < 4; id = parentOf.get(id), step += 1) {
        if (surfaces.has(id)) { change.partOf = surfaces.get(id).n; break; }
      }
    }
  }

  const shown = changes.filter((change) => !change.consequence);
  return {
    total: shown.length,
    ...(changes.length > shown.length ? { consequences: changes.length - shown.length } : {}),
    // Counted here, after what the engine listed has been joined up and set apart.
    counts: shown.reduce((tally, change) => ({ ...tally, [change.kind]: (tally[change.kind] || 0) + 1 }), {}),
    ...(summary.global ? { global: summary.global.label } : {}),
    changes,
    notes: notes({ changes }),
    truncated: Boolean(before.truncated || after.truncated),
    matched: summary.diagnostics.matched,
    elements: { before: summary.diagnostics.referenceRecords, after: summary.diagnostics.candidateRecords },
  };
}

// What a designer would call an element: "Button", "Card", "Heading".
const TAG_NAMES = { button: "Button", a: "Link", input: "Field", textarea: "Field", select: "Field", img: "Image", svg: "Icon", picture: "Image",
  video: "Video", canvas: "Canvas", ul: "List", ol: "List", li: "List item", table: "Table", tr: "Row", td: "Cell", th: "Cell", nav: "Navigation",
  header: "Header", footer: "Footer", form: "Form", label: "Label", p: "Paragraph", blockquote: "Quote", hr: "Divider", section: "Section", article: "Article",
  h1: "Heading", h2: "Heading", h3: "Heading", h4: "Heading", h5: "Heading", h6: "Heading", body: "Page", aside: "Sidebar", main: "Main area", dialog: "Dialog" };
const LAYOUT_WORDS = new Set(["flex", "grid", "block", "inline", "hidden", "relative", "absolute", "fixed", "sticky", "container", "wrapper", "inner", "outer",
  "root", "base", "item", "active", "selected", "disabled", "primary", "secondary", "small", "large", "left", "right", "center", "clearfix", "group"]);

const UI_NOUNS = new Set(["input", "field", "tab", "tabs", "badge", "pill", "tag", "chip", "card", "tile", "row", "toggle", "switch", "avatar", "banner", "notice",
  "alert", "tooltip", "modal", "menu", "header", "footer", "sidebar", "title", "subtitle", "label", "hint", "caption", "price", "link", "icon", "logo", "panel",
  "toolbar", "search", "checkbox", "radio", "dropdown", "select", "nav", "breadcrumb", "pagination", "progress", "table", "cell", "column", "heading", "hero"]);

// Developers' short forms, said in full.
const SHORT_NAMES = { cta: "Call to action", nav: "Navigation", img: "Image", illo: "Illustration", desc: "Description", col: "Column", cols: "Columns",
  hdr: "Header", ftr: "Footer", msg: "Message", btns: "Buttons", info: "Info", sec: "Section", pic: "Picture", avatar: "Avatar", ctas: "Actions" };

function nameOf(described) {
  if (!described) return "Element";
  const words = [described.id, ...(described.classes || [])].filter(Boolean)
    .map((value) => String(value).split(/__|--|_/)[0])
    .filter((value) => /^[A-Za-z][A-Za-z-]{2,23}$/.test(value) && !/^(?:[a-z]{1,4}|text|bg|font|items|justify|gap|min|max|rounded|border|shadow|flex|grid|col|row)-/.test(value) && !LAYOUT_WORDS.has(value.toLowerCase()));
  if (words.some((value) => /^(btn|button)$/i.test(value)) || (/^(a|button)$/.test(described.tag) && words.some((value) => /^cta$/i.test(value)))) return "Button";
  if (described.tag !== "div" && described.tag !== "span" && TAG_NAMES[described.tag]) return TAG_NAMES[described.tag];
  if (!words.length) return described.ownText ? "Text" : "Box";
  // A class name is the developer's word for it; the words on it are the
  // reader's. A class that is a plain interface noun is kept.
  if (described.ownText && described.text.length <= 24 && !UI_NOUNS.has(words[0].toLowerCase())) return "Text";
  const word = words[0].replace(/-/g, " ").replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase();
  if (SHORT_NAMES[word]) return SHORT_NAMES[word];
  return word[0].toUpperCase() + word.slice(1);
}

// The notes a picture carries beside it: one per element, or one for several
// elements that changed the same way. An agent can write its own over any of
// them: { notes: [{ changes: [3, 4], title?, say?, properties?, values? }], rest?: "hide" }.
// A written note names changes by their n and says what they mean in words.
// Nothing measured is lost to it: with no properties it carries every value
// of its elements under the words; with properties it is about those alone,
// and the other values of those elements keep a measured note of their own.
// values: false leaves out only the values the note names in properties.
function notes(result, written, options = {}) {
  const byNumber = new Map(result.changes.map((change) => [change.n, change]));
  const structural = (change) => change.kind === "added" || change.kind === "removed";
  const rowsOf = (change) => {
    if (structural(change) || change.consequence || change.partOf) return [];
    const recoloured = result.changes.filter((other) => other.partOf === change.n).length;
    const rows = valueDetails(change).map((detail) => ({ ...(detail.property === "Shadow" && (detail.before === "none" || detail.after === "none")
      ? { property: detail.before === "none" ? "Shadow added" : "Shadow removed" }
      : { property: detail.property, ...(detail.side ? { side: detail.side } : {}), before: detail.before, after: detail.after, ...(detail.color ? { color: true } : {}),
        ...(detail.beforeGradient ? { beforeGradient: detail.beforeGradient } : {}), ...(detail.afterGradient ? { afterGradient: detail.afterGradient } : {}) }), key: detail.property }));
    if (recoloured) rows.push({ property: "Text on it recoloured to match", key: "Text on it" });
    if (change.move) rows.unshift({ property: change.move.text, key: "Moved" });
    const copy = copyRow(change);
    if (copy) rows.unshift({ ...copy, key: "Text" });
    return rows;
  };
  const bare = ({ key, ...row }) => row;
  const sideOf = (change) => change.after ? "after" : "before";
  const out = [];
  // What written notes have taken, by change: "all", or the properties named.
  const claimed = new Map();
  const items = (written && written.notes) || [];
  const unknown = [...new Set(items.flatMap((item) => item.changes || []).filter((n) => !byNumber.has(Number(n))))];
  // A page opened on another screen can lack a change the notes were written
  // for. There the note is dropped and reported; anywhere else it is an error.
  if (unknown.length && options.missing !== "report") throw new Error("The notes file names changes that are not in this comparison: " + unknown.join(", ") + ". Numbers move when an input changes; read them from this run.");
  if (unknown.length) result.missing = unknown;
  for (const item of items) {
    const members = (item.changes || []).map((n) => byNumber.get(Number(n))).filter(Boolean);
    if (!members.length) continue;
    // Only a choice of close-up, in no words: the change keeps the annotation it was measured to have.
    if (item.closeUp !== undefined && !["title", "say", "ask", "properties", "values"].some((key) => item[key] !== undefined)) {
      result.closeUps = (result.closeUps || []).concat({ changes: members.map((change) => change.n), show: item.closeUp });
      continue;
    }
    const named = Array.isArray(item.properties) ? item.properties.map((name) => String(name).toLowerCase().replace("colour", "color")) : null;
    const rows = [];
    let unshown = 0;
    for (const change of members) {
      const mine = rowsOf(change).filter((row) => !named || named.includes(row.key.toLowerCase()));
      const before = claimed.get(change.n);
      claimed.set(change.n, !named || before === "all" ? "all" : new Set([...(before || []), ...mine.map((row) => row.key)]));
      if (item.values === false) { if (!named) unshown += mine.length; continue; }
      for (const row of mine.map(bare)) {
        if (!rows.some((other) => other.property === row.property && other.before === row.before && other.after === row.after)) rows.push(row);
      }
    }
    const names = [...new Set(members.map((change) => nameOf(change.after || change.before)))];
    const kinds = [...new Set(members.map((change) => structural(change) ? change.kind : "changed"))];
    out.push({
      kind: kinds.length === 1 ? kinds[0] : "changed",
      title: item.title !== undefined ? String(item.title) : names.length === 1 ? names[0] : "",
      ...(members.length > 1 && item.title === undefined && names.length === 1 ? { count: members.reduce((sum, change) => sum + (change.count || 1), 0) } : {}),
      // An "ask" from an older notes file is kept as part of the sentence.
      ...(item.say || item.ask ? { say: [item.say, item.ask].filter(Boolean).map(String).join(" ") } : {}),
      // Values left out without being named are counted, so the reader knows there is more.
      ...(unshown ? { unshown } : {}),
      rows, changes: members.map((change) => change.n), written: true,
      ...(item.closeUp !== undefined ? { closeUp: item.closeUp } : {}),
    });
  }
  if (!written || written.rest !== "hide") {
    const entries = [];
    for (const change of result.changes) {
      delete change.unmarked;
      const taken = claimed.get(change.n);
      if (taken === "all" || change.consequence || change.partOf) continue;
      const kind = structural(change) ? change.kind : "changed";
      const rows = rowsOf(change).filter((row) => !taken || !taken.has(row.key)).map(bare);
      if (!rows.length && (kind === "changed" || taken)) continue;
      entries.push({ change, kind, name: nameOf(change.after || change.before), rows });
    }

    // One value that changed the same way in many places is one decision (a
    // colour token, a corner radius), so it gets one note, not one per place.
    const signature = (row) => row.before === undefined || row.text ? null : (row.color ? "colour" : row.property + "|" + (row.side || "")) + "|" + row.before + "|" + row.after;
    const tally = new Map();
    for (const entry of entries) {
      for (const row of entry.rows) {
        const key = signature(row);
        if (!key) continue;
        if (!tally.has(key)) tally.set(key, { row, entries: [], properties: new Set() });
        const item = tally.get(key);
        if (!item.entries.includes(entry)) item.entries.push(entry);
        item.properties.add(row.property);
      }
    }
    const everywhere = [];
    for (const [key, item] of tally) {
      // Elements of one kind that changed identically are already one note.
      const same = JSON.stringify(item.entries[0].rows);
      const alike = item.entries.every((entry) => entry.name === item.entries[0].name && JSON.stringify(entry.rows) === same);
      if (item.entries.length < 3 || alike) continue;
      const names = new Map();
      for (const entry of item.entries) names.set(entry.name, (names.get(entry.name) || 0) + 1);
      const listed = [...names].sort((x, y) => y[1] - x[1]).map(([name, count]) => name + (count > 1 ? " ×" + count : ""));
      everywhere.push({ kind: "changed", title: item.properties.size === 1 ? [[...item.properties][0].replace("color", "colour"), item.row.side].filter(Boolean).join(" ") : "Colour", count: item.entries.length,
        on: names.size === 1 ? [...names.keys()][0] : listed.slice(0, 4).join(", ") + (listed.length > 4 ? " and " + (listed.length - 4) + " more" : ""),
        rows: [{ property: "", before: item.row.before, after: item.row.after, ...(item.row.color ? { color: true } : {}) }], changes: item.entries.map((entry) => entry.change.n), everywhere: true });
      for (const entry of item.entries) {
        entry.rows = entry.rows.filter((row) => signature(row) !== key);
        // Too many places to outline each: the note says where they are.
        if (item.entries.length > 8 && !entry.rows.length) entry.change.unmarked = true;
      }
    }
    out.push(...everywhere);

    const groups = new Map();
    for (const entry of entries) {
      if (!entry.rows.length && entry.kind === "changed") continue;
      // Copy is never the same change twice, even when two rewrites read alike here.
      const own = entry.rows.some((row) => row.text || row.property === "Copy rewritten") ? entry.change.n : "";
      const key = [sideOf(entry.change), entry.kind, entry.name, JSON.stringify(entry.rows), own].join("|");
      if (!groups.has(key)) groups.set(key, { kind: entry.kind, title: entry.name, rows: entry.rows, changes: [] });
      groups.get(key).changes.push(entry.change.n);
    }
    const mechanical = [...groups.values()];
    for (const note of mechanical) {
      if (note.changes.length > 1) note.count = note.changes.length;
      // Too many places to outline each, here too, unless a written note points at them.
      if (note.kind === "changed" && note.changes.length > 8) for (const n of note.changes) if (!claimed.has(n)) byNumber.get(n).unmarked = true;
      // Cells that came or went together with their header are a column.
      if (note.kind !== "changed" && note.title === "Cell" && note.changes.length > 1) {
        const header = note.changes.map((n) => byNumber.get(n)).map((change) => change.after || change.before).find((described) => described.tag === "th");
        if (header) { note.title = "Column"; note.quote = header.text; delete note.count; continue; }
      }
      // The words on an element say which one it is better than its kind does.
      const where = byNumber.get(note.changes[0]);
      const described = where.after || where.before;
      const hasCopy = note.rows.some((row) => row.text || row.property === "Copy rewritten");
      if (note.changes.length === 1 && described.ownText && described.text.length <= 28 && !hasCopy) note.quote = described.text;
      // Several pieces of text that changed alike are called by the first of them.
      else if (note.title === "Text" && described.ownText && described.text.length <= 28 && !hasCopy) note.quote = described.text;
      else if (!described.ownText && described.inside) note.inside = described.inside;
      if (note.title === "Text" && (note.quote || hasCopy)) note.title = "";
    }
    // Two notes with the same name and nothing else to tell them apart: the
    // first words inside say which. The same for anything that moved.
    for (const note of mechanical) {
      const moved = note.rows.some((row) => /^Moved/.test(row.property || ""));
      if (note.quote || note.count || !note.title || !(moved || mechanical.some((other) => other !== note && other.title === note.title && other.kind === note.kind))) continue;
      const described = byNumber.get(note.changes[0]).after || byNumber.get(note.changes[0]).before;
      const words = (described.text || described.within || "").split(" ").slice(0, 3).join(" ");
      if (words) note.quote = words.length > 24 ? words.slice(0, 23).replace(/[\ud800-\udbff]$/, "") + "…" : words + (words.length < (described.text || "").length ? "…" : "");
    }
    out.push(...mechanical);
  }
  return out;
}

// How a copy change reads in a note: both versions when they are short, the
// words that changed when they are not, and no quoting of a full rewrite
// (the marks on the text show it).
function copyRow(change) {
  const detail = (change.details || []).find((item) => item.property === "Text");
  if (!detail) return null;
  const short = (value, limit) => value.length > limit ? value.slice(0, limit - 1).replace(/[\ud800-\udbff]$/, "").trimEnd() + "…" : value;
  const whole = [change.before && change.before.ownText ? change.before.text : "", change.after && change.after.ownText ? change.after.text : ""];
  if (whole[0] && whole[1] && whole[0].length <= 44 && whole[1].length <= 44) return { property: "Copy", before: whole[0], after: whole[1], text: true };
  if (change.words && change.words.rewritten) return { property: "Copy rewritten" };
  if (change.words) return { property: "Copy", before: short(change.words.removed.join(" … "), 44), after: short(change.words.added.join(" … "), 44), text: true };
  const clean = (value) => String(value ?? "").replace(/^“|”$/g, "");
  return { property: "Copy", before: short(clean(detail.before), 44), after: short(clean(detail.after), 44), text: true };
}

// Record both windows, diff them and, unless told not to, draw the marks.
function compare(beforeWindow, afterWindow, options = {}) {
  clearMarks(beforeWindow);
  clearMarks(afterWindow);
  const before = record(beforeWindow, options.maxRecords);
  const after = record(afterWindow, options.maxRecords);
  const result = diff(before, after, { width: afterWindow.innerWidth, height: afterWindow.innerHeight });
  if (options.draw !== false) {
    draw(beforeWindow, result, "before", before, after, options);
    draw(afterWindow, result, "after", after, before, options);
  }
  return result;
}

// Wait until a window's page has loaded and its fonts and layout have settled.
async function settle(targetWindow) {
  const document = targetWindow.document;
  if (document.readyState !== "complete") await new Promise((resolve) => targetWindow.addEventListener("load", resolve, { once: true }));
  try {
    if (document.fonts?.ready) await Promise.race([document.fonts.ready, new Promise((resolve) => setTimeout(resolve, 2000))]);
  } catch {}
  await Promise.race([
    new Promise((resolve) => targetWindow.requestAnimationFrame(() => targetWindow.requestAnimationFrame(resolve))),
    new Promise((resolve) => setTimeout(resolve, 250)),
  ]);
}

globalThis.DiffAnything = { version: KIT_VERSION, record, diff, draw, compare, notes, settle, clear: clearMarks, palette: PALETTE, tidyValue, colourOf, wordRuns, engine: { matchRecords, diffSemanticRecords } };
