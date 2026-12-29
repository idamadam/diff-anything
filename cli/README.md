# diff-anything, without a browser

One program that does what the skill does with Chrome: `diff-anything before.html after.html`, then `diff-anything annotate`. `diff-anything --help` says the rest. The skill's own compare page runs in it unchanged, so what it reports is worked out by the same code.

`diff-anything check old.html new.html` is for an edit of one's own: the list in words, with many changes of one kind in one line, and no picture. It also says what did not change and may have had to: an old name or number that still stands, one of several alike things that was missed, a sum that held and no longer does, a weekday that is not that date's, words that are too faint on their new background. These are facts of the two pages. It cannot know which were meant. The list that comes with a picture says them too; its data and pictures are the same as without.

Build it with `cargo build --release`. Test it with `cargo test`, `sh test.sh` and `sh test-scripts.sh`.

## How it differs from the Chrome version

On 167 pairs of pages it reports exactly the same data as Chrome. No picture is the same to the last pixel: half of them differ in fewer than 0.3% of pixels, mostly faint edges on letters and curves.

On purpose:

- On a picture that somebody has annotated, a note's line goes on to the thing it is about when there is a clear way. It never crosses the design's content. Where there is no clear way it stops at the edge of the page, as in the Chrome version, or the notes stand beside the page. `REACH` in `src/main.rs` turns this off.
- Style sheets, fonts, images and script files on the web are loaded, such as Google Fonts, Tailwind's CDN or a module from esm.sh, when their address is written out in the page or in a file that it links to. A script gets nothing else from the web: an address that it puts together, `fetch` and the like are refused. It says what it left out.
- Scripts in a compared page run, but get no network and no files.

Not drawn as Chrome draws it:

- Vertical text is drawn horizontally.
- Small capitals in fonts that have none of their own, and bold Arabic, have other widths.
- The small sign for a picture that cannot be loaded is a likeness of Chrome's. Its `alt` words and its size are as in Chrome, but for pages with an old doctype that puts Chrome in quirks mode. The program says which picture is missing.
- SVG filters of several steps, blur on text inside a line, and a mirrored blurred backdrop.
- Some lines of text stand 1 or 2 device pixels higher or lower. List numbers in Inter can be 4 to 9 off.

Not laid out as Chrome lays it out:

- Columns in columns, tables and grids split between columns, named lines in subgrids, subgrids in subgrids.
- Some style rules for shadow roots, and linked style sheets in them.

Not there for scripts in a compared page: WebGL, popovers, some of canvas, and most languages but English in `Intl`.

On a Mac it is tested for what it reports, but its pictures have not been compared with Chrome's there. Buttons and fields look as they do on Linux.

A page with many hundreds of changes can take longer than in Chrome: 713 changes took 117 seconds, against 68.

`vendor/parley` is Parley 0.14.0 with one line changed, so that lines break where Chromium breaks them.
