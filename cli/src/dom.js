// The parts of a web page's DOM that the skill's own page script uses, on top of the layout in dom.rs. `$` holds
// the functions dom.rs offers. A document is a number (0 is the page, the others are what its iframes hold) and
// so is a node in it.
(($) => {
  const pages = new Map(), G = globalThis, SVG = "http://www.w3.org/2000/svg", HTML = "http://www.w3.org/1999/xhtml";
  // The same few names are asked for again and again.
  const once = (find) => { const known = new Map(); return (name) => { let own = known.get(name); if (own === undefined) known.set(name, own = find(name)); return own; }; };
  const kebab = once((name) => name.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase()).replace(/^(webkit|moz|ms)-/, "-$1-"));
  const camel = once((name) => name.replace(/-([a-z])/g, (_, c) => c.toUpperCase()));
  const text = (value) => (value === null ? "null" : String(value));

  // ---- what is known already: see marks.rs. Of the pages in frames only, as the page itself is changed all the time ----
  const marks = $.run ? null : $.marks, NONE = Symbol();
  // What was asked of a node since its page was last another one.
  const fresh = (now) => ({ now, up: NONE, kids: null, inner: null, text: null, attributes: null, found: null, box: null, boxes: null, metrics: null, styles: null, reads: null, kept: null });
  const known = (node) => {
    const at = node.$page.mark; if (!at) return null;
    const now = marks[at], own = node.$known;
    return own !== undefined && own.now === now ? own : (node.$known = fresh(now));
  };
  // The same for what goes by the layout.
  const laid = (node, whole = false) => {
    const page = node.$page, at = page.mark; if (!at) return null;
    if (marks[0]) $.settle(page.at, node.$id, whole);
    const now = marks[at], own = node.$known;
    return own !== undefined && own.now === now ? own : (node.$known = fresh(now));
  };

  // Works something out about a node once, for as long as its page is as it is.
  if (marks) G.G$kept = (node, name, find) => { const own = laid(node); if (!own) return find(node); const all = (own.kept ||= new Map()); let value = all.get(name); if (value === undefined) all.set(name, value = find(node)); return value; };

  // ---- time: nothing here takes real time, so the clock jumps to whatever is due next ----
  let now = 0, order = 0, due = [];
  const later = (act, wait, args) => { const id = ++order; due.push({ id, at: now + Math.max(0, Number(wait) || 0), act: () => act(...args) }); return id; };
  const cancel = (id) => { due = due.filter((one) => one.id !== id); };
  // Again and again, for as long as Chrome is given for a page.
  const repeat = (act, wait, args) => { const every = Math.max(4, Number(wait) || 0), id = ++order, from = now; let times = 0; const again = () => { times++; if (from + (times + 1) * every <= 8000) due.push({ id, at: from + (times + 1) * every, act: again }); act(...args); }; due.push({ id, at: from + every, act: again }); return id; };
  // What goes wrong in one script or listener doesn't stop the others.
  const safely = (act) => { try { act(); } catch (error) { if ($.run) throw error; $.fault(String(error), String((error && error.stack) || "")); } };
  G.$next = () => due.reduce((least, one) => Math.min(least, one.at), Infinity);
  G.$tick = () => {
    if (!due.length) return false;
    due.sort((a, b) => a.at - b.at || a.id - b.id);
    const next = due.shift(); now = Math.max(now, next.at); safely(next.act);
    return true;
  };

  class EventTarget {
    addEventListener(type, act, options) { ((this.$on ||= new Map()).get(type) || this.$on.set(type, []).get(type)).push({ act, once: Boolean(options && options.once) }); }
    removeEventListener(type, act) { const all = this.$on && this.$on.get(type); if (all) this.$on.set(type, all.filter((one) => one.act !== act)); }
    dispatchEvent(event) {
      event.target ||= this;
      for (const one of [...((this.$on && this.$on.get(event.type)) || [])]) { if (one.once) this.removeEventListener(event.type, one.act); safely(() => (one.act.handleEvent ? one.act.handleEvent.bind(one.act) : one.act.bind(this))(event)); }
      if (typeof this["on" + event.type] === "function") safely(() => this["on" + event.type](event));
      return true;
    }
  }
  class Event { constructor(type, init) { Object.assign(this, init); this.type = type; } preventDefault() {} stopPropagation() {} }

  class DOMRect {
    constructor(x = 0, y = 0, width = 0, height = 0) { this.x = x; this.y = y; this.width = width; this.height = height; }
    get left() { return this.width < 0 ? this.x + this.width : this.x; } get right() { return this.width < 0 ? this.x : this.x + this.width; }
    get top() { return this.height < 0 ? this.y + this.height : this.y; } get bottom() { return this.height < 0 ? this.y : this.y + this.height; }
    toJSON() { const { x, y, width, height, left, right, top, bottom } = this; return { x, y, width, height, left, right, top, bottom }; }
  }
  const rects = (flat) => { const out = []; for (let at = 0; at < flat.length; at += 4) out.push(new DOMRect(flat[at], flat[at + 1], flat[at + 2], flat[at + 3])); return out; };
  const around = (all) => {
    if (all.length === 1) { const { left, top, right, bottom } = all[0]; return new DOMRect(left, top, right - left, bottom - top); }
    const seen = all.filter((box) => box.width || box.height), use = seen.length ? seen : all.slice(0, 1); if (!use.length) return new DOMRect();
    const left = Math.min(...use.map((box) => box.left)), top = Math.min(...use.map((box) => box.top));
    return new DOMRect(left, top, Math.max(...use.map((box) => box.right)) - left, Math.max(...use.map((box) => box.bottom)) - top);
  };

  // ---- nodes ----
  const wrap = (page, id) => {
    if (id < 0) return null;
    const known = page.nodes.get(id); if (known) return known;
    const type = $.kind(page.at, id);
    if (type === 9) return page.document;
    const Kind = type === 3 ? Text : type === 8 ? Comment : $.space(page.at, id) === SVG ? SVGElement : KINDS[$.tag(page.at, id)] || HTMLElement;
    const node = new Kind(page, id); page.nodes.set(id, node);
    return node;
  };
  // A node made for one document and put in another is made again there.
  const bring = (page, node) => {
    if (node.$page === page) return node;
    const copy = node.nodeType === 3 ? page.document.createTextNode(node.data) : page.document.createElementNS(node.namespaceURI, node.localName);
    if (node.nodeType === 1) { for (const { name, value } of node.attributes) copy.setAttribute(name, value); for (const child of [...node.childNodes]) copy.appendChild(bring(page, child)); }
    node.remove(); node.$known = node.$computed = undefined; node.$page = page; node.$id = copy.$id; page.nodes.set(copy.$id, node);
    return node;
  };
  const flatten = (page, items) => items.flatMap((item) => (item instanceof DocumentFragment ? [...item.childNodes] : [item instanceof Node ? item : page.document.createTextNode(text(item))]));

  class Node extends EventTarget {
    constructor(page, id) { super(); this.$page = page; this.$id = id; }
    get nodeType() { return 1; }
    get ownerDocument() { return this.$page.document; }
    get parentNode() { const own = known(this); if (own && own.up !== NONE) return own.up; const up = wrap(this.$page, $.parent(this.$page.at, this.$id)); if (own) own.up = up; return up; }
    get parentElement() { const up = this.parentNode; return up && up.nodeType === 1 ? up : null; }
    get $kids() { const own = known(this); if (own && own.kids) return own.kids; const all = $.children(this.$page.at, this.$id, false).map((id) => wrap(this.$page, id)); if (own) own.kids = all; return all; }
    get childNodes() { return this.$page.mark ? this.$kids.slice() : this.$kids; }
    get firstChild() { return this.$kids[0] || null; }
    get lastChild() { return this.$kids.at(-1) || null; }
    get nextSibling() { return wrap(this.$page, $.beside(this.$page.at, this.$id, false, false)); }
    get previousSibling() { return wrap(this.$page, $.beside(this.$page.at, this.$id, true, false)); }
    get textContent() { const own = known(this); if (own && own.text !== null) return own.text; const text = $.text(this.$page.at, this.$id); if (own) own.text = text; return text; }
    set textContent(value) { $.setText(this.$page.at, this.$id, value === null || value === undefined ? "" : String(value)); this.$page.changed(); }
    get isConnected() { let at = this; while (at.parentNode) at = at.parentNode; return at.nodeType === 9; }
    get baseURI() { return this.$page.url; }
    getRootNode() { let at = this; while (at.parentNode) at = at.parentNode; return at; }
    contains(other) { return Boolean(other) && (other === this || (other.$page === this.$page && $.within(this.$page.at, other.$id, this.$id))); }
    compareDocumentPosition(other) {
      if (other === this) return 0;
      if (this.contains(other)) return 20; if (other.contains(this)) return 10;
      const path = (node) => { const out = []; for (let at = node; at; at = at.parentNode) out.unshift(at); return out; };
      const [a, b] = [path(this), path(other)]; let at = 0; while (a[at] === b[at] && at < a.length) at += 1;
      if (!at) return 1; const all = a[at - 1].childNodes; return all.indexOf(a[at]) < all.indexOf(b[at]) ? 4 : 2;
    }
    insertBefore(node, before) { for (const one of flatten(this.$page, [node])) { bring(this.$page, one); $.insert(this.$page.at, this.$id, one.$id, before ? before.$id : -1); arrived(one); } this.$page.changed(); return node; }
    appendChild(node) { return this.insertBefore(node, null); }
    removeChild(node) { $.remove(this.$page.at, node.$id); this.$page.changed(); return node; }
    replaceChild(node, old) { this.insertBefore(node, old); return this.removeChild(old); }
    append(...items) { for (const item of flatten(this.$page, items)) this.appendChild(item); }
    prepend(...items) { const first = this.firstChild; for (const item of flatten(this.$page, items)) this.insertBefore(item, first); }
    replaceChildren(...items) { for (const child of [...this.childNodes]) child.remove(); this.append(...items); }
    remove() { const up = this.parentNode; if (up) up.removeChild(this); }
    before(...items) { for (const item of flatten(this.$page, items)) this.parentNode.insertBefore(item, this); }
    after(...items) { const next = this.nextSibling, up = this.parentNode; for (const item of flatten(this.$page, items)) up.insertBefore(item, next); }
    replaceWith(...items) { this.before(...items); this.remove(); }
    cloneNode(deep) { const copy = wrap(this.$page, $.clone(this.$page.at, this.$id)); if (!deep && this.nodeType === 1) copy.replaceChildren(); return copy; }
  }
  class CharacterData extends Node {
    get data() { return this.textContent; } set data(value) { this.textContent = value; }
    get nodeValue() { return this.textContent; } get length() { return this.textContent.length; }
  }
  class Text extends CharacterData { get nodeType() { return 3; } get nodeName() { return "#text"; } splitText(from) { const own = this.data, rest = this.ownerDocument.createTextNode(own.slice(from)); this.data = own.slice(0, from); this.after(rest); return rest; } }
  class Comment extends CharacterData { get nodeType() { return 8; } get nodeName() { return "#comment"; } }
  class DocumentFragment extends EventTarget {
    constructor(page) { super(); this.$page = page; this.childNodes = []; }
    get nodeType() { return 11; } get children() { return this.childNodes.filter((one) => one.nodeType === 1); }
    appendChild(node) { for (const one of flatten(this.$page, [node])) { if (one.parentNode) one.remove(); this.childNodes.push(one); } return node; }
    append(...items) { for (const item of flatten(this.$page, items)) this.appendChild(item); }
  }

  const styleOf = (element) => new Proxy({}, {
    get(_, name) {
      if (typeof name !== "string") return undefined;
      const own = () => element.getAttribute("style") || "";
      if (name === "cssText") return $.declarations(own());
      if (name === "setProperty") return (key, value, rank) => { element.setAttribute("style", $.declare(own(), key, value === null ? "" : String(value) + (rank ? " !" + rank : ""))); };
      if (name === "removeProperty") return (key) => { const was = $.declared(own(), key); element.setAttribute("style", $.declare(own(), key, "")); return was; };
      if (name === "getPropertyValue") { const said = own(); return said ? (key) => $.declared(own(), key) : () => ""; }
      if (name === "length") return own() ? $.declarations(own()).split(";").filter((one) => one.trim()).length : 0;
      return $.declared(own(), name === "cssFloat" ? "float" : name.startsWith("--") ? name : kebab(name));
    },
    set(_, name, value) {
      if (name === "cssText") element.setAttribute("style", String(value));
      else element.setAttribute("style", $.declare(element.getAttribute("style") || "", name === "cssFloat" ? "float" : name.startsWith("--") ? name : kebab(name), value === null || value === undefined ? "" : String(value)));
      return true;
    },
  });
  const dataOf = (element) => new Proxy({}, {
    get: (_, name) => (typeof name === "string" ? element.getAttribute("data-" + kebab(name)) ?? undefined : undefined),
    set: (_, name, value) => { element.setAttribute("data-" + kebab(name), String(value)); return true; },
    has: (_, name) => element.hasAttribute("data-" + kebab(name)),
    deleteProperty: (_, name) => { element.removeAttribute("data-" + kebab(name)); return true; },
    ownKeys: () => element.getAttributeNames().filter((name) => name.startsWith("data-")).map((name) => camel(name.slice(5))),
    getOwnPropertyDescriptor: (_, name) => ({ value: element.getAttribute("data-" + kebab(name)), enumerable: true, configurable: true, writable: true }),
  });
  class ClassList {
    constructor(element) { this.$own = element; }
    get $all() { return [...new Set((this.$own.getAttribute("class") || "").split(/\s+/).filter(Boolean))]; }
    set $all(names) { this.$own.setAttribute("class", names.join(" ")); }
    get length() { return this.$all.length; } get value() { return this.$own.getAttribute("class") || ""; }
    item(at) { return this.$all[at] ?? null; } contains(name) { return this.$all.includes(name); }
    add(...names) { this.$all = [...new Set([...this.$all, ...names])]; } remove(...names) { this.$all = this.$all.filter((name) => !names.includes(name)); }
    toggle(name, force) { const on = force === undefined ? !this.contains(name) : Boolean(force); if (on) this.add(name); else this.remove(name); return on; }
    replace(old, name) { const had = this.contains(old); if (had) { this.remove(old); this.add(name); } return had; }
    forEach(act) { this.$all.forEach(act); } [Symbol.iterator]() { return this.$all[Symbol.iterator](); } toString() { return this.value; }
  }

  const valid = once((selector) => $.selector(selector));
  const query = (node, selector, all) => {
    const text = String(selector), own = known(node), key = (all ? "*" : "?") + text; if (own && own.found && own.found.has(key)) return own.found.get(key).slice();
    if (!valid(text)) throw new SyntaxError("'" + selector + "' is not a valid selector.");
    const found = $.query(node.$page.at, node.$id, text, all).map((id) => wrap(node.$page, id)); if (!own) return found;
    (own.found ||= new Map()).set(key, found); return found.slice();
  };
  class Element extends Node {
    get nodeName() { return this.tagName; }
    get localName() { return (this.$local ??= $.tag(this.$page.at, this.$id)); }
    get tagName() { return (this.$tag ??= this.namespaceURI === HTML ? this.localName.toUpperCase() : this.localName); }
    get namespaceURI() { return (this.$space ??= $.space(this.$page.at, this.$id)); }
    get children() { const own = known(this); if (own && own.inner) return own.inner.slice(); const all = $.children(this.$page.at, this.$id, true).map((id) => wrap(this.$page, id)); if (!own) return all; own.inner = all; return all.slice(); }
    get childElementCount() { return this.children.length; }
    get firstElementChild() { return this.children[0] || null; } get lastElementChild() { return this.children.at(-1) || null; }
    get nextElementSibling() { return wrap(this.$page, $.beside(this.$page.at, this.$id, false, true)); }
    get previousElementSibling() { return wrap(this.$page, $.beside(this.$page.at, this.$id, true, true)); }
    getAttribute(name) {
      const own = known(this); let value; if (own && own.attributes && (value = own.attributes.get(name)) !== undefined) return value;
      value = $.attribute(this.$page.at, this.$id, this.namespaceURI === HTML ? String(name).toLowerCase() : String(name)) ?? null;
      if (own) (own.attributes ||= new Map()).set(name, value); return value;
    }
    getAttributeNS(_, name) { return this.getAttribute(name) ?? this.getAttribute("xlink:" + name); }
    setAttribute(name, value) { $.setAttribute(this.$page.at, this.$id, this.namespaceURI === HTML ? String(name).toLowerCase() : String(name), text(value)); this.$page.changed(); }
    setAttributeNS(_, name, value) { this.setAttribute(name, value); }
    removeAttribute(name) { $.setAttribute(this.$page.at, this.$id, String(name), null); this.$page.changed(); }
    hasAttribute(name) { return this.getAttribute(name) !== null; }
    toggleAttribute(name, force) { const on = force === undefined ? !this.hasAttribute(name) : force; if (on) this.setAttribute(name, ""); else this.removeAttribute(name); return on; }
    getAttributeNames() { return $.attributes(this.$page.at, this.$id); }
    get attributes() { return this.getAttributeNames().map((name) => ({ name, value: this.getAttribute(name) })); }
    get id() { return this.getAttribute("id") || ""; } set id(value) { this.setAttribute("id", value); }
    get className() { return this.getAttribute("class") || ""; } set className(value) { this.setAttribute("class", value); }
    get classList() { return (this.$classes ||= new ClassList(this)); } set classList(value) { this.className = value; }
    get style() { return (this.$style ||= styleOf(this)); } set style(value) { this.setAttribute("style", value); }
    get dataset() { return (this.$data ||= dataOf(this)); }
    querySelector(selector) { return query(this, selector, false)[0] || null; }
    querySelectorAll(selector) { return query(this, selector, true); }
    getElementsByTagName(name) { return this.querySelectorAll(name); }
    getElementsByClassName(name) { return this.querySelectorAll("." + name.trim().split(/\s+/).join(".")); }
    matches(selector) { const own = known(this), key = "=" + selector; if (own && own.found && own.found.has(key)) return own.found.get(key); const on = $.matches(this.$page.at, this.$id, String(selector)); if (own) (own.found ||= new Map()).set(key, on); return on; }
    closest(selector) { const own = known(this), key = "^" + selector; if (own && own.found && own.found.has(key)) return own.found.get(key); const up = wrap(this.$page, $.closest(this.$page.at, this.$id, String(selector))); if (own) (own.found ||= new Map()).set(key, up); return up; }
    getClientRects() { const own = laid(this); if (own && own.boxes) return own.boxes.slice(); const all = rects($.boxes(this.$page.at, this.$id)); if (!own) return all; own.boxes = all; return all.slice(); }
    getBoundingClientRect() { const own = laid(this); if (own && own.box) return own.box; const box = around(this.getClientRects()); if (own) own.box = box; return box; }
    get outerHTML() { return $.markup(this.$page.at, this.$id); }
    get innerHTML() { return this.localName === "script" || this.localName === "style" ? this.textContent : this.childNodes.map((one) => (one.nodeType === 1 ? one.outerHTML : one.nodeType === 3 ? one.data.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;") : "")).join(""); }
    set innerHTML(value) { $.setMarkup(this.$page.at, this.$id, String(value)); this.$page.changed(); }
    insertAdjacentElement(where, node) { ({ beforebegin: () => this.before(node), afterbegin: () => this.prepend(node), beforeend: () => this.append(node), afterend: () => this.after(node) })[where](); return node; }
    get $metrics() { const own = laid(this, true); return own ? (own.metrics ||= $.metrics(this.$page.at, this.$id)) : $.metrics(this.$page.at, this.$id); }
    get clientLeft() { return this.$metrics[4]; } get clientTop() { return this.$metrics[5]; } get clientWidth() { return this.$metrics[6]; } get clientHeight() { return this.$metrics[7]; }
    get scrollWidth() { return this.$metrics[8]; } get scrollHeight() { return this.$metrics[9]; }
    get scrollLeft() { return 0; } set scrollLeft(_) {} get scrollTop() { return 0; } set scrollTop(_) {}
    scrollTo() {} scrollIntoView() {} focus() {} blur() {} animate() { return { finished: Promise.resolve(), cancel() {} }; }
    attachShadow() { throw new Error("shadow roots are not supported"); }
    get shadowRoot() { return null; }
  }
  // Text as it is read: what is not shown is left out, and what starts on a line of its own does.
  // Whether it is put away in a <details> that is closed: anything in one but its summary.
  const away = (element) => { for (let at = element; at; at = at.parentElement) { at = wrap(at.$page, $.closest(at.$page.at, at.$id, "details:not([open])>*")); if (!at) return false; if (at.parentElement.querySelector(":scope>summary") !== at) return true; } return false; };
  const reads = (element) => {
    const own = laid(element, true); if (own && own.reads !== null) return own.reads;
    const words = readIn(element); if (own) own.reads = words; return words;
  };
  const readIn = (element) => {
    if (away(element)) return "";
    const quick = $.reads(element.$page.at, element.$id); if (typeof quick === "string") return quick;
    let out = ""; const page = element.$page, look = (node, name) => $.style(page.at, node.$id, name, "");
    const line = () => { out = out.replace(/ +$/, ""); if (out && !out.endsWith("\n")) out += "\n"; };
    const walk = (node) => {
      if (node.nodeType === 3) {
        const up = node.parentElement, space = look(up, "white-space-collapse") || look(up, "white-space"), turn = look(up, "text-transform"); if (look(up, "visibility") !== "visible" || (up.localName === "details" && !up.hasAttribute("open"))) return;
        let own = node.data; if (!/pre|break-spaces/.test(space)) { own = own.replace(/[ \t\n\r\f]+/g, " "); if (/(^|[\s])$/.test(out)) own = own.replace(/^ /, ""); }
        out += turn === "uppercase" ? own.toUpperCase() : turn === "lowercase" ? own.toLowerCase() : turn === "capitalize" ? own.replace(/(^|[^\p{L}\p{N}'’])(\p{L})/gu, (_, a, b) => a + b.toUpperCase()) : own;
        return;
      }
      if (node.nodeType === 1 && node.parentElement.localName === "details" && away(node)) return;
      if (node.nodeType !== 1 || /^(script|style|noscript|template|textarea|input|title)$/i.test(node.localName)) return;
      if (node.localName === "br") { out += "\n"; return; }
      const shown = /^(option|optgroup)$/.test(node.localName) ? "block" : look(node, "display"); if (shown === "none") return;
      const block = !/^(inline|contents|ruby|table-cell|table-column)/.test(shown); if (block) line();
      if (shown === "table-cell" && node.previousElementSibling) out += "\t";
      for (const child of node.childNodes) walk(child);
      if (block) line();
    };
    for (const child of element.childNodes) walk(child);
    return out.replace(/^\n+|[ \n]+$/g, "");
  };
  const reflect = (Kind, names) => { for (const name of names) Object.defineProperty(Kind.prototype, camel(name), { get() { return this.getAttribute(name) || ""; }, set(value) { this.setAttribute(name, value); }, configurable: true }); };
  const flag = (Kind, names) => { for (const name of names) Object.defineProperty(Kind.prototype, name, { get() { return this.hasAttribute(name); }, set(value) { this.toggleAttribute(name, Boolean(value)); }, configurable: true }); };
  class HTMLElement extends Element {
    get innerText() { return look(this, "display", "") === "none" ? this.textContent : reads(this); } set innerText(value) { this.textContent = value; }
    get offsetLeft() { return this.$metrics[0]; } get offsetTop() { return this.$metrics[1]; } get offsetWidth() { return this.$metrics[2]; } get offsetHeight() { return this.$metrics[3]; }
    get offsetParent() { for (let at = this.parentElement; at; at = at.parentElement) if (at.localName === "body" || $.style(this.$page.at, at.$id, "position", "") !== "static") return at; return null; }
    get tabIndex() { const own = this.getAttribute("tabindex"); return own === null ? (/^(a|button|input|select|textarea|iframe)$/.test(this.localName) ? 0 : -1) : Number(own); } set tabIndex(value) { this.setAttribute("tabindex", value); }
    get isContentEditable() { return this.hasAttribute("contenteditable"); }
    click() {}
  }
  reflect(HTMLElement, ["title", "lang", "dir", "role"]); flag(HTMLElement, ["hidden"]);
  const link = (value, base) => (value ? $.join(base, value) : "");
  class HTMLAnchorElement extends HTMLElement { get href() { return link(this.getAttribute("href"), this.$page.url); } set href(value) { this.setAttribute("href", value); } }
  reflect(HTMLAnchorElement, ["target", "rel"]);
  class HTMLLinkElement extends HTMLAnchorElement { get sheet() { return sheetOf(this); } }
  class HTMLStyleElement extends HTMLElement { get sheet() { return sheetOf(this); } }
  class HTMLImageElement extends HTMLElement {
    get src() { return link(this.getAttribute("src"), this.$page.url); } set src(value) { this.setAttribute("src", value); later(() => this.dispatchEvent(new Event(this.naturalWidth ? "load" : "error")), 0, []); }
    get currentSrc() { return this.src; } get complete() { return true; }
    get $size() { return $.picture(this.$page.at, this.$id); } get naturalWidth() { return this.$size[0]; } get naturalHeight() { return this.$size[1]; }
    get width() { return this.offsetWidth; } get height() { return this.offsetHeight; } decode() { return Promise.resolve(); }
  }
  reflect(HTMLImageElement, ["alt"]);
  class Control extends HTMLElement {
    get form() { return this.closest("form"); }
    get labels() { const own = this.id ? this.ownerDocument.querySelectorAll("label").filter((one) => one.getAttribute("for") === this.id) : [], round = this.closest("label"); return round && !own.includes(round) ? [...own, round] : own; }
    get disabled() { return this.hasAttribute("disabled") || Boolean(this.closest("fieldset[disabled]")); }
    get readOnly() { return this.hasAttribute("readonly"); }
  }
  flag(Control, ["required", "multiple", "autofocus"]); reflect(Control, ["name", "placeholder"]);
  class HTMLInputElement extends Control { get type() { return (this.getAttribute("type") || "text").toLowerCase(); } set type(value) { this.setAttribute("type", value); } get value() { return this.getAttribute("value") ?? (/^(checkbox|radio)$/.test(this.type) ? "on" : ""); } get checked() { return this.hasAttribute("checked"); } get indeterminate() { return false; } }
  class HTMLTextAreaElement extends Control { get type() { return "textarea"; } get value() { return $.words(this.$page.at, this.$id) ?? this.textContent.replace(/^\n/, ""); } }
  class HTMLButtonElement extends Control { get type() { return this.getAttribute("type") || "submit"; } set type(value) { this.setAttribute("type", value); } get value() { return this.getAttribute("value") || ""; } }
  class HTMLSelectElement extends Control {
    get type() { return this.multiple ? "select-multiple" : "select-one"; } get options() { return this.querySelectorAll("option"); }
    get selectedIndex() { const all = this.options, on = all.map((one) => one.hasAttribute("selected")).lastIndexOf(true); return on >= 0 ? on : all.length && !this.multiple ? 0 : -1; }
    get selectedOptions() { return this.multiple ? this.options.filter((one) => one.hasAttribute("selected")) : this.options.slice(this.selectedIndex, this.selectedIndex + 1); }
    get value() { const on = this.options[this.selectedIndex]; return on ? on.value : ""; }
  }
  class HTMLOptionElement extends HTMLElement { get text() { return this.textContent.replace(/\s+/g, " ").trim(); } get label() { return this.getAttribute("label") || this.text; } get value() { return this.getAttribute("value") ?? this.text; } get selected() { const own = this.closest("select"); return own ? own.selectedOptions.includes(this) : this.hasAttribute("selected"); } get disabled() { return this.hasAttribute("disabled"); } }
  class HTMLTableCellElement extends HTMLElement { get cellIndex() { return this.parentElement ? this.parentElement.children.indexOf(this) : -1; } get colSpan() { return Number(this.getAttribute("colspan")) || 1; } get rowSpan() { return Number(this.getAttribute("rowspan")) || 1; } }
  class HTMLTableRowElement extends HTMLElement { get cells() { return this.children.filter((one) => /^t[dh]$/.test(one.localName)); } get rowIndex() { const all = this.closest("table"); return all ? all.rows.indexOf(this) : -1; } }
  class HTMLTableElement extends HTMLElement { get rows() { return this.querySelectorAll("tr").filter((one) => one.closest("table") === this); } get tBodies() { return this.children.filter((one) => one.localName === "tbody"); } get caption() { return this.children.find((one) => one.localName === "caption") || null; } get tHead() { return this.children.find((one) => one.localName === "thead") || null; } }
  class HTMLDetailsElement extends HTMLElement {} flag(HTMLDetailsElement, ["open"]);
  class HTMLMediaElement extends HTMLElement { get src() { return link(this.getAttribute("src"), this.$page.url); } get currentSrc() { return this.src; } get poster() { return link(this.getAttribute("poster"), this.$page.url); } get paused() { return true; } get currentTime() { return 0; } }
  class HTMLMeterElement extends HTMLElement { get value() { return Number(this.getAttribute("value")) || 0; } get max() { return Number(this.getAttribute("max")) || 1; } get min() { return Number(this.getAttribute("min")) || 0; } get position() { return this.hasAttribute("value") ? this.value / this.max : -1; } }
  class HTMLCanvasElement extends HTMLElement {
    get width() { return Number(this.getAttribute("width") ?? 300); } set width(value) { this.setAttribute("width", value); } get height() { return Number(this.getAttribute("height") ?? 150); } set height(value) { this.setAttribute("height", value); }
    getContext(kind) { return kind === "2d" ? (this.$ink ||= new Ink(this)) : null; }
    toDataURL() { return "data:," + $.canvas(this.$page.at, this.$id); }
  }
  // As much of a canvas as reading a colour takes, and reading the dots of a picture.
  class Ink {
    constructor(canvas) { this.canvas = canvas; this.$fill = [0, 0, 0, 255]; this.$dot = [0, 0, 0, 0]; }
    set fillStyle(value) { const found = $.colour(String(value)); if (found.length) this.$fill = found; } get fillStyle() { return "rgba(" + this.$fill.join(", ") + ")"; }
    clearRect() { this.$dot = [0, 0, 0, 0]; } save() {} restore() {}
    fillRect() { const a = this.$fill[3] / 255; this.$dot = this.$fill.map((part, at) => Math.round(at < 3 ? (a + (this.$dot[3] / 255) * (1 - a) ? (part * a + this.$dot[at] * (this.$dot[3] / 255) * (1 - a)) / (a + (this.$dot[3] / 255) * (1 - a)) : 0) : 255 * (a + (this.$dot[3] / 255) * (1 - a)))); }
    drawImage(image) { this.$image = image; }
    getImageData(x, y, width, height) {
      if (this.$image) return { width, height, data: $.dots(this.$image.$page.at, this.$image.$id, this.$dot) };
      const data = new Uint8ClampedArray(width * height * 4); for (let at = 0; at < data.length; at += 1) data[at] = this.$dot[at % 4]; return { width, height, data };
    }
  }
  class HTMLIFrameElement extends HTMLElement {
    get srcdoc() { return this.getAttribute("srcdoc") || ""; } set srcdoc(value) { this.setAttribute("srcdoc", value); }
    setAttribute(name, value) { super.setAttribute(name, value); if (/^srcdoc$/i.test(name)) { this.$waiting = true; if (this.isConnected) arrived(this); } }
    get contentWindow() { if (!this.isConnected) return null; const at = $.frame(this.$page.at, this.$id); let own = pages.get(at); if (!own) own = open(at, this.$page, this); return own.window; }
    get contentDocument() { const view = this.contentWindow; return view && view.document; }
  }
  // Whether a page in a frame has scripts of its own. Chrome without a window draws next to no frames, so whoever waits
  // for one there waits until its patience runs out, and that is when such a page is read.
  let lively = false;
  const load = (frame) => {
    const at = $.frame(frame.$page.at, frame.$id); if ($.guest(at, frame.title || "a close-up", now, frame.srcdoc)) lively = true;
    const page = open(at, frame.$page, frame);
    page.url = "about:srcdoc"; page.window.location.href = "about:srcdoc";
    page.document.readyState = "complete"; page.window.dispatchEvent(new Event("load")); frame.dispatchEvent(new Event("load"));
  };
  // The layout puts style sheets in the order their elements were made. One put in before others that are older counts
  // before them, so those are made again.
  const inOrder = (node) => {
    const all = node.ownerDocument.querySelectorAll("style, link"), at = all.findIndex((one) => node.contains(one)); if (at < 0) return;
    let last = all[at].$id;
    for (const one of all.slice(at + 1)) {
      if (one.$id > last) { last = one.$id; continue; }
      const { $page: page, $id: old } = one, up = one.parentNode; $.insert(page.at, up.$id, (one.$id = $.clone(page.at, old)), old); $.remove(page.at, old);
      page.nodes.delete(old); page.nodes.set(one.$id, one); last = one.$id;
    }
  };
  const arrived = (node) => {
    if (node.nodeType !== 1 || !node.isConnected) return;
    if (/^(style|link)$/.test(node.localName) || node.querySelector("style, link")) inOrder(node);
    for (const frame of [...(node.localName === "iframe" ? [node] : []), ...node.querySelectorAll("iframe")]) if (frame.$waiting || (frame.$waiting === undefined && frame.hasAttribute("srcdoc"))) { frame.$waiting = false; later(() => { if (frame.isConnected) load(frame); }, 0, []); }
  };

  class SVGElement extends Element {
    get ownerSVGElement() { for (let at = this.parentElement; at && at.namespaceURI === SVG; at = at.parentElement) if (at.localName === "svg") return at; return null; }
    get viewportElement() { return this.ownerSVGElement; }
    get className() { return { baseVal: this.getAttribute("class") || "", animVal: this.getAttribute("class") || "", toString() { return this.baseVal; } }; } set className(value) { this.setAttribute("class", value); }
    get href() { return { baseVal: this.getAttribute("href") ?? this.getAttribute("xlink:href") ?? "" }; }
    get viewBox() { const [x, y, width, height] = (this.getAttribute("viewBox") || "0 0 0 0").trim().split(/[\s,]+/).map(Number); return { baseVal: { x, y, width, height } }; }
    get tabIndex() { return Number(this.getAttribute("tabindex") ?? -1); }
    getTotalLength() { return $.along(outline(this), 0)[0] || 0; } getPointAtLength(far) { const [, x, y] = $.along(outline(this), Number(far) || 0); return { x: x || 0, y: y || 0 }; }
  }
  // The line round a shape, as a path.
  const outline = (node) => { const n = (name) => parseFloat(node.getAttribute(name)) || 0, points = (node.getAttribute("points") || "").trim(); switch (node.localName) {
    case "path": return node.getAttribute("d") || "";
    case "line": return "M" + n("x1") + " " + n("y1") + "L" + n("x2") + " " + n("y2"); case "polyline": return points && "M" + points; case "polygon": return points && "M" + points + "Z"; case "rect": return "M" + n("x") + " " + n("y") + "h" + n("width") + "v" + n("height") + "h" + -n("width") + "Z";
    case "circle": case "ellipse": { const [x, y, a, b] = [n("cx"), n("cy"), n("r") || n("rx"), n("r") || n("ry")]; return "M" + (x + a) + " " + y + "A" + a + " " + b + " 0 1 1 " + (x - a) + " " + y + "A" + a + " " + b + " 0 1 1 " + (x + a) + " " + y + "Z"; } } return ""; };
  class HTMLScriptElement extends HTMLElement {} reflect(HTMLScriptElement, ["type", "src"]);
  const KINDS = { script: HTMLScriptElement, a: HTMLAnchorElement, area: HTMLAnchorElement, link: HTMLLinkElement, style: HTMLStyleElement, img: HTMLImageElement, input: HTMLInputElement, textarea: HTMLTextAreaElement, button: HTMLButtonElement, select: HTMLSelectElement, option: HTMLOptionElement,
    td: HTMLTableCellElement, th: HTMLTableCellElement, tr: HTMLTableRowElement, table: HTMLTableElement, details: HTMLDetailsElement, dialog: HTMLDetailsElement, video: HTMLMediaElement, audio: HTMLMediaElement, canvas: HTMLCanvasElement, iframe: HTMLIFrameElement, meter: HTMLMeterElement, progress: HTMLMeterElement };

  // ---- style sheets ----
  const declared = (page, node, path) => {
    let now, all = null;
    const read = (key) => {
      if (!page.mark) return $.ruleValue(page.at, node, path, key);
      if (now !== marks[page.mark]) { now = marks[page.mark]; all = new Map(); }
      let value = all.get(key); if (value === undefined) all.set(key, value = $.ruleValue(page.at, node, path, key)); return value;
    };
    return new Proxy({}, { get: (_, name) => (typeof name !== "string" ? undefined : name === "getPropertyValue" ? read : name === "cssText" ? $.ruleText(page.at, node, path) : read(name.startsWith("--") ? name : kebab(name))) });
  };
  const rules = (page, node, path) => {
    const out = [];
    for (let at = 0; ; at += 1) {
      const own = [...path, at], info = $.rule(page.at, node, own); if (!info) return out;
      const [kind, cssText, inner, style, ...rest] = info, rule = { cssText, constructor: { name: kind }, parentStyleSheet: null };
      for (let next = 0; next < rest.length; next += 2) rule[rest[next]] = rest[next + 1];
      if (style) rule.style = declared(page, node, own);
      if (inner) Object.defineProperty(rule, "cssRules", { get: () => rules(page, node, own) });
      out.push(rule);
    }
  };
  const sheetOf = (element) => { const page = element.$page; if (!$.hasSheet(page.at, element.$id)) return null; let known; return { ownerNode: element, href: element.localName === "link" ? element.href : null, disabled: false, media: { mediaText: element.getAttribute("media") || "" }, get cssRules() { if (element.localName === "link" && /^https?:/i.test(element.href)) throw new Error("Cannot access rules"); return (known ||= rules(page, element.$id, [])); } }; };

  // ---- what script reads the page with ----
  class Range {
    constructor(page) { this.$page = page; this.startContainer = this.endContainer = page.document; this.startOffset = this.endOffset = 0; }
    setStart(node, at) { this.startContainer = node; this.startOffset = at; } setEnd(node, at) { this.endContainer = node; this.endOffset = at; }
    selectNodeContents(node) { this.setStart(node, 0); this.setEnd(node, node.nodeType === 3 ? node.data.length : node.childNodes.length); }
    selectNode(node) { const up = node.parentNode, at = up.childNodes.indexOf(node); this.setStart(up, at); this.setEnd(up, at + 1); }
    get collapsed() { return this.startContainer === this.endContainer && this.startOffset === this.endOffset; }
    get commonAncestorContainer() { let at = this.startContainer; while (at && !at.contains(this.endContainer)) at = at.parentNode; return at; }
    detach() {}
    // Every text node it reaches, with how much of it, and every element that is wholly inside.
    get $parts() {
      const out = [], { startContainer: a, startOffset: from, endContainer: b, endOffset: to } = this;
      if (a === b && a.nodeType === 3) return [{ node: a, from, to }];
      const first = a.nodeType === 3 ? a : a.childNodes[from], last = b.nodeType === 3 ? b : b.childNodes[to];
      let on = false, done = false;
      const walk = (node) => {
        if (done) return; if (node === first) on = true; if (node === last && b.nodeType !== 3) { done = true; return; }
        if (node.nodeType === 3) { if (on) out.push({ node, from: node === a ? from : 0, to: node === b ? to : node.data.length }); if (node === b) done = true; }
        else if (node.nodeType === 1) { if (on && !node.contains(b)) out.push({ element: node }); for (const child of node.childNodes) walk(child); if (node === b) done = true; }
      };
      walk(this.commonAncestorContainer.nodeType === 9 ? this.$page.document.documentElement : this.commonAncestorContainer);
      return out;
    }
    toString() { return this.$parts.filter((part) => part.node).map(({ node, from, to }) => node.data.slice(from, to)).join(""); }
    getClientRects() { return this.$parts.flatMap(({ node, element, from, to }) => (element ? element.getClientRects() : rects($.textBoxes(this.$page.at, node.$id, bytes(node.data, from), bytes(node.data, to))))); }
    getBoundingClientRect() { return around(this.getClientRects()); }
  }
  const bytes = (words, at) => { if (!/[^\x00-\x7f]/.test(words)) return Math.min(at, words.length); let out = 0; for (const c of words.slice(0, at)) { const code = c.codePointAt(0); out += code < 128 ? 1 : code < 2048 ? 2 : code < 65536 ? 3 : 4; } return out; };
  // One property of an element, or of what stands before or after it.
  const look = (element, name, which) => {
    const own = laid(element); if (!own) return $.style(element.$page.at, element.$id, name, which);
    const all = (own.styles ||= new Map()), key = which ? which + " " + name : name; let value = all.get(key);
    if (value === undefined) all.set(key, value = $.style(element.$page.at, element.$id, name, which));
    return value;
  };
  // Every style that the page asks for of an element in a frame, by a number that each property gets when it is first asked for.
  // A getter is a good deal quicker than a proxy, and there are thousands of these.
  let slots = 0;
  class Computed {
    constructor(element) { this.$of = element; this.$mark = element.$page.mark; this.$now = -1; this.$all = null; }
    getPropertyValue(key) { return look(this.$of, key, ""); }
    get length() { return 0; }
  }
  const renew = (own) => { const now = laid(own.$of).now; if (own.$now !== now) { own.$now = now; own.$all = []; } };
  Object.setPrototypeOf(Computed.prototype, new Proxy({}, { get(_, name, from) {
    if (typeof name !== "string") return undefined;
    const at = slots++, key = name === "cssFloat" ? "float" : name.startsWith("--") ? name : kebab(name);
    Object.defineProperty(Computed.prototype, name, { configurable: true, get() {
      if (marks[0] || marks[this.$mark] !== this.$now) renew(this);
      const all = this.$all, value = all[at]; if (value !== undefined) return value;
      while (all.length <= at) all.push(undefined);
      return (all[at] = look(this.$of, key, ""));
    } });
    return from[name];
  } }));
  const computed = (page, element, pseudo) => {
    const which = pseudo ? pseudo.replace(/^:+/, "") : "";
    if (!which && element.$page.mark) return (element.$computed ||= new Computed(element));
    const read = (name) => look(element, name, which);
    return new Proxy({}, { get(_, name) {
      if (typeof name !== "string") return undefined;
      if (name === "getPropertyValue") return (key) => read(key);
      if (name === "length") return 0;
      return read(name === "cssFloat" ? "float" : name.startsWith("--") ? name : kebab(name));
    } });
  };

  class Document extends Node {
    constructor(page) { super(page, $.root(page.at)); this.readyState = "complete"; this.fonts = Object.assign(new EventTarget(), { ready: Promise.resolve(), status: "loaded", load: () => Promise.resolve([]), check: () => true, add() {}, [Symbol.iterator]: () => [][Symbol.iterator]() }); }
    get nodeType() { return 9; } get nodeName() { return "#document"; } get ownerDocument() { return null; } get defaultView() { return this.$page.window; }
    get documentElement() { return wrap(this.$page, $.children(this.$page.at, this.$id, true)[0] ?? -1); }
    get head() { return this.querySelector("head"); } get body() { return this.querySelector("body"); }
    get title() { const own = this.querySelector("title"); return own ? own.textContent : ""; } set title(value) { const own = this.querySelector("title"); if (own) own.textContent = value; }
    get styleSheets() { return this.querySelectorAll("style, link").map((one) => one.sheet).filter(Boolean); }
    get activeElement() { return this.body; } get compatMode() { return "CSS1Compat"; } get URL() { return this.$page.url; } get location() { return this.$page.window.location; } get hidden() { return false; } get visibilityState() { return "visible"; }
    get children() { const root = this.documentElement; return root ? [root] : []; }
    createElement(tag) { return this.createElementNS(HTML, String(tag).toLowerCase()); }
    createElementNS(space, tag) { return wrap(this.$page, $.make(this.$page.at, space || HTML, String(tag))); }
    createTextNode(words) { return wrap(this.$page, $.makeText(this.$page.at, String(words))); }
    createComment() { return this.createTextNode(""); }
    createDocumentFragment() { return new DocumentFragment(this.$page); }
    elementFromPoint(x, y) { let found = null; const look = (node) => { for (const one of node.children) { const box = one.getBoundingClientRect(); if (x >= box.left && x < box.right && y >= box.top && y < box.bottom && $.style(this.$page.at, one.$id, "pointer-events", "") !== "none") found = one; look(one); } }; look(this.documentElement); return found; }
    elementsFromPoint(x, y) { const out = []; for (let up = this.elementFromPoint(x, y); up; up = up.parentElement) out.push(up); return out; }
    createRange() { return new Range(this.$page); }
    createTreeWalker(root, show = -1, filter) {
      const takes = typeof filter === "function" ? filter : filter && filter.acceptNode ? (node) => filter.acceptNode(node) : () => 1;
      // Goes no further than it is asked to: most look for the first words only.
      const open = [root.$kids || root.childNodes], from = [0];
      const next = () => {
        while (open.length) {
          const last = open.length - 1, child = open[last][from[last]]; if (!child) { open.pop(); from.pop(); continue; }
          from[last] += 1;
          const type = child.nodeType, kind = type === 1 ? 1 : type === 3 ? 4 : type === 8 ? 128 : 0, said = show & kind ? takes(child) : 3;
          if (said !== 2 && type === 1) { open.push(child.$kids); from.push(0); }
          if (said === 1) return child;
        }
        return null;
      };
      return { root, currentNode: root, nextNode() { const node = next(); if (node) this.currentNode = node; return node; } };
    }
    importNode(node, deep) { const copy = node.nodeType === 3 ? this.createTextNode(node.data) : this.createElementNS(node.namespaceURI, node.localName); if (node.nodeType === 1) { for (const { name, value } of node.attributes) copy.setAttribute(name, value); if (deep) for (const child of node.childNodes) copy.appendChild(this.importNode(child, true)); } return copy; }
    adoptNode(node) { return bring(this.$page, node); }
    querySelector(selector) { return query(this, selector, false)[0] || null; } querySelectorAll(selector) { return query(this, selector, true); }
    getElementById(id) { return this.querySelectorAll("[id]").find((one) => one.id === id) || null; }
    getElementsByTagName(name) { return this.querySelectorAll(name); } getElementsByClassName(name) { return this.querySelectorAll("." + name); }
  }
  const shared = { Event, EventTarget, Node, Element, HTMLElement, SVGElement, Text, Comment, Document, DocumentFragment, Range, DOMRect, HTMLIFrameElement, HTMLImageElement, HTMLInputElement, HTMLCanvasElement,
    NodeFilter: { SHOW_ALL: -1, SHOW_ELEMENT: 1, SHOW_TEXT: 4, FILTER_ACCEPT: 1, FILTER_REJECT: 2, FILTER_SKIP: 3 },
    CSS: { supports: (...given) => (given.length > 1 ? $.supports(given[0], String(given[1])) : true), escape: (value) => String(value).replace(/[^\w-]|^(?=\d)/g, (c) => "\\" + (c || "3")) },
    DOMMatrix: class { constructor(value) { const n = Array.isArray(value) ? value : (/matrix(3d)?\(([^)]*)\)/.exec(value || "") || ["", "", "1,0,0,1,0,0"])[2].split(",").map(Number), six = n.length === 16 ? [n[0], n[1], n[4], n[5], n[12], n[13]] : n; [this.a, this.b, this.c, this.d, this.e, this.f] = six; Object.assign(this, { m11: this.a, m12: this.b, m21: this.c, m22: this.d, m41: this.e, m42: this.f }); } get isIdentity() { return this.a === 1 && this.b === 0 && this.c === 0 && this.d === 1 && this.e === 0 && this.f === 0; } },
    setTimeout: (act, wait, ...args) => later(act, wait, args), clearTimeout: cancel, setInterval: (act, wait, ...args) => repeat(act, wait, args), clearInterval: cancel, requestAnimationFrame: (act) => later(() => act(now), lively ? 1000 : 16, []), cancelAnimationFrame: cancel, queueMicrotask: (act) => Promise.resolve().then(act),
    Image: function (width, height) { const image = G.document.createElement("img"); if (width !== undefined) image.setAttribute("width", width); if (height !== undefined) image.setAttribute("height", height); return image; },
    ResizeObserver: class { observe() {} unobserve() {} disconnect() {} }, MutationObserver: class { observe() {} disconnect() {} takeRecords() { return []; } }, IntersectionObserver: class { observe() {} unobserve() {} disconnect() {} } };
  const fill = (page, view) => {
    Object.assign(view, shared, { document: page.document, location: { href: page.url, search: "", hash: "", protocol: "file:" }, navigator: { userAgent: "diff-anything", language: "en" }, devicePixelRatio: 2, scrollX: 0, scrollY: 0, pageXOffset: 0, pageYOffset: 0,
      performance: { now: () => now }, getComputedStyle: (element, pseudo) => computed(page, element, pseudo), scrollTo() {}, matchMedia: (media) => ({ matches: $.media(page.at, String(media)), media, addEventListener() {}, addListener() {} }), getSelection: () => null, frameElement: page.element || null });
    Object.defineProperties(view, { innerWidth: { get: () => $.size(page.at)[0], configurable: true }, innerHeight: { get: () => $.size(page.at)[1], configurable: true } });
    view.window = view.self = view; view.parent = page.parent ? page.parent.window : view; view.top = pages.get(0) ? pages.get(0).window : view;
  };
  const open = (at, parent, element) => {
    const page = { at, mark: !marks || !at ? 0 : at + 2 < marks.length ? at + 2 : 1, parent, element, nodes: new Map(), url: !at ? "file:///page.html" : parent ? "about:blank" : "about:srcdoc", changed() {} };
    page.document = new Document(page); page.nodes.set(page.document.$id, page.document); pages.set(at, page);
    page.window = parent ? new EventTarget() : G;
    if (!parent) { const events = new EventTarget(); for (const name of ["addEventListener", "removeEventListener", "dispatchEvent"]) G[name] = events[name].bind(events); }
    fill(page, page.window);
    return page;
  };
  G.console = { log: (...all) => $.say(all.map(String).join(" ")), warn: (...all) => $.say(all.map(String).join(" ")), error: (...all) => $.say(all.map(String).join(" ")), info() {}, debug() {} };
  // In a compared page's own engine this is all there is: guest.js goes on from here.
  if ($.run) return { $, G, SVG, HTML, open, wrap, bring, flatten, query, rects, around, reflect, flag, link, inOrder, away, sheetOf, computed, KINDS, shared, fill, kebab,
    Event, EventTarget, Node, Element, HTMLElement, SVGElement, Text, Comment, CharacterData, DocumentFragment, Document, Range, Control, ClassList, DOMRect, HTMLInputElement, HTMLTextAreaElement, HTMLSelectElement, HTMLOptionElement, HTMLButtonElement, HTMLIFrameElement, HTMLImageElement, HTMLCanvasElement, HTMLDetailsElement, HTMLMediaElement };
  open(0, null, null);
  // What has an id can be called by it.
  const named = () => { for (const one of G.document.querySelectorAll("[id]")) if (!(one.id in G)) Object.defineProperty(G, one.id, { get: () => G.document.getElementById(one.id), set(value) { Object.defineProperty(G, one.id, { value, writable: true, configurable: true }); }, configurable: true }); };
  // The page's own scripts, in order. The two things compared are text in it: theirs are run by guest.js.
  G.$scripts = () => (named(), G.document).querySelectorAll("script").filter((one) => /^(|text\/javascript|module|application\/javascript)$/.test(one.getAttribute("type") || "")).map((one) => one.textContent);
  G.$loaded = () => { for (const frame of G.document.querySelectorAll("iframe[srcdoc]")) arrived(frame); G.document.dispatchEvent(new Event("DOMContentLoaded")); G.dispatchEvent(new Event("load")); };
})($);
