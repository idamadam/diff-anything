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
draw watering 372 --close-ups chosen
draw menu 400 --close-ups chosen
draw config 432 --close-ups chosen
draw poster 360 --close-ups chosen
draw ticket 548 --close-ups chosen
draw contract 500 --close-ups chosen
# The same menu with no theme, to show beside it.
picture menu menu-default 400 --notes menu-notes.json --theme none --close-ups chosen
draw pricing 420
draw message 520
draw settings 420
draw recipe 440
draw prompt 520
draw seating 600
draw roadmap 720
