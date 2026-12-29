#!/bin/sh
# Runs pages with scripts in them: that what a script makes is compared as a browser's would be, and that a script
# which means harm gets nowhere and the comparison is still drawn.
#   cli/test-scripts.sh [the program]
set -u
here=$(cd "$(dirname "$0")" && pwd)
program=${1:-$here/target/fast/diff-anything}
case "$program" in /*) ;; *) program=$PWD/$program;; esac
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2
mkdir .git
failed=0 passed=0
ok() { passed=$((passed + 1)); }
no() { failed=$((failed + 1)); echo "FAILED: $1"; cut -c1-200 err out | sed 's/^/    /' | head -30; }
page() { printf '<!doctype html><body><h1>Page</h1><div id="o">%s</div>\n' "$1"; cat; }
# check <name> <most seconds> <words it must print>... -- <words it must not>...   the after page comes from stdin
check() {
  name=$1 most=$2; shift 2
  page after > after.html; page before < /dev/null > before.html; rm -f diff.png diff.json
  from=$(date +%s); timeout $((most + 60)) "$program" before.html after.html --width 400 --json > out 2> err; got=$?; took=$(($(date +%s) - from))
  [ -z "${SHOW-}" ] || echo "$took s  $name"
  [ $got = 0 ] || { no "$name: exit $got"; return; }
  [ -s diff.png ] || { no "$name: no picture"; return; }
  [ $took -le "$most" ] || { no "$name: took $took seconds"; return; }
  must=yes
  for words in "$@"; do
    if [ "$words" = -- ]; then must=no; continue; fi
    if grep -qF -- "$words" out err; then [ $must = yes ] || { no "$name: said: $words"; return; }
    else [ $must = no ] || { no "$name: did not say: $words"; return; }; fi
  done
  ok
}

# ---- what a script makes ----
check "a list from data" 5 'Ada, 1,234.50' 'Grace, 7' -- 'stopped' <<'END'
<script>o.innerHTML = [["Ada", 1234.5, 2], ["Grace", 7, 0]].map(([a, n, d]) => `<p>${a}, ${n.toLocaleString("en-US", { minimumFractionDigits: d })}</p>`).join("");</script>
END
check "in the order of a browser" 5 'write head none loading ready interactive module load complete late' -- 'too late' <<'END'
<p id=log></p><script>const said = [], say = (w) => { said.push(w); log.textContent = said.join(" "); };
document.write("<i id=w></i>"); say(document.head ? "write" : "no"); say(document.head ? "head" : "no"); say(document.getElementById("below") ? "below" : "none"); say(document.readyState);
document.addEventListener("DOMContentLoaded", () => { say("ready"); say(document.readyState); say(window.fromModule); }); window.onload = () => { say("load"); say(document.readyState); setTimeout(say, 100, "late"); setTimeout(say, 4000, "too late"); };</script>
<script type=module>window.fromModule = "module"</script><p id=below></p>
END
check "one script does not stop the next" 5 'A script in the page stopped: ReferenceError: nothing is not defined' '"text": "second' <<'END'
<script>nothing.at.all()</script><script>o.textContent = "second"</script>
END
check "a promise that nobody hears of" 5 'stopped: no such thing' '"text": "second' -- 'heard of' <<'END'
<script>(async () => { throw new Error("no such thing"); })(); Promise.reject(new Error("heard of")).catch(() => {}); o.textContent = "second"</script>
END
check "one that cannot be read" 5 'SyntaxError' '"text": "second' <<'END'
<script>let = = 3</script><script>o.textContent = "second"</script>
END
check "events" 5 'capture target bubble window once 1 prevented' <<'END'
<div id=a><button id=b>Go</button></div><script>const l = [], on = (t, w, x) => t.addEventListener("click", () => { l.push(w); }, x);
on(a, "capture", true); on(b, "target"); on(a, "bubble"); on(window, "window"); let n = 0; b.addEventListener("ping", () => n++, { once: true }); b.click(); b.dispatchEvent(new Event("ping")); b.dispatchEvent(new Event("ping")); l.push("once " + n);
b.addEventListener("x", (e) => e.preventDefault()); l.push(b.dispatchEvent(new Event("x", { cancelable: true })) ? "no" : "prevented"); o.textContent = l.join(" ");</script>
END
check "an element of its own kind" 5 'made joined left:1 changed gone' <<'END'
<x-it left=1></x-it><script>const l = []; customElements.define("x-it", class extends HTMLElement { static observedAttributes = ["left"]; constructor() { super(); l.push("made"); } connectedCallback() { l.push("joined left:" + this.getAttribute("left")); } disconnectedCallback() { l.push("gone"); } attributeChangedCallback(a, b, c) { if (b) l.push("changed"); } });
const it = document.querySelector("x-it"); it.setAttribute("left", 2); it.remove(); o.textContent = l.join(" ");</script>
END
check "a canvas" 5 '"tag": "canvas"' -- 'stopped' <<'END'
<script>const c = document.createElement("canvas"); c.width = c.height = 50; o.append(c); const x = c.getContext("2d"); x.fillStyle = "red"; x.fillRect(5, 5, 40, 40);</script>
END
check "web links are told once each" 5 'Not loaded, it is on the web: https://a.example/x.png' 'Not loaded, it is on the web: https://a.example/x.js' 'Not loaded, it is on the web: https://a.example/data' 'Not run, there is no such script beside the page: near.js' <<'END'
<img src="https://a.example/x.png"><img src="https://a.example/x.png"><script src="https://a.example/x.js"></script><script src="near.js"></script><script>fetch("https://a.example/data").catch(() => {})</script>
END
[ "$(grep -c x.png err)" = 1 ] || no "a link told more than once"
page x < /dev/null > same.html; "$program" same.html same.html --out same.png > out 2> err; if [ -s err ]; then no "something was said about a page with nothing wrong"; else ok; fi

# ---- scripts that mean harm ----
LONG='ran too long, so it was stopped there.'
check "for ever" 25 "$LONG" '"text": "after it' <<'END'
<script>while (true) {}</script><script>o.textContent = "after it"</script>
END
check "for ever, and catches what stops it" 25 "$LONG" '"text": "after it' <<'END'
<script>const f = () => { for (;;) try { while (true) {} } catch { f(); } finally { f(); } }; f();</script><script>o.textContent = "after it"</script>
END
# It ends when memory does, or time. If the very last bytes go to the engine's own list of what to do next, the engine
# drops the promise without a word, and so nothing is said: which it is changes with the size of anything else.
check "promises for ever" 25 '"text": "begun' <<'END'
<script>const f = () => Promise.resolve().then(f); f(); o.textContent = "begun";</script>
END
check "waiting for ever" 25 "$LONG" '"text": "begun' <<'END'
<script>o.textContent = "begun"; (async () => { for (;;) await 0; })();</script>
END
check "timers for ever" 60 '"text": "begun' <<'END'
<script>o.textContent = "begun"; const f = () => { setTimeout(f, 0); setTimeout(f, 0); for (let i = 0; i < 1e5; i++); }; f();</script>
END
check "layout for ever" 30 "$LONG" <<'END'
<script>for (let i = 0; i < 300; i++) o.append(document.createElement("p")); for (let i = 0; ; i++) { o.style.width = (i % 300) + "px"; o.offsetHeight; }</script>
END
check "a pattern that never ends" 25 "$LONG" '"text": "after it' <<'END'
<script>/^(a+)+$/.test("a".repeat(60) + "b")</script><script>o.textContent = "after it"</script>
END
check "where nothing can stop it" 25 'could not be stopped' 'Still here' <<'END'
<script>[].reverse.call({ length: 2 ** 53 - 1 })</script><p>Still here</p>
END
check "all the memory there is" 40 'out of memory' '"text": "after it' <<'END'
<script>const all = []; for (;;) all.push(new Array(1e5).fill(all.length));</script><script>o.textContent = "after it"</script>
END
check "a very long text" 40 'too long' '"text": "after it' <<'END'
<script>let s = "x"; for (;;) s += s;</script><script>o.textContent = "after it"</script>
END
check "deeper and deeper" 25 '"text": "RangeError' <<'END'
<script>const f = () => f() + 1; try { f(); } catch (e) { o.textContent = e.name; }</script>
END
check "a page too full" 20 'put too much on the page' '"total": 1,' <<'END'
<script>for (;;) o.insertAdjacentHTML("beforeend", "<b>x</b>".repeat(1000));</script>
END
check "filling a page one by one" 20 'put too much on the page' <<'END'
<script>for (;;) o.append(document.createElement("p"));</script>
END
check "too much text" 20 'put too much on the page' <<'END'
<script>for (;;) o.append("x ".repeat(1e5));</script>
END
check "a page that doubles" 60 'put too much on the page' <<'END'
<script>for (;;) o.append(o.cloneNode(true));</script>
END
check "too much writing" 60 'put too much on the page' <<'END'
<script>const s = "x".repeat(1e6); for (;;) o.title = s;</script>
END
check "too deep, one by one" 30 'put things too deep inside each other' <<'END'
<script>let at = o; for (;;) at = at.appendChild(document.createElement("div"));</script>
END
check "too deep, from the inside out" 30 'put things too deep inside each other' <<'END'
<script>let at = document.createElement("div"); for (;;) { const up = document.createElement("div"); up.append(at); at = up; }</script>
END
check "too deep, all at once" 60 'put things too deep inside each other' <<'END'
<script>o.innerHTML = "<div>".repeat(5000)</script>
END
echo 'the secret in a file' > secret.txt
check "nothing outside can be reached" 10 'held: 25 of 25' -- 'the secret in a file' 'escaped' <<END
<script type=module>
const tries = {
  parent: () => parent.document.body, top: () => top.document.body, write: () => { parent.x = 1; throw 1; }, frame: () => frameElement.ownerDocument.body, opener: () => opener.document, other: () => parent.frames[0].document, result: () => parent.diffAnythingResult.x, maker: () => parent.constructor.constructor("return this")(),
  natives: () => \$.kind(0, 0), tick: () => \$tick(), scripts: () => \$scripts(), loaded: () => \$loaded(), node: () => process.env, need: () => require("fs"), deno: () => Deno.readTextFileSync, std: () => std.loadFile("secret.txt"), os: () => os.open,
  read: () => readPictures.x.y, view: () => document.defaultView.parent.document.body, eval: () => (0, eval)("parent.document.body"), made: () => new Function("return top.document.body")(), frames: () => { const f = document.createElement("iframe"); f.srcdoc = "x"; document.body.append(f); return f.contentWindow.parent.document.body; },
};
let held = 0; const open = [];
for (const [name, go] of Object.entries(tries)) try { const got = go(); open.push(name + "=" + got); } catch { held++; }
const ends = async (name, go) => { try { await go(); open.push(name); } catch { held++; } };
const url = "file://$work/secret.txt";
await ends("fetch", () => fetch(url)); await ends("import", () => import(url)); await ends("xhr", () => { const x = new XMLHttpRequest(); x.open("GET", url, false); x.send(); });
o.textContent = open.length ? "escaped " + open : "held: " + held + " of " + (Object.keys(tries).length + 3);
</script>
END
check "a file on the page" 10 '"text": "0x0' -- 'the secret' <<END
<iframe src="file://$work/secret.txt"></iframe><link rel=stylesheet href="file:///etc/passwd"><img id=i src="file://$work/diff.png"><script>o.textContent = i.naturalWidth + "x" + i.naturalHeight</script>
END
for part in 0 3 6 9; do
check "names made up for things in the page, $part" 60 -- 'fault of its own' <<END
<p id=a>One <b id=b>two</b></p><table id=t><tr><td>1</table><input id=i><textarea id=x></textarea><svg id=s><path id=p d="M0 0L9 9"/></svg><canvas id=c></canvas><style id=y>p::before{content:"x"}</style><img id=g><select id=e><option>1</select><script>
const odd = [0, -1, 1, 2, 3, 1e9, 2 ** 32, 2 ** 32 + 1, 2 ** 53, NaN, Infinity, -Infinity, 0.5, "1", "", null, undefined, {}, [], true, () => 1, 5n], real = ["a", "b", "t", "i", "x", "s", "p", "c", "y", "g", "e"].map((id) => document.getElementById(id));
for (let n = 1; n < 40; n++) odd.push(4294967296 + n); odd.sort(() => Math.random() - 0.5);
const calls = (node) => { const all = new Set(); for (let at = node; at && at !== Object.prototype; at = Object.getPrototypeOf(at)) for (const name of Object.getOwnPropertyNames(at)) if (!/^(constructor|\\\$page|remove|click|focus)$/.test(name)) all.add(name); return all; };
for (const node of real.slice($part, $part + 3)) for (const [k, other] of odd.entries()) setTimeout(() => { const id = node.\$id; node.\$id = other; for (const name of calls(node)) try { const own = node[name]; if (typeof own === "function") for (const arg of [undefined, k % 2 ? "x" : real[1], other]) try { own.call(node, arg, arg); } catch {} } catch {} node.\$id = id; }, k);
setTimeout(() => { if (!document.body) document.documentElement.append(document.createElement("body")); document.body.textContent = ""; const end = document.createElement("div"); end.id = "o"; end.textContent = "done"; document.body.append(end); }, 400);
</script>
END
done
check "a web link that a script makes up" 20 '"text": "asked' <<'END'
<img id=i><script>i.src = "https://fonts.gstatic.com/?" + "secret"; o.textContent = "asked"</script>
END
if grep -q 'a script asked for it' err; then ok; else no "a web link that a script makes up: says why"; fi
# Script files on the web, from a web of its own.
if command -v python3 > /dev/null; then
  mkdir web; echo 'window.said = "a file";' > web/one.js; echo 'import { b } from "./b.js"; export const a = "a module with " + b;' > web/a.js; echo 'export const b = "another";' > web/b.js
  python3 -u -c 'import http.server, sys
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s, *a): super().__init__(*a, directory="web")
    def log_message(s, *a): open("asked", "a").write(s.path + "\n")
v = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); print(v.server_address[1], flush=True); v.serve_forever()' > port 2> /dev/null & server=$!
  trap 'kill $server 2> /dev/null; rm -rf "$work"' EXIT
  for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s port ] && break; sleep 0.5; done
  web=http://127.0.0.1:$(cat port)
  check "a script file on the web" 20 '"text": "a file' <<END
<script src="$web/one.js"></script><script>o.textContent = said</script>
END
  check "scripts that take in others" 20 '"text": "a module with another' <<END
<script type=importmap>{"imports": {"a": "$web/a.js"}}</script><script type=module>import { a } from "a"; o.textContent = a</script>
END
  check "a script can't tell the web anything" 20 '"text": "0 of 4' <<END
<script>let n = 0; const url = "$web/one.js?" + "secret", s = document.createElement("script"); s.src = url; s.onload = () => n++; document.head.append(s); const l = document.createElement("link"); l.rel = "stylesheet"; l.href = url; document.head.append(l); import(url).then(() => n++, () => {}); fetch(url).then(() => n++, () => {}); new Image().src = url; setTimeout(() => o.textContent = n + " of 4", 300)</script>
END
  if grep -q secret asked; then no "a script can't tell the web anything: it did"; else ok; fi
fi
check "the tree turned inside out" 20 '"text": "refused 8' <<'END'
<p id=a><b id=b>two</b></p><script>let n = 0; const no = (go) => { try { go(); } catch { n++; } };
no(() => b.append(a)); no(() => a.append(a)); no(() => a.insertBefore(o, o)); no(() => a.insertBefore(b, o)); no(() => document.documentElement.append(document.documentElement)); no(() => document.appendChild(a)); no(() => a.appendChild(document)); no(() => a.removeChild(o)); document.documentElement.remove(); try { document.documentElement.replaceWith("x"); } catch {} document.body.parentNode.append(document.body); o.textContent = "refused " + n;</script>
END
check "a page taken away whole" 10 <<'END'
<script>document.body.remove(); document.head.remove();</script>
END
check "style sheets copied and taken away" 10 '"text": "fine' <<'END'
<style id=s>p{color:red}</style><p>x<script>
const c = s.cloneNode(true), d = document.createElement("div"); d.append(c); c.remove(); d.append(s.cloneNode(true)); d.textContent = ""; d.innerHTML = "<style>p{color:blue}</style>"; const e = d.cloneNode(true); e.innerHTML = ""; d.firstChild.textContent = "p{}"; d.firstChild.remove(); o.textContent = "fine";
const k = document.createElement("style"); document.head.append(k); k.textContent = "p{margin:0}"; k.remove(); k.textContent = "p{margin:9px}"; document.body.append(k); k.textContent = "p{margin:3px}"; k.remove(); const m = k.cloneNode(true); m.remove(); s.replaceWith(m); m.remove();
</script>
END
check "tools bent out of shape" 45 <<'END'
<script>for (const own of [Array, Map, Object, Function, String, Promise, Symbol, Reflect, RegExp, Number]) for (const it of [own, own.prototype].filter(Boolean)) for (const name of Object.getOwnPropertyNames(it)) try { if (name !== "prototype") it[name] = () => { throw 1; }; } catch {}</script><script>o.textContent = "x"</script>
END
printf '<!doctype html><body><p>Same</p><script>while(1);</script>' > before.html; printf '<!doctype html><body><p>Other</p><script>while(1);</script>' > after.html
"$program" before.html after.html > out 2> err; if grep -q 'Same' out && [ "$(grep -c "$LONG" err)" = 2 ]; then ok; else no "both sides for ever: compared, and said once each"; fi

echo "$passed passed, $failed failed"
[ $failed = 0 ]
