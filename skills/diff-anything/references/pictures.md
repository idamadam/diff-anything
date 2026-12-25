# Two pictures of anything

Read this when what you are comparing is not HTML: screenshots, a 3D part, a
map, a chart you only have as an image, a recording drawn as notes.

You need two pictures and a file that says what changed on them. The skill draws
the rest.

```html
<diff-version id="was" src="before.png"></diff-version>
<diff-version id="now" src="after.png" changes="changes.json"></diff-version>
<main style="display:flex; gap:56px">
  <diff-view of="now" id="after" width="620"></diff-view>
  <diff-callouts on="after" closeups="all" style="width:270px"></diff-callouts>
</main>
```

`cases/pictures.html` is this as a whole page. Take both pictures from the same
angle, at the same size, so a place on one is the same place on the other.

## The file

```json
{ "measuredBy": "compare_parts.py",
  "changes": [
    { "name": "The arm",
      "whereBefore": { "left": 420, "top": 310, "width": 160, "height": 40 },
      "whereAfter": { "left": 420, "top": 310, "width": 160, "height": 60 },
      "measurements": { "Thickness": { "from": "6 mm", "to": "9 mm" } } },
    { "name": "The old screw hole",
      "whereBefore": { "left": 610, "top": 640, "width": 50, "height": 50 },
      "comment": "Filled in." },
    { "name": "The label",
      "kind": "changed",
      "whereBefore": { "left": 40, "top": 700, "width": 90, "height": 20 },
      "whereAfter": { "left": 40, "top": 740, "width": 90, "height": 20 },
      "measurements": { "Colour": { "from": "#656d77", "to": "#1b1d22" } } } ] }
```

`measuredBy` is what measured the changes: a script's name, or "by eye". It is
printed on the page. `changes` is a list, and each has:

| | |
| --- | --- |
| `name` | What it is called. Always needed. If you cannot tell what it is, say where it is: "The edge by the top screw". Never "Something". |
| `whereBefore` | Its place on the before: `left`, `top`, `width` and `height`, in that picture's own pixels. Leave it out for something new. |
| `whereAfter` | Its place on the after. Leave it out for something gone. |
| `measurements` | By name. `{ "from": "6 mm", "to": "9 mm" }`, or one value: `"Late by": "0.2 beats"`. Write units. Two hex colours are shown as colours. |
| `comment` | A sentence of your own: why, or what to check. |
| `round`, `marks` | Written by `read-pictures.sh`: the corners of the thing, and what to mark on it. Leave them as they are. |
| `kind` | `changed`, `new`, `gone` or `moved`. Worked out from the places, so only give it when they mislead: something recoloured that also slid because of its neighbour is `changed`. |

What moved or went gets a thin dashed line round where it was, in its close-up.
Something new is shown with what stands round it, before and after, so it is clear
where it went in. Something so large that a close-up would only shrink it gets none, and
`closeUpsNotShown` in the data says which.

For somebody who has to find each spot, crop both sides to it by its name, with as
much round it as you like. As many as you want, anywhere on the page, with your
own words between:

```html
<diff-view of="was" crop="The Show sections switch" pad="70" width="300"></diff-view>
<diff-view of="now" crop="The Show sections switch" pad="70" width="300"></diff-view>
```

To show an area that is not in the file, crop to it: `crop="620, 90, 180, 80"`,
left, top, width and height in the picture's pixels.

If something gone would now be somewhere else, because the rest shifted, give
`whereAfter` too, with `"kind": "gone"`.

Anything wrong in the file stops the page and says which change and what to do.

## Two screenshots

`start.sh before.png after.png` runs this for you and writes a page round it. On a
redesign, where little is where it was, things are matched wherever they are now, and
rows that changed places come out as one change. By itself:

```bash
sh scripts/read-pictures.sh before.png after.png --out changes.json
```

It lines up the rows of the two the way a text diff lines up lines, so a
paragraph that grew does not make everything under it a change. It finds what
moved, what is new or gone, which words changed, space added and taken out, and
new colours.

It sees dots, not things, so every `name` is empty and has a `hint`. **Look at
both pictures before you name them.** It can tell which words changed but not
what they say. Leave out what only follows from something else.

The page then marks a screenshot with the same few marks HTML gets:

| | |
| --- | --- |
| Changed words | Struck on the before, underlined on the after |
| Something new or gone | Tinted, in its own shape. What is gone is put back faded where its spot is now empty |
| Space | With `marks="words, space"`: shaded where it is, with how much |
| A new colour, a move | Nothing on the picture. The callout says it |

`marks="none"` leaves the picture clean. A list you wrote yourself has no marks:
callouts point at its places.

- Use the original files. Squashed copies, such as JPEGs from a chat app, hide
  small changes and make up others. `warnings` in the file says when they look
  like that.
- Take both at the same size. Different crops mostly work. Different zoom does
  not.
- Sizes are in the picture's own dots. A screenshot from a Mac says when its
  screen has two for every pixel, and its sizes are halved to match the code. For
  one from elsewhere, such as a phone or a headless browser at twice the size,
  add `--scale 2`.
- It is for a change here and there. When everything shifted a little, such as a
  new font or new spacing all over, it lists every bit of it: compare the HTML.
- For a long screenshot, give the view a `height`, or crop both pictures to the
  part that changed first.
- If you have the HTML of both, compare that instead: it knows names, words and
  exact styles.

## Anything else

Write a small script that compares the two things themselves, not the pictures
of them, and writes the file. Use whatever is on the machine.

- **It has parts with names** (a scene, a map, a drawing, a score): match them by
  name or id and compare each one. Work out each place with the same sums that
  drew the picture.
- **It is only a shape** (an STL, a scan): lay one over the other. What is in one
  and not the other is the change. Its size, and how thick it is there before and
  after, are the measurements.
- **It is only a picture:** `read-pictures.sh`, then look.

Then look at the picture the skill makes and check that every line ends on the
right thing. A wrong sum shows up there.
