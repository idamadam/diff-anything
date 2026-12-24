#!/bin/sh
# Draws every picture in this folder again. Needs a browser; see the skill.
set -eu
cd "$(dirname "$0")"
draw() {
  name=$1 width=$2; shift 2
  [ ! -f "$name-notes.json" ] || set -- --notes "$name-notes.json" "$@"
  sh ../skills/diff-anything/scripts/compare.sh "$name-before.html" "$name-after.html" --width "$width" --out "$name.html" --png "$name.png" "$@" > /dev/null
  echo "$name.png"
}
draw pricing 420
draw message 520
draw settings 420
draw recipe 440
draw contract 560
draw prompt 520
draw seating 600
draw roadmap 720
draw watering 360 --close-ups chosen
draw menu 430 --close-ups chosen
draw config 470 --close-ups chosen
