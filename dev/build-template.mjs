#!/usr/bin/env node
// Writes ../skills/diff-anything/compare-template.html and rollout-template.html: the two pages
// (dev/compare-page.html, dev/rollout-page.html) with the engine (../skills/diff-anything/diff-anything.js)
// and what they share (dev/look.css, dev/parts.js, dev/dress.js) put inside, so each is one file that needs nothing else.
// Development only. Run after editing any of them.
//
//   node dev/build-template.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const MARK = "<script>/*DIFF-ANYTHING-KIT*/</script>";
// Written once and put in both pages: the look, the drawn parts and the theme code.
const SHARED = { "/*DIFF-ANYTHING-LOOK*/\n": "look.css", "/*DIFF-ANYTHING-PARTS*/\n": "parts.js", "/*DIFF-ANYTHING-DRESS*/\n": "dress.js" };
// The engine must not be able to close its own <script> tag.
const kit = readFileSync(join(here, "../skills/diff-anything/diff-anything.js"), "utf8").replace(/<\/(script)/gi, "<\\/$1");
for (const [from, to] of [["compare-page.html", "compare-template.html"], ["rollout-page.html", "rollout-template.html"]]) {
  const page = readFileSync(join(here, from), "utf8");
  for (const mark of [MARK, ...Object.keys(SHARED)]) if (page.split(mark).length !== 2) throw new Error(`${from} must hold the line ${mark.trim()} exactly once.`);
  let filled = page;
  for (const [mark, file] of Object.entries(SHARED)) filled = filled.split(mark).join(readFileSync(join(here, file), "utf8"));
  const out = filled.split(MARK).join("<script>" + kit + "</script>");
  writeFileSync(join(here, "../skills/diff-anything", to), out);
  console.log(`Wrote ${to} (${(out.length / 1024).toFixed(0)} KB).`);
}
