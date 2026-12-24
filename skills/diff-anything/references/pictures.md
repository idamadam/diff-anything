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

`measuredBy` is what measured the changes: a script's name, or "by eye". It is
printed on the page. `changes` is a list, and each has:

| | |
| --- | --- |
| `name` | What it is called. Always needed. If you cannot tell what it is, say where it is: "The edge by the top screw". Never "Something". |
| `whereBefore` | Its place on the before: `left`, `top`, `width` and `height`, in that picture's own pixels. Leave it out for something new. |
| `whereAfter` | Its place on the after. Leave it out for something gone. |
| `measurements` | By name. `{ "from": "6 mm", "to": "9 mm" }`, or one value: `"Late by": "0.2 beats"`. Write units. Two hex colours are shown as colours. |
| `comment` | A sentence of your own: why, or what to check. |
| `kind` | `changed`, `new`, `gone` or `moved`. Worked out from the places, so only give it when they mislead: something recoloured that also slid because of its neighbour is `changed`. |

What moved or went gets a dashed line round where it was, in its close-up.
Something new is shown with what stands round it, before and after, so it is clear
where it went in. Something so large that a close-up would only shrink it gets none, and
`closeUpsNotShown` in the data says which.

For somebody who has to find each spot, crop both sides to it by its name, with as
much round it as you like, and put a box on it. As many as you want, anywhere on
the page, with your own words between:

```html
<diff-view of="was" crop="The Show sections switch" pad="70" width="300" box></diff-view>
<diff-view of="now" crop="The Show sections switch" pad="70" width="300" box></diff-view>
<diff-view of="now" width="460" box></diff-view>
```

The last is the whole picture with a box round every place in the file.
`box="The arm"` picks one. To show an area that is not in the file, crop to it:
`crop="620, 90, 180, 80"`, left, top, width and height in the picture's pixels. If a box is too tight, make its place larger in the
file.

If something gone would now be somewhere else, because the rest shifted, give
`whereAfter` too, with `"kind": "gone"`.

Anything wrong in the file stops the page and says which change and what to do.

## Two screenshots

```bash
sh scripts/read-pictures.sh before.png after.png --out changes.json
```

It lines up the rows of the two the way a text diff lines up lines, so a
paragraph that grew does not make everything under it a change. It finds what
moved, what is new or gone, space added and taken out, and new colours.

It sees dots, not things, so every `name` is empty and has a `hint`. **Look at
both pictures before you name them.** It cannot read, so for changed words it
only says that something looks different: read them yourself and put the words in
`measurements`. Leave out what only follows from something else.

- Use the original files. Squashed copies, such as JPEGs from a chat app, hide
  small changes and make up others. `warnings` in the file says when they look
  like that.
- Take both at the same size. Different crops mostly work. Different zoom does
  not.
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
