#!/usr/bin/env node
// Puts dev/draw.js into ../skills/diff-anything/diff-anything.js, then rebuilds the template page.
// Everything else in that file comes from Critter and is left as it is. Development only.
// Use it after editing draw.js: it does not need the Critter CLI, as build-kit.mjs does.
//
//   node dev/build-draw.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const file = join(here, "../skills/diff-anything/diff-anything.js");
const MARK = "// ---- drawing and public surface: dev/draw.js ----\n";
const parts = readFileSync(file, "utf8").split(MARK);
if (parts.length !== 2) throw new Error("diff-anything.js must hold the draw.js marker exactly once.");
writeFileSync(file, parts[0] + MARK + readFileSync(join(here, "draw.js"), "utf8") + "\n})();\n");
console.log("Wrote draw.js into diff-anything.js.");
await import("./build-template.mjs");
