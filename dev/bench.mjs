#!/usr/bin/env node
// Renders every bench pair with one version of the skill, so versions can be
// compared on the same inputs. Development tool; the skill does not need it.
//
//   node dev/bench.mjs <label> [--skill /path/to/a/copy/of/the/skill] [--only name,name] [--notes]
//
// Writes dev/bench/runs/<label>/<pair>.png (full size), <pair>.reader.png
// (what a reader sees in a pull request: at most 900px wide), <pair>.json
// (the changes) and <pair>.html. With --notes, a pair that has notes.json
// beside its truth is rendered with it.

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync, copyFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const label = args[0];
if (!label || label.startsWith("--")) { console.error("Usage: bench.mjs <label> [--skill dir] [--only a,b] [--notes]"); process.exit(1); }
const option = (name) => { const index = args.indexOf(name); return index === -1 ? null : args[index + 1]; };
const skill = resolve(option("--skill") || join(here, "../skills/diff-anything"));
const only = option("--only") ? option("--only").split(",") : null;
const withNotes = args.includes("--notes");
const pairs = join(here, "bench/pairs");
const out = join(here, "bench/runs", label);
mkdirSync(out, { recursive: true });

const READ_AT = 900; // about the width of a pull request comment
const rows = [];
for (const name of readdirSync(pairs).sort()) {
  const folder = join(pairs, name);
  if (!existsSync(join(folder, "truth.json")) || (only && !only.includes(name))) continue;
  const truth = JSON.parse(readFileSync(join(folder, "truth.json"), "utf8"));
  const picture = join(out, name + ".png");
  const command = [join(skill, "scripts/compare.sh"), join(folder, "before.html"), join(folder, "after.html"),
    "--out", join(out, name + ".html"), "--width", String(truth.width), "--png", picture];
  if (withNotes && existsSync(join(folder, "notes.json"))) command.push("--notes", join(folder, "notes.json"));
  let result;
  try {
    result = JSON.parse(execFileSync("sh", command, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }));
  } catch (error) {
    rows.push({ name, error: String(error.stderr || error.message).trim().split("\n").pop() });
    continue;
  }
  writeFileSync(join(out, name + ".json"), JSON.stringify(result, null, 2));
  // The picture is saved at twice the page's size. A reader sees it at the
  // page's size, or squeezed to the comment column when it is wider.
  const reader = join(out, name + ".reader.png");
  copyFileSync(picture, reader);
  execFileSync("sips", ["--resampleWidth", String(Math.min(result.page.width, READ_AT)), reader], { stdio: "ignore" });
  rows.push({ name, split: truth.split, truth: truth.changes.length, elements: result.total, notes: (result.notes || []).length,
    page: result.page.width + "x" + result.page.height, layout: result.layout || "side", shrunk: result.page.width > READ_AT ? Math.round(READ_AT / result.page.width * 100) + "%" : "" });
}
writeFileSync(join(out, "index.json"), JSON.stringify(rows, null, 2));
console.table(rows);
