# diff-anything, without a browser

One program that does what the skill does with Chrome: `diff-anything before.html after.html`, then `diff-anything annotate`. `diff-anything --help` says the rest. The skill's own compare page runs in it unchanged, so what it reports is worked out by the same code.

Build it with `cargo build --release`. Test it with `cargo test`, `sh test.sh` and `sh test-scripts.sh`.

## How it differs from the Chrome version

On 167 pairs of pages it reports exactly the same data as Chrome. No picture is the same to the last pixel: half of them differ in fewer than 0.3% of pixels, mostly faint edges on letters and curves.

On purpose:

- On a picture that somebody has annotated, a note's line goes on to the thing it is about when there is a clear way. It never crosses the design's content. Where there is no clear way it stops at the edge of the page, as in the Chrome version, or the notes stand beside the page. `REACH` in `src/main.rs` turns this off.
- Style sheets, fonts, images and script files on the web are loaded, such as Google Fonts, Tailwind's CDN or a module from esm.sh, when their address is written out in the page or in a file that it links to. A script gets nothing else from the web: an address that it puts together, `fetch` and the like are refused. It says what it left out.
- Scripts in a compared page run, and so do the script files that its tags name, on the web or beside the page. Chrome only finds those beside the page if the compare page is in the same folder. As in Chrome, no module runs from a file. A script gets no network and no other file, and is stopped after 5 seconds, which a page with some twenty charts can need.
- CSS transitions are drawn at their end, while Chrome's picture can catch one halfway.

Known, and not worked on while this is an experiment:

- "After · N changes" can be lower than the changes that the notes name, for example where divider lines went.
- Without `--width` a page that says no width of its own is drawn at 640, as by the skill. A whole page needs `--width 1200` or so.

Not drawn as Chrome draws it:

- Vertical text is drawn horizontally.
- Small capitals in fonts that have none of their own, and bold Arabic, have other widths.
- The small sign for a picture that cannot be loaded is a likeness of Chrome's. Its `alt` words and its size are as in Chrome, but for pages with an old doctype that puts Chrome in quirks mode. The program says which picture is missing.
- In SVG filters, light (`feDiffuseLighting`, `feSpecularLighting`) and `feConvolveMatrix`: they change nothing. Also blur on text inside a line, and a mirrored blurred backdrop.
- Some lines of text stand 1 or 2 device pixels higher or lower. List numbers in Inter can be 4 to 9 off.

Not laid out as Chrome lays it out:

- `font-kerning: none`. Kerned words in a variable font, in another weight than its first, can be 1/30 of a pixel wider or narrower.
- A table cell narrower than its own padding, where that is in percent.
- Columns in columns, tables and grids split between columns, named lines in subgrids, subgrids in subgrids.
- Lengths in `vw` and `vh` can be up to 1/60 of a pixel short. On one page of 65 that made a line of a heading a pixel taller.
- `box-decoration-break: clone`, a `legend` that is not the first thing in its fieldset, and the last margin in a box that scrolls.
- A field for a date or a file that is to be a share of a box that shrinks to fit it.
- Some style rules for shadow roots, and linked style sheets in them.

Not there for scripts in a compared page: WebGL, popovers, some of canvas, and most languages but English in `Intl`.

On a Mac it is tested for what it reports, but its pictures have not been compared with Chrome's there. Buttons and fields look as they do on Linux.

A page with many hundreds of changes can take longer than in Chrome: 713 changes took 117 seconds, against 68.

`vendor` has the parts of the layout engine that are changed to do as Chrome does, each with its own licence: `blitz-dom`, `blitz-paint` and `parley_web` (from Blitz 0.3.0-beta.8), `taffy` 0.17.0, `parley` 0.14.0 and `anyrender_vello_cpu` 0.20.0. The changes are marked "diff-anything".
