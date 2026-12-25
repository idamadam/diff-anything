#!/usr/bin/env node
// Writes two files into ../skills/diff-anything, each needing nothing else:
//   compare-template.html  the before and after page (compare-page.html)
//   kit.js                 the same parts as tags, for a page somebody else lays out (page.js, page.css)
// Both hold the engine (../skills/diff-anything/diff-anything.js) and are drawn with the same shared files: look.css,
// parts.js, effects.js, drawings.js and dress.js. Development only. Run after editing any of them.
//
//   node dev/build-template.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url)), read = (name) => readFileSync(join(here, name), "utf8");
const engine = read("../skills/diff-anything/diff-anything.js");
// Script inside a page must not be able to close its own tag.
const safe = (code) => code.replace(/<\/(script)/gi, "<\\/$1");
const fill = (from, slots) => {
  let text = read(from);
  for (const [mark, value] of Object.entries(slots)) { if (text.split(mark).length !== 2) throw new Error(`${from} must hold ${mark.trim()} exactly once.`); text = text.split(mark).join(value); }
  return text;
};
const write = (name, text) => { writeFileSync(join(here, "../skills/diff-anything", name), text); console.log(`Wrote ${name} (${(text.length / 1024).toFixed(0)} KB).`); };
// The compare page's styles, for the kit: its own layout is left out, and the rest reaches only what is in a part, so
// a page can call its own things what it likes.
const inside = (css) => {
  const PARTS = ":where(diff-view, diff-callouts, diff-callout, diff-closeup, diff-value) ";
  return css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/([^{}]+)\{([^{}]*)\}/g, (all, names, rules) => {
    const kept = names.split(",").map((name) => name.trim()).filter((name) => name && !/^(header|h1|figure|figcaption|iframe|#status|\.(board|sides|margin|notes|bands|plain-list|also|leaders))\b/.test(name)).map((name) => (/^(:root|body)/.test(name) ? name.replace(/^(:root\S*) (?=\.)/, "$1 " + PARTS) : PARTS + name));
    return kept.length ? "\n  " + kept.join(", ") + " {" + rules + "}" : "";
  });
};
const shared = { "/*DIFF-ANYTHING-PARTS*/\n": read("parts.js"), "/*DIFF-ANYTHING-EFFECTS*/\n": read("effects.js") + read("drawings.js"), "/*DIFF-ANYTHING-DRESS*/\n": read("dress.js") };

write("compare-template.html", fill("compare-page.html", { ...shared, "/*DIFF-ANYTHING-LOOK*/\n": read("look.css"), "<script>/*DIFF-ANYTHING-KIT*/</script>": "<script>" + safe(engine) + "</script>" }));
write("kit.js", safe(engine + "\n" + fill("page.js", { ...shared, '"/*DIFF-ANYTHING-CSS*/"': JSON.stringify(inside(read("look.css")) + read("page.css")) })));
