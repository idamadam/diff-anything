# The theme file

Read this when you write or change a `diff-theme.json`. Every setting is
optional and anything left out keeps its default.

| Setting | What it is |
| --- | --- |
| `paper` | The page behind the picture |
| `ink` | Headline, names and sentences |
| `quiet` | Values and captions. Worked out from `ink` when left out |
| `line` | The lines from annotations to their places |
| `added`, `removed` | The underline and tint on new words, the strike and tint on removed ones. Give both |
| `wash` | How strong the tint behind changed words is, 0 to 0.35. 0 leaves the strike and underline alone, which is cleaner on a coloured piece |
| `space` | The shading over padding, gaps and margins in a close-up |
| `font` | The typeface of everything beside the picture |
| `titleFont`, `titleSize`, `titleWeight` | The headline: its typeface, 16 to 44 pixels, 100 to 900 |
| `radius` | Corners of the two renderings and of close-ups, 0 to 28 |
| `lineWeight`, `lineStyle` | 0.5 to 3, and `solid`, `dashed` or `dotted` |

Colours are any solid CSS colour.

**Typefaces.** `font` and `titleFont` take a family name, or several with
commas. The typeface has to be installed, or come with the after HTML: a
`@font-face` rule or a Google Fonts, Bunny Fonts or Adobe Fonts stylesheet in
it is used for the page too. One that is missing falls back to the system
typeface, and nothing reports that, so look at the picture.

**What gets put right.** Each is listed in `theme.changed` in the data.

- `ink` and `quiet` have to be at least 4.5 to 1 against `paper`.
- `line` has to be visible on `paper`.
- `added` and `removed` have to be told apart, also by someone who does not
  see red and green. If they are too alike, both go back to the defaults.
- A mark that would vanish on what it is drawn on (red on orange) is drawn in
  a light or a dark shade of its colour. This is not listed.
- Removed words always have the strike and new words the underline. No
  setting turns them off.
- A setting that is not in the table does nothing. There is no custom CSS.

**Making it look good.** Take `paper` from the lightest or darkest surface the
project has, not from the piece itself, so the piece stands out from the
page. Use the display typeface for `titleFont` only. If the piece is on a
strong colour, try `"wash": 0`.
