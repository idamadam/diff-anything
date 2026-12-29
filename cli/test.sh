#!/bin/sh
# Runs the program as an agent would: what it prints, what it forgives, and what it says when something is wrong.
#   cli/test.sh [the program]
set -u
here=$(cd "$(dirname "$0")" && pwd)
program=${1:-$here/target/fast/diff-anything}
case "$program" in /*) ;; *) program=$PWD/$program;; esac
pair=$here/../dev/bench/pairs/subtle
work=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2
mkdir .git
cp "$pair/before.html" "$pair/after.html" .
failed=0 passed=0 kept=
# What the program made of somebody's words is not printed, so it is read from where it is kept.
understood() { kept=diff.state.json; say "$@"; kept=; }
ok() { passed=$((passed + 1)); }
no() { failed=$((failed + 1)); echo "FAILED: $1"; sed 's/^/    /' out err; }
# check <name> <exit code> <words it must print>...   reads the words given from stdin
check() {
  name=$1 code=$2; shift 2; words=
  while [ "$1" != -- ]; do words="$words$1
"; shift; done; shift
  "$program" "$@" > out 2> err; got=$?
  [ $got = "$code" ] || { no "$name: exit $got, not $code"; return; }
  printf '%s' "$words" > words
  while IFS= read -r line; do grep -qF -- "$line" out err $kept || { no "$name: did not say: $line"; return; }; done < words
  ok
}
say() { printf '%b' "$1" > said; shift; check "$@" < said; }
newer() { [ "$1" -nt "$2" ]; }

# Find and draw.
check "the list" 0 '6 differences on "Create your account". Picture, without your words yet: ' "diff-anything annotate " "b c: short title | what is different" "a?: short title | what looks like a loss" -- before.html after.html --width 380
cat > want <<'END'
a  Border colour on Input: light grey #d0d5dd -> light grey #e4e7ec (lighter)
     ! the edge is fainter: contrast on white 1.5 -> 1.2 (3 is the minimum for a field or button edge)
b  Form "Create your account Free...": gap 16px -> 18px
c  Label x3 ("Full name", "Work email", "Password") (all 3 like it): weight 500 -> 600
d  Input, beside "Work email": "you@example.com" -> "name@company.example.com"
e  Help x2 ("We'll send a confirmation...", "Use a mix of letters...") (all 2 like it): text colour grey #98a2b3 -> grey #858d9d (darker)
f  Button "Create account": height 40px -> 44px
END
if sed -n 3,9p out | cmp -s - want; then ok; else no "the list, line for line"; fi
if [ -s diff.png ] && [ -s diff.state.json ]; then ok; else no "a picture and what it was made from"; fi
cp diff.png plain.png
check "no difference" 0 "No visible difference." -- before.html before.html --out same.png
check "json" 0 '"total": 10' ',"picture": "' ',"engine": "diff-anything"' -- before.html after.html --width 380 --json --out j.png
if grep -q pageFile out; then no "a page nobody asked for"; else ok; fi
check "json with a page" 0 ',"pageFile": "' -- before.html after.html --json --html page.html --out j.png
check "the page, through page" 0 '"total": 10' ',"picture": "' -- page page.html --png again.png
check "the page, through render" 0 '"total": 10' -- render page.html --png again2.png
if cmp -s again.png j.png && cmp -s again.png again2.png; then ok; else no "a page gives the picture it was made for"; fi
check "the page as --out" 0 "diff-anything annotate $work/old.png" -- before.html after.html --out old.html
[ -s old.html ] && ok || no "the page as --out"
check "every option" 0 "without your words yet: " -- --side --bands --fit 1200 --close-ups none --labels "Old, New" --theme none before.html after.html --out all.png
for part in "" more page pictures; do check "help $part" 0 "diff-anything" -- --help $part; done
check "nothing given" 0 "Two steps:" --
if "$program" --help more | grep -q "probe\|render\|read-pictures"; then no "what is not for agents is in the help"; else ok; fi

# Say what they mean. Each of these is one annotation with one title and one sentence.
for form in 'a: Soft | It fades' '[a]: Soft | It fades' 'A: Soft | It fades' '- a: Soft | It fades' '**a**: Soft | It fades' \
  'a: Soft — It fades' '```\na: Soft | It fades\n```' '\n\na : **Soft** | It fades\n\n' 'a: Soft | It\nfades' 'a, b: Soft | It fades' 'a and b: Soft | It fades' 'a - b: Soft | It fades'; do
  understood "clear\n$form" "form: $form" 0 '"title":"Soft"' '"say":"It fades"' "(values only: " -- annotate diff.png
done
say 'clear\n# Easier to read\nb c f: More room | Bolder labels.\nhide d\n' "together" 0 \
  "  added by the tool: ? Border colour | The edge is fainter: contrast on white 1.5 -> 1.2 (3 is the minimum for a field or button edge). Was this intended?" "(values only: e)" "(left off: d. Tell the person.)" "a: you said nothing about its !" -- annotate diff.png
say 'a?: Field borders | Do they still read as fields?' "a fix is one line" 0 "  (kept from before: the headline, b c f)" "(left off: d." "Done." -- annotate diff.png
if cmp -s diff.png plain.png; then no "a check is on the picture"; else ok; fi
say '' "redrawn another way" 0 "Done." -- annotate diff.png --stack
say 'c: Bolder | Is it?' "a question is a check" 0 "(c asks something, so it is drawn as a check)" -- annotate diff.png
say 'clear a c b\nhide a' "clear some" 0 "(kept from before: the headline, f)" "(left off: d a." -- annotate diff.png
understood '{"notes":[{"changes":["a"],"title":"T","say":"S?","check":true}]}' "json with letters" 0 '"say":"S?"' '"check":true'  -- annotate diff.png
say '{"headline":"H","notes":[{"changes":[3,5],"title":"T","properties":["Border colour"],"say":"S"}],"rest":"hide"}' "a notes file as it always was" 0 "(left off: " -- annotate diff.png
say '4: Name | One element\nzoom f' "by number" 0 "Drawn: " -- annotate diff.png
say 'a: T | S' "in one go" 0 "Drawn: " -- before.html after.html --width 380 --notes - --out once.png
echo 'a: T | S' > notes.txt
check "said twice" 0 "  (kept from before: " -- annotate diff.png --notes notes.txt
echo 'b: From a file | S' > notes.txt
kept=diff.state.json; check "from a file" 0 '"title":"From a file"' -- annotate diff.png --notes notes.txt
kept=
say 'a: T | S' "json after words" 0 '"written": true' -- annotate diff.png --json

understood 'clear\nc: bolder labels | all three\n?a: Edge | Too faint?' "a check with its mark in front" 0 '"title":"Bolder labels"' '"say":"Too faint?"' -- annotate diff.png
say '# x\na: Edge' "annotated somewhere else" 0 "Drawn: $work/other.png" "$work/other.small.png" -- annotate diff.png --out other.png
[ -s other.small.png ] && ok || no "a small copy"

# Annotations that would run into each other get room.
wide=$here/../dev/bench/pairs/nav-header
check "a wide piece" 0 "without your words yet: " -- "$wide/before.html" "$wide/after.html" --width 1000 --out wide.png
if grep -q "run into each other" out; then no "annotations run into each other"; else ok; fi
say '# Shorter menu, heading on two lines\nb: Docs moved\nf?: Heading | Two lines now?' "a wide piece with words" 0 "Done." -- annotate wide.png --html wide.html
if grep -q "note-rows .note-row > .prop" wide.html; then ok; else no "long values were not given room"; fi

# Only on a picture somebody wrote on does a line go on over it, to what it is about. As data it is as it was.
check "nobody wrote on it" 0 "without your words yet: " -- "$wide/before.html" "$wide/after.html" --width 1000 --out bare.png --html bare.html
say '{"notes":[{"changes":[2],"title":"T"}]}' "notes with --json" 0 '"written": true' -- "$wide/before.html" "$wide/after.html" --width 1000 --out data.png --html data.html --notes - --json
if grep -q "path.reached" wide.html && ! grep -q "path.reached" bare.html data.html; then ok; else no "lines go on only where somebody wrote"; fi

# One element with two notes has its values once: where its letter is.
say '# T\n3: By number\nc: By letter' "two notes on one element" 0 "Drawn: " -- annotate wide.png --html twice.html
if grep -q '"once"' twice.html; then ok; else no "values are given once"; fi

# A long page of text: what changed has the words round it and its heading, and the same change is said once.
for side in before after; do
  { echo '<style>body{font:15px serif}</style><h1>Terms</h1>'
  for part in 1 2 3 4; do echo "<h2>Part $part</h2>"; for line in 1 2 3 4 5 6 7 8 9 10 11 12; do
    echo "<p>Clause $part.$line. The supplier keeps a record of all work under this part, in a form that the customer can read, and gives a copy of it when it is asked for.</p>"
  done
  days=30; [ $side = after ] && days=45
  echo "<h2>Paying for part $part</h2><p>An undisputed invoice is paid within $days days of the date on which it is received.</p>"
  done; } > long-$side.html
done
check "a long page" 0 '4 differences on "Terms"' 'a b c d  Paragraph x4, the same in each: "30" -> "45"' 'c in "Paying for part 3", now: ' 'invoice is paid within 45 days of the date' -- long-before.html long-after.html --out long.png

# Saved under the name that was asked for.
check "no name given" 0 "diff-anything annotate $work/diff.png --out THE-FILE-YOU-WERE-ASKED-FOR.png" -- before.html after.html
check "a name given" 0 "diff-anything annotate $work/named.png <<" -- before.html after.html --out named.png
say 'a: T | S' "under another name" 0 "Drawn: $work/asked.png" -- annotate named.png --out asked.png
if [ -s asked.png ] && [ -s asked.state.json ] && [ -s named.png ]; then ok; else no "under another name"; fi
say 'a: T | S' "the name that stands for one" 1 "Put the name of the file" -- annotate named.png --out THE-FILE-YOU-WERE-ASKED-FOR.png

echo mine > taken.small.png
check "somebody's own small picture" 1 "Choose another --out" -- before.html after.html --out taken.png
if [ "$(cat taken.small.png)" = mine ]; then ok; else no "somebody's own small picture: written over"; fi

# A short page: a changed word has its sentence, also where the word is in bold.
for days in 14 30; do echo "<p>You may cancel within <b>$days</b> days of paying.</p><p>Bring it back by $days pm, or pay.</p>" > say-$days.html; done
check "words round a word" 0 "You may cancel within [14 -> 30] days of paying." '"Bring it back by 14 pm, or pay." -> "Bring it back by 30 pm, or pay."' -- say-14.html say-30.html --out say.png


# Two pictures: where things are, and names from whoever looks.
check "two pictures" 0 " px from the left and " "give each a title" -- "$here/../dev/pictures/spacing-before.png" "$here/../dev/pictures/spacing-now.png" --out p.png
check "the same picture" 0 "No visible difference." -- plain.png plain.png --out same.png
say '# Moved\na?: The form | Is it lower?' "pictures with words" 0 "Drawn: " -- annotate p.png
say 'a: It is a good deal lower on the page than it was before.' "pictures need titles" 1 "a: needs a title." -- annotate p.png

# What is wrong, and nothing drawn.
rm -f no.png
check "one file" 1 "Give two HTML files" -- before.html
check "no such file" 1 "No such file: nope.html" -- before.html nope.html --out no.png
check "unknown option" 1 "There is no option --wide. See diff-anything --help." -- before.html after.html --wide 3 --out no.png
check "not a number" 1 '--width takes a whole number of pixels, not "wide".' -- before.html after.html --width wide --out no.png
check "a page and a picture" 1 "Give two of a kind" -- before.html diff.png --out no.png
cp after.html after.keep
check "over an input" 1 "write over" -- before.html after.html --out after.html
if cmp -s after.html after.keep; then ok; else no "an input was written over"; fi
echo '{"mine":1}' > no.state.json
check "over somebody's file" 1 "is something else" -- before.html after.html --out no.png
if [ "$(cat no.state.json)" = '{"mine":1}' ]; then ok; else no "somebody's file was written over"; fi
rm no.state.json
say 'a: T\n\nk: T | S' "no such letter" 1 'line 3: there is no "k". The differences here are a to f.' -- before.html after.html --notes - --out no.png
if [ -e no.png ]; then no "a picture was drawn all the same"; else ok; fi
touch -r diff.png before-it
say '' "nothing said" 1 "Nothing to draw. Send lines on stdin" -- annotate diff.png
say 'Rounder corners all over' "no letter" 1 'names no difference. Start it with the letters it is about:' "a: Rounder corners all over" -- annotate diff.png
say '{"notes":[{"changes":[99]}]}' "no such number" 1 'note 1: there is no "99".' -- annotate diff.png
say '{"notes":[\n}' "broken json" 1 "The JSON does not parse: " "line 2" -- annotate diff.png
if newer diff.png before-it; then no "drawn again after a mistake"; else ok; fi
check "drawn for a copy" 0 "without your words yet: " -- before.html after.html --width 380 --out first.png
cp first.png copy.png
say '# Softer\na: T | S' "a picture that was copied" 0 "Drawn: " -- annotate copy.png
say '# Softer\na: T | S' "its own width again" 0 "Drawn: " -- annotate first.png --width 380
say '# Softer\na: T | S' "another width" 1 "This was measured 380 wide" -- annotate first.png --width 500
say '# Softer\na: T | S' "named by its small copy" 0 "Drawn: $work/first.png" -- annotate first.small.png
printf '<body style="width:300px"><p>Stay</p><button>Send</button></body>' > was.html
printf '<body style="width:300px"><p>Stay</p><button style="height:60px">Send</button><p>Boost</p></body>' > now.html
check "two to mix up" 0 "a  " "b  " -- was.html now.html --out mixed.png
say '# Boost added, taller button\na: Boost row | A new line at the end' "the wrong letter" 0 'a: is about "Boost", and that is b.' -- annotate mixed.png
printf '<body style="width:400px"><p>Your refund arrives in 5 days. We email you when it is sent.</p></body>' > was.html
printf '<body style="width:400px"><p>The money is on your card within 5 days, and a mail follows.</p></body>' > now.html
printf '<body style="width:400px"><p>The money is on your card within 5 weeks, and a mail follows.</p></body>' > late.html
check "a fact that stayed" 0 "in both versions, so neither new nor changed: 5 days" -- was.html now.html --out same.png
say '# Refund reworded\na: Refund | The promise is shorter' "a promise that did not change" 0 'a: says "shorter", but 5 days is the same in both versions' -- annotate same.png
check "another unit" 0 "facts changed: 5 days -> 5 weeks" -- was.html late.html --out late.png
printf '<table><tr><th>Time<th>Tue<th>Wed<tr><td>14:00<td>Yoga<td>Rowing<tr><td>18:00<td>Boxing<td>Yoga</table>' > was.html
printf '<table><tr><th>Time<th>Tue<th>Wed<tr><td>14:00<td>Boxing<td>Rowing<tr><td>18:00<td>Climbing<td>Yoga</table>' > now.html
check "a slot taken over" 0 '"Yoga" is out of this place only, still in column "Wed", row "18:00"' -- was.html now.html --out slot.png
check "nothing to annotate" 1 "was not drawn by diff-anything. First run:" -- annotate nowhere.png --notes notes.txt
echo '<p>More</p>' >> after.html
check "the files moved on" 1 "have changed since this was drawn" -- annotate diff.png --notes notes.txt
echo '{ "accent": ' > diff-theme.json
check "a broken theme that was found" 1 "diff-theme.json is not a theme" -- before.html after.html --out no.png
rm diff-theme.json
[ ! -d /proc/self/fd ] || check "cannot save" 2 "could not be saved" -- before.html after.html --out /proc/self/fd/x.png

# The files a page links to, the same ones inline.sh finds.
mkdir -p site/css site/img
printf 'p { color: red } @import "more.css" screen;' > site/css/a.css
printf 'b { background: url(../img/dot.svg) }' > site/css/more.css
printf '<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>' > site/img/dot.svg
echo secret > site/notes.txt
printf '%s\n' '<link rel="stylesheet" href="/site/css/a.css?v=2"><link rel="icon" href="gone.ico">' '<img src="img/dot.svg" alt=""><img src="notes.txt">' '<link href=gone.css rel=stylesheet media="print">' '<style>i{background:url( "gone.png" )} u{background:url(data:x)}</style><a href="/etc/passwd">x</a><SCRIPT>1</SCRIPT>' > site/page.html
"$program" site/page.html before.html --out linked.html > out 2> err
sh "$here/../skills/diff-anything/scripts/inline.sh" site/page.html 2> missing | sed 's|</SCRIPT|<\\/SCRIPT|' > inlined; echo >> inlined
# Some Macs come with an awk that the script fails in. Then what it should give is written out here.
if grep -q 'could not be put in' missing; then
  echo "The skill's own inline.sh failed on this machine, so there is nothing to compare with:"; head -5 missing | cut -c1-300
  printf 'Not found, so not shown: gone.css\nNot found, so not shown: gone.png\n' > missing
  dot="data:image/svg+xml;base64,$(base64 < site/img/dot.svg | tr -d '\r\n')"
  printf '%s\n' "<style>p { color: red } @media screen {b { background: url($dot) }}</style><link rel=\"icon\" href=\"gone.ico\">" "<img src=\"$dot\" alt=\"\"><img src=\"notes.txt\">" '<style media="print"></style>' '<style>i{background:url( "gone.png" )} u{background:url(data:x)}</style><a href="/etc/passwd">x</a><SCRIPT>1<\/SCRIPT>' > inlined; echo >> inlined
fi
if cmp -s err missing; then ok; else no "links that lead nowhere"; fi
sed -n '/id="diff-anything-before"/,/^<\/script>$/p' linked.html | sed '1d;$d' > put
if grep -q 'data:image/svg' put && cmp -s put inlined; then ok; else no "files put in the page"; diff put inlined | head; fi

# A picture that could not be loaded is as big as what its alt says, as in Chrome.
printf '<!doctype html><style>body{margin:10px;font:16px/1.4 Arial}img{width:120px;height:80px}</style><p><img src="gone.png" alt="Logo"></p><p><img src="gone.png" alt=""></p>' > gone.html
echo 'JSON.stringify([...document.querySelectorAll("img")].map((one) => one.getBoundingClientRect()).map((box) => [box.width < 80, Math.round(box.height)]))' > gone.js
if [ "$("$program" probe gone.html gone.js 640)" = '[[true,22],[false,80]]' ]; then ok; else no "a picture that is not there"; fi

# Boxes that shrink to fit, fields and pictures as wide as a share, and what only looks like a table, against what Chrome said of the same page.
cat > boxes.html <<'PAGE'
<!doctype html><style>body{margin:0;width:400px;font:16px/20px Arial}i{display:inline-block;width:40px;height:10px}.r{display:flex;width:200px}</style>
<div style="display:table"><p style="margin:0;width:70px;height:30px" id=a></p></div>
<div style="width:50px"><div style="display:inline-flex" id=b><i></i><i></i></div></div>
<div style="float:left" id=c><img style="width:100%;height:9px" width=80 src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='80' height='20'/%3E"></div><div style="clear:both"></div>
<div style="display:grid;width:200px;grid-template-columns:1fr 1fr"><div id=d><img style="display:block;max-width:100%" width=180 height=9></div><div></div></div>
<div class=r><input type=checkbox id=e style="margin:0"><i style="height:33px"></i></div>
<div style="width:60px"><a style="padding:0 5px" id=f> <i style="width:90px"></i></a></div>
<div style="width:100px" id=g><i style="width:50%"></i><i style="width:50%"></i></div>
<div style="display:flex;flex-wrap:wrap;width:1200px" id=h><div style="flex:0 0 auto;width:33.33333333%"><i></i></div><div style="flex:0 0 auto;width:66.66666667%"><i></i></div></div>
<div style="overflow:hidden"><div style="float:left;width:30px;height:30px;margin-top:4px"></div><i></i><div style="float:right;width:20px;height:5px" id=j></div></div>
<select multiple size=3 style="line-height:60px"><option id=k>One</select>
PAGE
cat > boxes.js <<'PAGE'
JSON.stringify([...'abcdefghj'].map(n=>document.getElementById(n)).map(e=>{let r=e.getBoundingClientRect();return e.id+[r.left,r.width,r.height].map(Math.round)}).concat(document.getElementById('k').offsetHeight<25))
PAGE
if [ "$("$program" probe boxes.html boxes.js 640)" = '["a0,70,30","b0,80,10","c0,36,20","d0,100,9","e0,13,33","f0,100,18","g0,100,20","h0,1200,20","j380,20,5",true]' ]; then ok; else no "boxes as in Chrome"; fi

# A table that says how a grid places things, one taller than its rows, a switch with a knob, a number field, a link round
# an icon, the empty picture of one dot, and a button that is an <input>.
cat > more.html <<'PAGE'
<!doctype html><style>body{margin:0;font:16px/24px sans-serif}table{border-spacing:0}td{padding:0}p{margin:0}</style>
<table style="align-items:center"><tr><td>a<br>b<td id=a>c</table>
<table style="height:180px"><thead><tr><td>a</thead><tr id=b><td>a<br>b<tr id=c><td>c</table>
<p style="height:30px"><input type=checkbox class=s id=d><style>.s{appearance:none;width:40px;height:20px}.s::after{content:"";display:block;width:16px;height:16px}</style></p>
<p style="font-size:16px;line-height:1.5"><a style="margin:0 4px;background:red"><i style="font-size:40px;vertical-align:middle">x</i> y</a></p><p id=e></p>
<img id=f src="data:image/gif;base64,R0lGODlhAQABAAAAACwAAAAAAQABAAA=" width=9 height=7><input type=submit value=Send id=g><input type=number min=1 max=9 id=h><input type=number min=1 max=99 id=j>
PAGE
cat > more.js <<'PAGE'
(()=>{let b=n=>document.getElementById(n).getBoundingClientRect();let g=document.getElementById('g');return JSON.stringify([b('a').height,b('b').height,b('c').height,b('d').width,b('d').height,Math.round(b('e').top),document.getElementById('f').naturalWidth,g.childNodes.length,g.textContent,b('j').width-b('h').width>5,b('h').width<60])})()
PAGE
if [ "$("$program" probe more.html more.js 640)" = '[48,104,52,40,20,318,1,0,"",true,true]' ]; then ok; else no "more boxes as in Chrome"; fi

# What a script changes and changes back is as it was: a part that was a box of its own, words beside something that
# floats, and a page that was not shown for a while.
cat > back.html <<'PAGE'
<!doctype html><style>body{margin:0;font:16px/24px sans-serif;width:300px}</style>
<table><tr><td><a>one two</a> three<td>four</table><p>a <a>words <i>here</i></a> b</p>
<div style="width:153px"><b style="display:block">Count <small style="float:right;line-height:40px">2/28/2015</small></b><a>How have you been? I was</a></div>
PAGE
cat > back.js <<'PAGE'
(()=>{let all=[...document.body.querySelectorAll('*')],b=()=>all.map(e=>[...e.getClientRects()].map(r=>[r.x,r.y,r.width,r.height].join())).join('|'),was=b(),out=[];
for(let how of ['block','inline-block','flex','none']){for(let e of document.querySelectorAll('a,body'))e.style.display=how;out.push(b()!=was);for(let e of document.querySelectorAll('a,body'))e.style.display='';out.push(b()==was)}return String(out.every(Boolean))})()
PAGE
if [ "$("$program" probe back.html back.js 640)" = true ]; then ok; else no "changed and changed back"; fi

# How big fields are by themselves, in a typeface that is told by its numbers: as in Chrome.
cat > fields.html <<'PAGE'
<!doctype html><style>body{margin:0;font:16px/24px monospace}input,textarea{font:16px/20px monospace;padding:6px 12px;border:1px solid;margin:0}p{margin:0}</style>
<p><input type=range id=a></p><p><input type=checkbox id=b></p><p><input type=search style="width:200px" id=c></p><p><input type=date style="width:200px" id=d></p>
<p><textarea rows=2 style="width:90px" id=e></textarea></p>
PAGE
printf '%s' "JSON.stringify([...'abcde'].map(n=>{let r=document.getElementById(n).getBoundingClientRect();return [r.width,r.height]}))" > fields.js
if [ "$("$program" probe fields.html fields.js 640)" = '[[155,30],[13,13],[200,34],[226,36],[116,54]]' ]; then ok; else no "fields as in Chrome"; fi

# A transition is drawn at its end, a filter in a drawing does all its steps, and one that isn't there does nothing.
cat > ends.html <<'PAGE'
<!doctype html><style>body{margin:0}div{width:40px;height:40px;background:red;transition:all 9s}.on{background:lime;width:80px}svg{display:block}</style><div id=a></div>
<svg width=40 height=40><filter id=f color-interpolation-filters=sRGB x=0 y=0 width=1 height=1><feFlood flood-color=blue result=b /><feColorMatrix in=SourceGraphic values="0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 1 0"/><feBlend in2=b mode=screen /></filter><rect width=40 height=40 fill=red filter="url(#f)"/></svg>
<svg width=40 height=40><rect width=40 height=40 fill=lime filter="url(#none)"/></svg><script>document.body.offsetWidth;document.getElementById('a').className='on'</script>
PAGE
cat > plain.html <<'PAGE'
<!doctype html><style>body{margin:0}div{height:40px;width:40px}</style><div style="background:lime;width:80px"></div><div style="background:cyan"></div><div style="background:lime"></div><script></script>
PAGE
echo '""' > one.js
"$program" probe ends.html one.js 200 "$work/ends.png" 150 > /dev/null 2>&1; "$program" probe plain.html one.js 200 "$work/plainly.png" 150 > /dev/null 2>&1
if [ -s ends.png ] && cmp -s ends.png plainly.png; then ok; else no "the end of a transition, and filters in a drawing"; fi

# Lengths come out as in Chrome to the last fraction: shares of a width, spacing, table columns and padding in percent in a cell.
cat > parts.html <<'PAGE'
<!doctype html><style>*{box-sizing:border-box}body{margin:0;width:1200px}table{border-spacing:0;width:500px}i{display:inline-block;height:9px}</style>
<div style="display:flex;width:1116px"><b id=f style="flex:0 0 58.33333%"></b></div>
<div id=a style="width:37.1289%"><p id=b style="width:41.66666667%;padding:1px 46.24px"></p></div>
<table><tr><td style="padding:1.5%" id=c><i style="width:31px"></i><td style="padding:0" id=d><i style="width:47.3px"></i><td style="padding:0;width:20%" id=e><i style="width:11px"></i></table>
PAGE
printf '%s' "[...'abcdef'].map(n=>document.getElementById(n).getBoundingClientRect().width*128).join()+' '+getComputedStyle(b).paddingLeft+' '+getComputedStyle(c).paddingLeft" > parts.js
if [ "$("$program" probe parts.html parts.js 1200)" = '57029,23762,20271,30929,12800,83327 46.24px 7.5px' ]; then ok; else no "fractions of a pixel as in Chrome"; fi

# A script file beside each page runs, each side its own. One that no tag names is not read, and no module from a file.
mkdir -p old new; echo '<p id=a>a</p><p id=m>m</p><script src="js/own.js?v=1"></script><script type=module src="js/module.js"></script>' | tee old/page.html > new/page.html
mkdir -p old/js new/js; echo 'a.textContent = "It says ten"; var s = document.createElement("script"); s.src = "js/other.js"; document.body.append(s)' > old/js/own.js; sed 's/says ten/says twelve/' old/js/own.js > new/js/own.js
for side in old new; do echo "m.textContent = '$side module'" > $side/js/module.js; echo "m.textContent = '$side other'" > $side/js/other.js; done
check "script files beside the pages" 0 '1 difference' 'twelve' 'as a browser runs no module from a file: js/module.js' -- old/page.html new/page.html --out own.png < /dev/null

# Script that cuts words in the middle of an emoji leaves half a letter.
printf 'document.body.textContent = "ab\\u{1F4E3}".slice(0, 3); String(document.body.textContent.length)' > half.js
if [ "$("$program" probe gone.html half.js 640 2>&1)" = 3 ]; then ok; else no "half an emoji"; fi

# A long list where everything changed. Its boxes have sizes of their own, as each machine has other typefaces. It takes some 8 seconds, and took 45 when each thing was held against all the others.
long() { awk -v by="$1" 'BEGIN { print "<style>.row *{width:9em;font-size:16px;line-height:20px}.row{display:flex;gap:8px;padding:" by "px}</style><div class=list>"; for (i = 1; i <= 700; i++) printf "<div class=row><b>Person %d</b><span>%d points</span><i>Team %d</i></div>\n", i, i * by, i % 7; print "</div>" }'; }
long 4 > long-before.html; long 5 > long-after.html; from=$(date +%s)
check "a long list" 0 "555 differences" -- long-before.html long-after.html --out long.png < /dev/null
took=$(($(date +%s) - from)); if [ $took -le 35 ]; then ok; else no "a long list took $took seconds"; fi

echo "$passed passed, $failed failed"
[ "$failed" = 0 ]
