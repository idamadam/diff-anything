#!/bin/sh
# Builds a page you laid out yourself from the diff-... parts, and takes its
# picture. The page is ordinary HTML with the parts in it:
#
#   page.sh <page.html> [--out built.html] [--png picture.png] [--json]
#           [--theme diff-theme.json|none]
#
# It puts the files named in <diff-version src="..."> and the kit into one file
# that opens anywhere. A src is looked for beside the page. Write each
# <diff-version> on a line of its own. Needs only a shell; --png and --json
# also need a browser, as screenshot.sh does.
set -eu
LC_ALL=C
export LC_ALL

here=$(cd "$(dirname "$0")" && pwd)
kit="$here/../kit.js"
fail() { echo "$1" >&2; exit 1; }
usage() { fail 'Usage: page.sh <page.html> [--out built.html] [--png picture.png] [--json] [--theme diff-theme.json|none]'; }

page="" out="" png="" json="" theme=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2;;
    --png) [ $# -ge 2 ] || usage; png=$2; shift 2;;
    --theme) [ $# -ge 2 ] || usage; theme=$2; shift 2;;
    --json) json=yes; shift;;
    --*) fail "Unknown option $1.";;
    *) [ -z "$page" ] || usage; page=$1; shift;;
  esac
done
[ -n "$page" ] || usage
[ -f "$page" ] || fail "No such file: $page"
[ -f "$kit" ] || fail "kit.js is missing from $here/.."
folder=$(cd "$(dirname "$page")" && pwd)
[ -n "$out" ] || out="${page%.html}.built.html"
[ "$out" != "$page" ] || fail "--out must not be the page itself."

# The project's own look: the nearest diff-theme.json, up to the top of its repository.
if [ -z "$theme" ]; then
  at=$PWD
  while :; do
    if [ -f "$at/diff-theme.json" ]; then theme="$at/diff-theme.json"; break; fi
    if [ -e "$at/.git" ] || [ "$at" = / ]; then break; fi
    at=$(dirname "$at")
  done
elif [ "$theme" = none ]; then theme=""
else [ -f "$theme" ] || fail "No such file: $theme"
fi

# Every version's file, checked before anything is written.
sources=$(awk '/<diff-version[^>]* src="/ { line = $0; sub(/.*<diff-version[^>]* src="/, "", line); sub(/".*/, "", line); print line }' "$page")
[ "$(grep -c '<diff-version' "$page" || true)" = "$(grep -o '<diff-version' "$page" | wc -l | tr -d ' ')" ] || fail "Write each <diff-version> on a line of its own."
printf '%s\n' "$sources" | while IFS= read -r file; do
  [ -z "$file" ] && continue
  case "$file" in /*) path=$file;; *) path="$folder/$file";; esac
  [ -f "$path" ] || fail "No such file: $file, named in a <diff-version> in $page"
done || exit 1
lists=$(awk '/<diff-version[^>]* changes="/ { line = $0; sub(/.*<diff-version[^>]* changes="/, "", line); sub(/".*/, "", line); print line }' "$page")
printf '%s\n' "$lists" | while IFS= read -r file; do
  [ -z "$file" ] && continue
  case "$file" in /*) path=$file;; *) path="$folder/$file";; esac
  [ -f "$path" ] || fail "No such file: $file, the changes of a <diff-version> in $page"
done || exit 1

# What the page itself links to is put in too, so the finished file opens anywhere.
work=$(mktemp -d "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -rf "$work"' EXIT
sh "$here/inline.sh" "$page" > "$work/page.html"

{
  echo '<!doctype html>'
  echo '<html lang="en"><head><meta charset="utf-8">'
  printf '<script type="application/json" id="diff-anything-settings">\n{\n"width": 700%s\n}\n</script>\n' "${DIFF_ANYTHING_START:+,
\"start\": true}"
  if [ -n "$theme" ]; then echo '<script type="application/json" id="diff-anything-theme">'; sed 's|</|<\\/|g' "$theme"; echo '</script>'; fi
  echo '</head><body>'
  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in
      *'<diff-version'*' src="'*)
        file=${line#*' src="'}; file=${file%%\"*}
        case "$file" in /*) path=$file;; *) path="$folder/$file";; esac
        tag=${line#*'<diff-version'}; tag=${tag%%>*}
        printf '%s<diff-version%s><script type="text/plain">\n' "${line%%'<diff-version'*}" "$tag"
        # A picture is put in whole. Anything else is HTML.
        case "$(printf '%s' "$file" | tr 'A-Z' 'a-z')" in
          *.png) kind=image/png;; *.jpg|*.jpeg) kind=image/jpeg;; *.webp) kind=image/webp;; *.gif) kind=image/gif;; *.svg) kind=image/svg+xml;; *) kind="";;
        esac
        if [ -n "$kind" ]; then printf '<img src="data:%s;base64,' "$kind"; base64 < "$path" | tr -d '\r\n'; echo '">'
        else sh "$here/inline.sh" "$path" | sed 's|</\([sS][cC][rR][iI][pP][tT]\)|<\\/\1|g'; echo; fi
        echo '</script>'
        case "$line" in *' changes="'*)
          list=${line#*' changes="'}; list=${list%%\"*}; case "$list" in /*) ;; *) list="$folder/$list";; esac
          echo '<script type="application/json" data-changes>'; sed 's|</|<\\/|g' "$list"; echo '</script>';;
        esac
        echo '</diff-version>';;
      *) printf '%s\n' "$line";;
    esac
  done < "$work/page.html"
  echo '<script type="application/json" id="diff-anything-result"></script>'
  echo '<script>'; cat "$kit"; echo '</script>'
  echo '</body></html>'
} > "$out"

if [ -z "$json" ] && [ -z "$png" ]; then printf '%s\n' "$out"; exit 0; fi
if [ -n "$png" ]; then sh "$here/screenshot.sh" "$out" --png "$png"; exit 0; fi
sh "$here/screenshot.sh" "$out"
