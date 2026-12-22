#!/usr/bin/env node
// Writes ../skills/diff-anything/compare-template.html: the compare page (dev/compare-page.html)
// with the engine (../skills/diff-anything/diff-anything.js) put inside it, so it is one file that
// needs nothing else. Development only. Run after editing either of the two.
//
//   node dev/build-template.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const MARK = "<script>/*DIFF-ANYTHING-KIT*/</script>";
const page = readFileSync(join(here, "compare-page.html"), "utf8");
if (page.split(MARK).length !== 2) throw new Error(`compare-page.html must hold the line ${MARK} exactly once.`);
// The engine must not be able to close its own <script> tag.
const kit = readFileSync(join(here, "../skills/diff-anything/diff-anything.js"), "utf8").replace(/<\/(script)/gi, "<\\/$1");
const out = page.split(MARK).join("<script>" + kit + "</script>");
writeFileSync(join(here, "../skills/diff-anything/compare-template.html"), out);
console.log(`Wrote compare-template.html (${(out.length / 1024).toFixed(0)} KB).`);
