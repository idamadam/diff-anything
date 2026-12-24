#!/bin/sh
# Draws every picture in this folder again. Needs a browser; see the skill.
set -eu
cd "$(dirname "$0")"
# draw <name> <width> [options]: with the name's own notes and theme, where it has them.
draw() {
  name=$1 width=$2; shift 2
  [ ! -f "$name-notes.json" ] || set -- --notes "$name-notes.json" "$@"
  if [ -f "$name-theme.json" ]; then set -- --theme "$name-theme.json" "$@"; else set -- --theme none "$@"; fi
  picture "$name" "$name" "$width" "$@"
}
picture() {
  name=$1 out=$2 width=$3; shift 3
  sh ../skills/diff-anything/scripts/compare.sh "$name-before.html" "$name-after.html" --width "$width" --out "$out.html" --png "$out.png" "$@" > /dev/null
  echo "$out.png"
}
# As they come, with nothing from the agent.
picture plan plan 380 --theme none
draw alerts 400
draw booking 400
# The same plan with the agent's words and close-ups, then in the project's look as well.
picture plan plan-notes 380 --notes plan-notes.json --close-ups chosen --theme none
picture plan plan-themed 380 --notes plan-notes.json --close-ups chosen --theme plan-theme.json
# Pages laid out by hand from the parts: pages/<name>.html to <picture>.png.
page() { sh ../skills/diff-anything/scripts/page.sh "pages/$1.html" --theme none --out "$2.html" --png "$2.png" > /dev/null; echo "$2.png"; }
# One change through each primitive.
for name in why version view callout closeup value; do page() { sh ../skills/diff-anything/scripts/page.sh "primitives/$1.html" --theme none --out "$1.html" --png "primitives/$1.png" > /dev/null; echo "primitives/$1.png"; }; page "$name"; done
page() { sh ../skills/diff-anything/scripts/page.sh "pages/$1.html" --theme none --out "$2.html" --png "$2.png" > /dev/null; echo "$2.png"; }
# Two pictures of something that is not HTML, with a file of what changed on them.
for name in tune hook pool; do sh ../skills/diff-anything/scripts/page.sh "pictures/$name.html" --theme none --out "$name.html" --png "pictures/$name.png" > /dev/null; echo "pictures/$name.png"; done
# A restyle that touches everything, told by thing, and four cards for somebody who holds the old ones.
picture wheel wheel 390 --theme none
page cards cards
page directions directions
page rollout rollout
page note written-note
page launch one-picture
draw watering 372 --close-ups chosen
draw menu 400 --close-ups chosen
draw config 432 --close-ups chosen
draw poster 360 --close-ups chosen
draw ticket 548 --close-ups chosen
draw contract 500 --close-ups chosen
draw pricing 420
draw message 520
draw settings 420
draw recipe 440
draw prompt 520
draw seating 600
draw roadmap 720
