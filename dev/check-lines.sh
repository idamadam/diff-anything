#!/bin/sh
# Measures the lines on finished compare pages. Development only.
#   sh dev/check-lines.sh page.html [page.html ...]
# Prints one line a page: how many lines it has, how many go in to their element, and anything wrong with them.
here=$(cd "$(dirname "$0")" && pwd)
chrome=${CHROME_PATH:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}
[ -x "$chrome" ] || { echo "No Chrome at $chrome. Set CHROME_PATH." >&2; exit 2; }
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
bad=0
for page in "$@"; do
  python3 - "$page" "$here/check-lines.js" "$work/page.html" <<'PY'
import sys
page = open(sys.argv[1]).read(); at = page.rindex('</body>')
open(sys.argv[3], 'w').write(page[:at] + '<script>' + open(sys.argv[2]).read() + '</script>' + page[at:])
PY
  "$chrome" --headless=new --disable-gpu --no-sandbox --hide-scrollbars --allow-file-access-from-files --virtual-time-budget=8000 --window-size=1800,1200 --dump-dom "file://$work/page.html" 2>/dev/null > "$work/dom.html"
  python3 - "$work/dom.html" "$page" <<'PY' || bad=1
import sys, re, json, html, os
dom = open(sys.argv[1]).read()
found = re.search(r'<pre id="line-check">(.*?)</pre>', dom, re.S)
name = os.path.basename(sys.argv[2])
if not found: print(name, 'NO RESULT'); sys.exit(1)
result = json.loads(html.unescape(found.group(1)))
if 'error' in result: print(name, 'ERROR', result['error'][:300]); sys.exit(1)
print(name, result['lines'], 'lines,', result['open'], 'go in:', 'ok' if not result['found'] else '')
for line in result['found']: print('   ', line)
sys.exit(1 if result['found'] else 0)
PY
done
exit $bad
