#!/bin/sh
# Prints an HTML file with the local files it links to put inside it: stylesheets,
# what they import, fonts and images. The other scripts use it, so a page can be
# compared as it is. A link to the web is left alone, and so is a file that is
# not there, which is said on stderr.
#
#   inline.sh <page.html>
set -eu
LC_ALL=C
export LC_ALL
here=$(cd "$(dirname "$0")" && pwd)

# The file a link means: beside what links to it, or for "/x.css" up the folders.
find_file() {
  ref=$(printf '%s' "$2" | sed 's/[?#].*$//; s/%20/ /g')
  case "$ref" in
    /*) at=$1; while :; do
          if [ -f "$at$ref" ]; then printf '%s' "$at$ref"; return; fi
          if [ -e "$at/.git" ] || [ "$at" = / ]; then return; fi
          at=$(dirname "$at")
        done;;
    *) [ ! -f "$1/$ref" ] || printf '%s' "$1/$ref";;
  esac
}

# put <css|url|img> <folder> <what it links to> <the text as it was> <the rest>
if [ "${1:-}" = --put ]; then
  what=$2 folder=$3 link=$4 whole=$5 rest=$6
  case "$link" in ''|\#*|//*|*:*) printf '%s' "$whole"; exit 0;; esac
  file=$(find_file "$folder" "$link")
  if [ -z "$file" ]; then echo "Not found, so not shown: $link" >&2; printf '%s' "$whole"; exit 0; fi
  ending=$(printf '%s' "${file##*.}" | tr 'A-Z' 'a-z')
  if [ "$what" = css ]; then
    [ "$ending" = css ] || { printf '%s' "$whole"; exit 0; }
    [ "${INLINE_DEEP:-0}" -lt 6 ] || exit 0
    INLINE_DEEP=$((${INLINE_DEEP:-0} + 1)); export INLINE_DEEP
    [ -z "$rest" ] || printf '%s' "$rest {"
    sh "$here/inline.sh" "$file"
    [ -z "$rest" ] || printf '}'
    exit 0
  fi
  # Only what a page shows is put in, whatever a link points at.
  case "$ending" in
    png|gif|webp|avif) type=image/$ending;; jpg|jpeg) type=image/jpeg;; svg) type=image/svg+xml;;
    woff|woff2|ttf|otf) type=font/$ending;; *) printf '%s' "$whole"; exit 0;;
  esac
  [ "$what" = img ] || printf 'url('
  printf 'data:%s;base64,' "$type"; base64 < "$file" | tr -d '\r\n'
  [ "$what" = img ] || printf ')'
  exit 0
fi

[ $# -eq 1 ] || { echo 'Usage: inline.sh <page.html>' >&2; exit 1; }
[ -f "$1" ] || { echo "No such file: $1" >&2; exit 1; }
# No local file linked, once data and the web are set aside: the file as it is, to the byte.
if ! sed -E 's/url\([ "'"'"']*(data|https?):[^)]*\)//g; s/(src|href)=["'"'"'](data|https?):[^"'"'"']*["'"'"']//g' "$1" | grep -q -i -E '<link[^>]*href|<img[^>]*src|url\(|@import|<(link|img)[^>]*$'; then cat "$1"; exit 0; fi
folder=$(cd "$(dirname "$1")" && pwd)
made=$(mktemp "${TMPDIR:-/tmp}/diff-anything.XXXXXX")
trap 'rm -f "$made"' EXIT
# Whatever goes wrong, the page itself still comes through.
if awk -v self="$here/inline.sh" -v folder="$folder" '
  function quoted(text) { gsub(/\047/, "\047\\\047\047", text); return "\047" text "\047" }
  function put(what, link, whole, rest) { fflush(); system("sh " quoted(self) " --put " what " " quoted(folder) " " quoted(link) " " quoted(whole) " " quoted(rest)) }
  function value(tag, name,   found, from) {
    if (!match(tolower(tag), "[ \t\n\r]" name "[ \t\n\r]*=[ \t\n\r]*(\"[^\"]*\"|\047[^\047]*\047|[^ \t\n\r>]+)")) return ""
    found = substr(tag, RSTART, RLENGTH); sub(/^[^=]*=[ \t\n\r]*/, "", found); gsub(/^["\047]|["\047]$/, "", found); return found
  }
  BEGIN { RS = "\001"; ORS = "" }
  {
    text = $0
    while (match(text, /<[lL][iI][nN][kK][ \t\n\r][^>]*>|<[iI][mM][gG][ \t\n\r][^>]*>|url\([^)]*\)|@import[^;]*;/)) {
      found = substr(text, RSTART, RLENGTH); printf "%s", substr(text, 1, RSTART - 1); text = substr(text, RSTART + RLENGTH)
      # What is in the file already, such as a font as data, goes straight through.
      if (length(found) > 4000 || found ~ /^url\([ "\047]*(data|https?):/) { printf "%s", found; continue }
      if (found ~ /^url/) { link = found; gsub(/^url\([ \t"\047]*|[ \t"\047]*\)$/, "", link); put("url", link, found, "") }
      else if (found ~ /^@import/) {
        link = found; sub(/^@import[ \t\n\r]*(url\([ \t]*)?["\047]?/, "", link); rest = link; sub(/["\047);].*$/, "", link); sub(/^[^"\047);]*["\047]?[ \t]*\)?/, "", rest); gsub(/^[ \t\n\r]+|[ \t\n\r]*;$/, "", rest)
        put("css", link, found, rest == "" ? "" : "@media " rest)
      }
      else if (tolower(found) ~ /^<link/) {
        if (tolower(value(found, "rel")) !~ /(^| )stylesheet( |$)/ || value(found, "href") == "") { printf "%s", found; continue }
        media = value(found, "media"); link = value(found, "href"); if (link ~ /^([a-zA-Z]+:|\/\/)/) { printf "%s", found; continue }
        printf "<style%s>", (media == "" ? "" : " media=\"" media "\""); put("css", link, "", ""); printf "</style>"
      }
      else {
        link = value(found, "src"); at = link == "" ? 0 : index(found, link); if (!at) { printf "%s", found; continue }
        printf "%s", substr(found, 1, at - 1); put("img", link, link, ""); printf "%s", substr(found, at + length(link))
      }
    }
    printf "%s", text
  }' "$1" > "$made" && [ -s "$made" ]; then cat "$made"
else echo "The files linked from $1 could not be put in, so they are not shown." >&2; cat "$1"; fi
