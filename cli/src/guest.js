// What a compared page's own scripts find in place of a browser, on top of the DOM in dom.js. It runs in an engine that
// has nothing but this one page in it: see guest.rs. `$` holds the functions dom.rs offers, `D` the insides of dom.js,
// and neither is a name such a script can reach. Gives back one function, which does the next thing there is to do.
(($, D, at) => {
  "use strict";
  const { G, SVG, HTML, wrap, flatten, bring, rects, around, inOrder, Node, Element, HTMLElement, Document, EventTarget, KINDS, kebab, link } = D;
  for (const name of ["$next", "$tick"]) delete G[name];
  // Half a letter, as in a text cut in the middle of an emoji, has no place in the page.
  for (const name of ["setText", "makeText", "comment", "setAttribute", "setMarkup", "query", "matches", "closest", "byId", "declare", "tell", "run", "module", "draw"]) { const act = $[name]; $[name] = (...all) => act(...all.map((one) => (typeof one === "string" ? one.toWellFormed() : one))); }
  const page = D.open(at, null, null), document = page.document, define = (to, all) => Object.defineProperties(to, Object.getOwnPropertyDescriptors(all));
  const text = (value) => (value === null ? "null" : String(value));
  const told = new Set(), gap = (what) => { if (!told.has(what)) { told.add(what); $.tell("Not done, a browser does it: " + what); } };

  // ---- time: the clock of the page around this one, from when this one was opened ----
  const START = 12, END = 8000;
  let now = 0, order = 0, due = [], frames = [], wanted = [], ready = "loading";
  const later = (act, wait, id = ++order) => { const one = { id, at: now + wait, act }; let from = due.length; while (from && due[from - 1].at > one.at) from -= 1; due.splice(from, 0, one); return id; };
  const timer = (every) => (act, wait, ...args) => {
    const id = ++order, run = typeof act === "function" ? () => act.apply(G, args) : () => $.run(String(act), "a timer"), step = Math.max(every ? 4 : 0, Math.min(2 ** 31, Number(wait) || 0));
    const go = () => { if (every) later(go, step, id); run(); };
    return later(go, step, id);
  };
  const cancel = (id) => { due = due.filter((one) => one.id !== id); };

  // ---- events ----
  const heard = new WeakMap(), made = new WeakMap(), hidden = new WeakMap();
  const known = (target, type) => (heard.get(target) || heard.set(target, new Map()).get(target)).get(type) || heard.get(target).set(type, []).get(type);
  class Event {
    constructor(type, init = {}) {
      if (!arguments.length) throw new TypeError("An event needs a type.");
      hidden.set(this, { path: [], stop: false, now: false, prevented: false });
      Object.assign(this, { bubbles: false, cancelable: false, composed: false }, init, { type: String(type), target: null, currentTarget: null, eventPhase: 0, timeStamp: START + now, isTrusted: false });
      this.bubbles = Boolean(this.bubbles); this.cancelable = Boolean(this.cancelable);
    }
    get defaultPrevented() { return hidden.get(this).prevented; } get returnValue() { return !this.defaultPrevented; } get srcElement() { return this.target; }
    preventDefault() { if (this.cancelable) hidden.get(this).prevented = true; }
    stopPropagation() { hidden.get(this).stop = true; } stopImmediatePropagation() { hidden.get(this).stop = hidden.get(this).now = true; }
    composedPath() { return [...hidden.get(this).path]; } initEvent(type, bubbles, cancelable) { Object.assign(this, { type, bubbles, cancelable }); }
  }
  Object.assign(Event, { NONE: 0, CAPTURING_PHASE: 1, AT_TARGET: 2, BUBBLING_PHASE: 3 });
  const events = { Event };
  const kind = (name, up, defaults) => { events[name] = { [name]: class extends events[up] { constructor(type, init) { super(type, { ...defaults, ...init }); } } }[name]; };
  kind("CustomEvent", "Event", { detail: null }); kind("UIEvent", "Event", { detail: 0, view: null });
  kind("MouseEvent", "UIEvent", { clientX: 0, clientY: 0, pageX: 0, pageY: 0, offsetX: 0, offsetY: 0, screenX: 0, screenY: 0, button: 0, buttons: 0, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, relatedTarget: null });
  kind("PointerEvent", "MouseEvent", { pointerId: 0, pointerType: "", isPrimary: false }); kind("WheelEvent", "MouseEvent", { deltaX: 0, deltaY: 0, deltaMode: 0 }); kind("DragEvent", "MouseEvent", { dataTransfer: null });
  kind("KeyboardEvent", "UIEvent", { key: "", code: "", ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, repeat: false }); kind("InputEvent", "UIEvent", { data: null, inputType: "" }); kind("FocusEvent", "UIEvent", { relatedTarget: null });
  kind("TouchEvent", "UIEvent", { touches: [], changedTouches: [] }); kind("SubmitEvent", "Event", { submitter: null }); kind("MessageEvent", "Event", { data: null, origin: "", source: null }); kind("ErrorEvent", "Event", { message: "", filename: "", lineno: 0, colno: 0, error: null });
  kind("PromiseRejectionEvent", "Event", { reason: undefined }); kind("StorageEvent", "Event", {}); kind("PopStateEvent", "Event", { state: null }); kind("HashChangeEvent", "Event", {}); kind("ProgressEvent", "Event", { loaded: 0, total: 0 }); kind("TransitionEvent", "Event", { propertyName: "" }); kind("AnimationEvent", "Event", { animationName: "" }); kind("ToggleEvent", "Event", {}); kind("PageTransitionEvent", "Event", { persisted: false });

  let deep = 0;
  const report = (error) => {
    let says = "?"; try { says = error === null ? "out of memory" : String(error); } catch { says = "an error"; }
    $.tell("A script in the page stopped: " + says); $.say(says + "\n" + (error && error.stack));
    if (deep > 2) return; deep += 1; try { fire(G, new events.ErrorEvent("error", { message: "Uncaught " + says, error, cancelable: true })); } finally { deep -= 1; }
  };
  const guarded = (act) => { try { return act(); } catch (error) { report(error); } };
  // What `onclick="..."` says, as a function that sees the element and the page the way a browser lets it.
  const written = (target, type) => {
    const from = target === G ? document.body : target; if (!(from instanceof Element) || (target !== G && target.localName === "body" && /^(load|error|resize|scroll|hashchange|message|pageshow)$/.test(type))) return null;
    const code = from.getAttribute("on" + type); if (code === null || (target === G && !/^(load|error|resize|scroll|hashchange|message|pageshow)$/.test(type))) return null;
    const own = made.get(from) || made.set(from, new Map()).get(from), was = own.get(type); if (was && was.code === code) return was.act;
    let act = null; guarded(() => { act = new Function("$page", "$form", "$own", "with ($page) with ($form) with ($own) return function (event) {\n" + code + "\n}")(document, from.closest("form") || {}, from); });
    own.set(type, { code, act }); return act;
  };
  const tell = (target, event, capture) => {
    const state = hidden.get(event), all = heard.has(target) ? [...(heard.get(target).get(event.type) || [])] : []; event.currentTarget = target;
    const at = event.eventPhase === 2;
    for (const one of all) { if (state.now) return; if (one.gone || (!at && one.capture !== capture) || (at && one.capture !== capture)) continue; if (one.once) target.removeEventListener(event.type, one.act, one.capture); guarded(() => (typeof one.act === "function" ? one.act.call(target, event) : one.act.handleEvent(event))); }
    if (capture || state.now) return;
    const own = target["on" + event.type], act = typeof own === "function" ? own : own === null ? null : written(target, event.type);
    if (act) guarded(() => { const said = event.type === "error" && target === G ? act.call(target, event.message, event.filename, event.lineno, event.colno, event.error) : act.call(target, event); if (said === false) event.preventDefault(); });
  };
  const fire = (target, event) => {
    const state = hidden.get(event), path = state.path; path.length = 0; state.stop = state.now = false; event.target = target;
    for (let up = target; up; up = up instanceof Node ? up.parentNode || up.$host || null : null) path.push(up);
    if (path.at(-1) === document && event.type !== "load") path.push(G);
    for (let from = path.length - 1; from >= 0 && !state.stop; from -= 1) { event.eventPhase = from ? 1 : 2; tell(path[from], event, true); }
    for (let from = 0; from < (event.bubbles ? path.length : 1) && !state.stop; from += 1) { event.eventPhase = from ? 3 : 2; tell(path[from], event, false); }
    event.eventPhase = 0; event.currentTarget = null;
    return !state.prevented;
  };
  define(EventTarget.prototype, {
    addEventListener(type, act, options) {
      if (!act) return; const target = this ?? G, all = known(target, String(type)), capture = Boolean(typeof options === "object" && options ? options.capture : options);
      if (all.some((one) => one.act === act && one.capture === capture)) return; const one = { act, capture, once: Boolean(options && options.once), gone: false };
      if (options && options.signal) { if (options.signal.aborted) return; options.signal.addEventListener("abort", () => target.removeEventListener(type, act, capture)); } all.push(one);
    },
    removeEventListener(type, act, options) { const all = known(this ?? G, String(type)), capture = Boolean(typeof options === "object" && options ? options.capture : options), found = all.findIndex((one) => one.act === act && one.capture === capture); if (found >= 0) all.splice(found, 1)[0].gone = true; },
    dispatchEvent(event) { if (!hidden.has(event)) throw new TypeError("That is not an event."); const target = this ?? G; return event.type === "click" ? press(target, event) : fire(target, event); },
  });
  // What a click does besides telling whoever listens.
  const press = (target, event) => {
    const box = target instanceof D.HTMLInputElement && /^(checkbox|radio)$/.test(target.type) && !target.disabled ? target : null, was = box && box.checked, group = box && box.type === "radio" ? alike(box).find((one) => one.checked) : null;
    if (box) box.checked = box.type === "radio" || !was;
    const on = fire(target, event);
    if (!on) { if (box) { box.checked = was; if (group && group !== box) group.checked = true; } return on; }
    if (box) { if (box.checked !== was) { fire(box, new events.Event("input", { bubbles: true })); fire(box, new events.Event("change", { bubbles: true })); } return on; }
    if (!(target instanceof Element)) return on;
    const near = target.closest("button, summary, label, a, input"); if (!near) return on;
    if (near.localName === "summary" && near.parentElement && near.parentElement.localName === "details") near.parentElement.open = !near.parentElement.open;
    else if (near.localName === "label" && !target.closest("input, select, textarea, button")) { const own = near.control; if (own) own.click(); }
    else if (/^(button|input)$/.test(near.localName) && /^(submit|image|reset)$/.test(near.type) && near.form && !near.disabled) { if (near.type === "reset") near.form.reset(); else near.form.requestSubmit(near); }
    else if (near.localName === "button" && near.hasAttribute("popovertarget")) gap("popovers");
    return on;
  };

  // ---- the tree ----
  // A list as a browser gives it: an array for all it matters, with the few names of its own.
  class NodeList extends Array { static get [Symbol.species]() { return Array; } item(at) { return this[at] ?? null; } namedItem(name) { return this.find((one) => one.id === name || one.getAttribute("name") === name) || null; } }
  const list = (all) => Object.setPrototypeOf(all, NodeList.prototype);
  const wrong = (says, name = "HierarchyRequestError") => new DOMException(says, name);
  class DOMException extends Error { constructor(says = "", name = "Error") { super(says); this.name = name; } }
  const watchers = new Set(); let calling = false;
  const callWatchers = () => { calling = false; for (const one of [...watchers]) { const all = one.takeRecords(); if (all.length) guarded(() => one.$act.call(one, all, one)); } };
  const noted = (type, target, more) => {
    for (const one of watchers) for (const { node, options } of one.$on) {
      if (!(options[type] || (type === "attributes" && (options.attributeOldValue || options.attributeFilter) && options.attributes !== false)) || (node !== target && !(options.subtree && node.contains(target)))) continue;
      if (type === "attributes" && options.attributeFilter && !options.attributeFilter.includes(more.attributeName)) continue;
      one.$all.push({ type, target, addedNodes: list([]), removedNodes: list([]), previousSibling: null, nextSibling: null, attributeName: null, oldValue: null, ...more }); if (!calling) { calling = true; Promise.resolve().then(callWatchers); } break;
    }
  };
  class MutationObserver {
    constructor(act) { this.$act = act; this.$on = []; this.$all = []; }
    observe(node, options) { this.$on = this.$on.filter((one) => one.node !== node); this.$on.push({ node, options: options || {} }); watchers.add(this); }
    disconnect() { this.$on = []; this.$all = []; watchers.delete(this); } takeRecords() { return this.$all.splice(0); }
  }
  const isScript = (node) => node.nodeType === 1 && node.localName === "script";
  const fresh = new Set(), RUNS = /^(|module|(text|application)\/(x-)?(java|ecma)script|text\/jscript)$/;
  const runs = (node) => isScript(node) && RUNS.test((node.getAttribute("type") ?? "").split(";")[0].trim().toLowerCase());
  // What putting something on the page sets off: a script runs, an element of the page's own kind wakes up.
  const came = (node) => {
    if (node.nodeType !== 1) return;
    if (own.size) wake(node);
    if (!node.isConnected) return;
    const inside = node.childElementCount > 0;
    if (/^(style|link)$/.test(node.localName) || (inside && node.querySelector("style, link"))) inOrder(node);
    if (fresh.size && (isScript(node) || inside)) for (const one of [...(isScript(node) ? [node] : []), ...(inside ? node.querySelectorAll("script") : [])]) if (fresh.has(one)) { fresh.delete(one); begin(one, true); }
    if (own.size) for (const one of customs(node)) join(one);
    if (node.localName === "img") seen(node); else if (inside) for (const one of node.querySelectorAll("img")) seen(one);
  };
  const went = (node) => { if (own.size && node.nodeType === 1) for (const one of customs(node)) if (joined.delete(one) && one.disconnectedCallback) guarded(() => one.disconnectedCallback()); };
  const loaded = new WeakMap();
  const seen = (image) => { const src = image.getAttribute("src"); if (src === null || loaded.get(image) === src) return; loaded.set(image, src); later(() => fire(image, new Event(image.naturalWidth ? "load" : "error")), 0); };
  define(Node.prototype, {
    get isConnected() { let up = this; while (up.parentNode || up.$host) up = up.parentNode || up.$host; return up === document; },
    get childNodes() { return list($.children(at, this.$id, false).map((id) => wrap(page, id))); },
    get textContent() { return this.nodeType === 9 ? null : $.text(at, this.$id); },
    set textContent(value) { const gone = watchers.size || own.size ? this.childNodes : [], was = this.nodeType === 3 && watchers.size ? $.text(at, this.$id) : null; $.setText(at, this.$id, value === null || value === undefined ? "" : String(value)); if (this.nodeType === 3 || this.nodeType === 8) noted("characterData", this, { oldValue: was }); else { gone.forEach(went); if (watchers.size) noted("childList", this, { removedNodes: gone, addedNodes: this.childNodes }); } },
    get nodeValue() { return null; }, set nodeValue(_) {},
    insertBefore(node, before = null) {
      if (!(node instanceof Node)) throw new TypeError("Failed to execute 'insertBefore' on 'Node': parameter 1 is not of type 'Node'.");
      if (before !== null && before.parentNode !== this) throw wrong("The node before which the new node is to be inserted is not a child of this node.", "NotFoundError");
      const all = flatten(page, [node]);
      for (const one of all) {
        if (one === before) before = before.nextSibling;
        const from = one.parentNode; if (from && one.isConnected) went(one);
        if (!$.insert(at, this.$id, one.$id, before ? before.$id : -1)) throw wrong("The new child element contains the parent, or cannot be put here.");
        if (watchers.size) { if (from) noted("childList", from, { removedNodes: list([one]) }); noted("childList", this, { addedNodes: list([one]) }); }
      }
      for (const one of all) came(one);
      return node;
    },
    appendChild(node) { return this.insertBefore(node, null); },
    removeChild(node) { if (!node || node.parentNode !== this) throw wrong("The node to be removed is not a child of this node.", "NotFoundError"); went(node); $.remove(at, node.$id); if (watchers.size) noted("childList", this, { removedNodes: list([node]) }); return node; },
    replaceChild(node, old) { const next = old.nextSibling === node ? node.nextSibling : old.nextSibling; this.removeChild(old); this.insertBefore(node, next); return old; },
    hasChildNodes() { return this.childNodes.length > 0; }, isSameNode(other) { return other === this; }, isEqualNode(other) { return Boolean(other) && (this.outerHTML ?? this.data) === (other.outerHTML ?? other.data); },
    normalize() { let last = null; for (const one of this.childNodes) { if (one.nodeType === 3) { if (last) { last.data += one.data; one.remove(); } else if (one.data) last = one; else one.remove(); } else { last = null; if (one.nodeType === 1) one.normalize(); } } },
    cloneNode(deeply) {
      const names = this.nodeType === 1 && !deeply ? this.attributes : null;
      if (names) { const copy = document.createElementNS(this.namespaceURI, this.localName); for (const { name, value } of names) copy.setAttribute(name, value); return copy; }
      if (this.nodeType === 11 && !deeply) return document.createDocumentFragment();
      const copy = wrap(page, $.clone(at, this.$id)); if (!copy) throw wrong("This cannot be copied.", "NotSupportedError"); if (own.size && copy.nodeType === 1) wake(copy); return copy;
    },
    getRootNode() { let up = this; while (up.parentNode) up = up.parentNode; return up; },
  });
  Object.assign(Node, { ELEMENT_NODE: 1, TEXT_NODE: 3, COMMENT_NODE: 8, DOCUMENT_NODE: 9, DOCUMENT_FRAGMENT_NODE: 11, DOCUMENT_POSITION_PRECEDING: 2, DOCUMENT_POSITION_FOLLOWING: 4, DOCUMENT_POSITION_CONTAINS: 8, DOCUMENT_POSITION_CONTAINED_BY: 16 });
  define(D.CharacterData.prototype, { get nodeValue() { return this.data; }, set nodeValue(value) { this.data = value; }, appendData(more) { this.data += more; }, splitText(from) { const rest = document.createTextNode(this.data.slice(from)); this.data = this.data.slice(0, from); this.after(rest); return rest; }, get wholeText() { return this.data; } });
  // The bits of an element that hold for a fragment too.
  class DocumentFragment extends Node { get nodeType() { return 11; } get nodeName() { return "#document-fragment"; } getElementById(id) { return this.querySelector("#" + G.CSS.escape(id)); } get innerHTML() { return inner(this); } set innerHTML(value) { fill(this, value); } }
  for (const name of ["children", "childElementCount", "firstElementChild", "lastElementChild", "querySelector", "querySelectorAll"]) Object.defineProperty(DocumentFragment.prototype, name, Object.getOwnPropertyDescriptor(Element.prototype, name));
  Object.defineProperty(D.DocumentFragment, Symbol.hasInstance, { value: (one) => Boolean(one) && one.nodeType === 11 });
  KINDS["#document-fragment"] = DocumentFragment;
  const escaped = (value) => value.replace(/&/g, "&amp;").replace(/\u00a0/g, "&nbsp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  const inner = (node) => (/^(script|style)$/.test(node.localName || "") ? node.textContent : (node.localName === "template" ? node.content : node).childNodes.map((one) => (one.nodeType === 1 ? one.outerHTML : one.nodeType === 3 ? escaped(one.data) : "<!--" + one.data + "-->")).join(""));
  // What was in it may still be held somewhere, so it is taken out and not destroyed.
  const fill = (node, html) => {
    const gone = node.childNodes; for (const one of gone) { went(one); $.remove(at, one.$id); }
    $.setMarkup(at, node.$id, html === null ? "" : String(html));
    if (node.localName === "template") { const into = node.content; for (const one of into.childNodes) one.remove(); into.append(...node.childNodes); return; }
    if (watchers.size) noted("childList", node, { removedNodes: gone, addedNodes: node.childNodes }); for (const one of node.children) came(one);
  };
  const parsed = (html, tag = "div") => { const holder = document.createElement(tag); fill(holder, html); return (tag === "template" ? holder.content : holder).childNodes; };
  const placed = (where) => { const to = String(where).toLowerCase(); if (!/^(beforebegin|afterbegin|beforeend|afterend)$/.test(to)) throw wrong("The value provided ('" + where + "') is not one of 'beforebegin', 'afterbegin', 'beforeend', or 'afterend'.", "SyntaxError"); return to; };
  const set = Object.getOwnPropertyDescriptor(Element.prototype, "setAttribute").value, unset = Element.prototype.removeAttribute;
  const changed = (node, name, was) => { if (watchers.size) noted("attributes", node, { attributeName: name, oldValue: was }); if (woken.has(node) && node.attributeChangedCallback && (node.constructor.observedAttributes || []).includes(name)) guarded(() => node.attributeChangedCallback(name, was, node.getAttribute(name), null)); };
  define(Element.prototype, {
    get children() { return list($.children(at, this.$id, true).map((id) => wrap(page, id))); },
    querySelectorAll(selector) { return list($.query(at, this.$id, sound(selector), true).map((id) => wrap(page, id))); },
    querySelector(selector) { return wrap(page, $.query(at, this.$id, sound(selector), false)[0] ?? -1); },
    matches(selector) { return $.matches(at, this.$id, sound(selector)); }, closest(selector) { return wrap(page, $.closest(at, this.$id, sound(selector))); },
    getElementsByTagName(name) { return this.querySelectorAll(name); }, getElementsByClassName(name) { return this.querySelectorAll(String(name).trim().split(/\s+/).map((one) => "." + G.CSS.escape(one)).join("")); },
    setAttribute(name, value) { name = this.namespaceURI === HTML ? String(name).toLowerCase() : String(name); if (!/^[^\s"'<>\/=\0]+$/.test(name)) throw wrong("'" + name + "' is not a valid attribute name.", "InvalidCharacterError"); const was = watchers.size || own.size ? this.getAttribute(name) : null; set.call(this, name, value); changed(this, name, was); if (name === "src" && this.localName === "img") seen(this); },
    removeAttribute(name) { name = String(name); const was = this.getAttribute(name); if (was === null) return; unset.call(this, name); changed(this, name, was); },
    getAttributeNode(name) { return this.attributes.find((one) => one.name === name) || null; }, hasAttributes() { return this.getAttributeNames().length > 0; }, hasAttributeNS(_, name) { return this.hasAttribute(name); }, removeAttributeNS(_, name) { this.removeAttribute(name); },
    get innerHTML() { return inner(this); }, set innerHTML(value) { fill(this, value); },
    get outerHTML() { return $.markup(at, this.$id); }, set outerHTML(value) { const up = this.parentNode; if (up) this.replaceWith(...parsed(value, up.localName && !up.$host ? up.localName : "div")); },
    setHTMLUnsafe(value) { fill(this, value); }, getHTML() { return inner(this); },
    insertAdjacentHTML(where, html) { where = placed(where); const inside = /begin$|end$/.test(where) && /^(afterbegin|beforeend)$/.test(where), into = inside ? this : this.parentNode; if (!into) throw wrong("The element has no parent.", "NoModificationAllowedError"); this.$place(where, parsed(html, into.localName || "div")); },
    insertAdjacentText(where, words) { this.$place(placed(where), [document.createTextNode(words)]); }, insertAdjacentElement(where, node) { this.$place(placed(where), [node]); return node; },
    $place(where, all) { if (where === "beforebegin") this.before(...all); else if (where === "afterbegin") this.prepend(...all); else if (where === "beforeend") this.append(...all); else this.after(...all); },
    get attributes() { const all = this.getAttributeNames().map((name) => { const node = this; return { name, localName: name, nodeName: name, specified: true, ownerElement: node, get value() { return node.getAttribute(name) ?? ""; }, set value(next) { node.setAttribute(name, next); } }; }); all.getNamedItem = (name) => all.find((one) => one.name === name) || null; all.item = (from) => all[from] || null; return all; },
    get scrollTop() { return $.scrolled(at, this.$id)[1]; }, set scrollTop(to) { $.scroll(at, this.$id, this.scrollLeft, Number(to) || 0); later(() => fire(this, new Event("scroll")), 16); },
    get scrollLeft() { return $.scrolled(at, this.$id)[0]; }, set scrollLeft(to) { $.scroll(at, this.$id, Number(to) || 0, this.scrollTop); later(() => fire(this, new Event("scroll")), 16); },
    scrollTo(x, y) { const to = typeof x === "object" && x ? x : { left: x, top: y }; if (to.left !== undefined) this.scrollLeft = to.left; if (to.top !== undefined) this.scrollTop = to.top; },
    scrollBy(x, y) { const by = typeof x === "object" && x ? x : { left: x, top: y }; this.scrollTo(this.scrollLeft + (by.left || 0), this.scrollTop + (by.top || 0)); },
    scrollIntoView() { for (let up = this.parentElement; up && up !== document.body; up = up.parentElement) if (up.scrollHeight > up.clientHeight && /auto|scroll|hidden/.test($.style(at, up.$id, "overflow-y", ""))) { const [a, b] = [this.getBoundingClientRect(), up.getBoundingClientRect()]; up.scrollTop += a.top - b.top; } },
    animate(steps, options) { return motion(this, steps, options); }, getAnimations() { return []; }, checkVisibility() { return this.getClientRects().length > 0 && !D.away(this); },
    attachShadow(init) { return shade(this, init); }, get shadowRoot() { return shades.has(this) && shades.get(this).mode === "open" ? shades.get(this).root : null; },
    get part() { return this.getAttribute("part") || ""; }, get slot() { return this.getAttribute("slot") || ""; }, set slot(value) { this.setAttribute("slot", value); },
    setPointerCapture() {}, releasePointerCapture() {}, hasPointerCapture() { return false; }, requestFullscreen() { return Promise.reject(new TypeError("Permissions check failed")); },
  });
  for (const name of ["role", "ariaLabel", "ariaHidden", "ariaExpanded", "ariaPressed", "ariaSelected", "ariaChecked", "ariaCurrent", "ariaDisabled", "ariaLive", "ariaBusy", "ariaValueNow", "ariaValueText"]) { const own = name === "role" ? "role" : "aria-" + name.slice(4).toLowerCase(); Object.defineProperty(Element.prototype, name, { get() { return this.getAttribute(own); }, set(value) { if (value === null) this.removeAttribute(own); else this.setAttribute(own, value); }, configurable: true }); }
  // A selector the engine cannot read finds nothing. A browser says that it is wrong.
  const read = new Map();
  const sound = (selector) => { const own = String(selector); let fine = read.get(own); if (fine === undefined) { fine = Boolean(own.trim()) && $.selector(own); read.set(own, fine); } if (!fine) throw wrong("'" + own + "' is not a valid selector.", "SyntaxError"); return own; };

  // ---- elements of the page's own kind ----
  const own = new Map(), kinds = new Map(), woken = new WeakSet(), joined = new WeakSet(), waiting = new Map(); let waking = null;
  const customs = (node) => [node, ...(node.childElementCount ? node.querySelectorAll([...own.keys()].join(",")) : [])].filter((one) => woken.has(one));
  const wake = (node) => { for (const one of [node, ...(node.childElementCount ? $.query(at, node.$id, [...own.keys()].join(","), true).map((id) => wrap(page, id)) : [])]) awake(one); };
  const awake = (node) => {
    const Kind = own.get(node.getAttribute("is") || node.localName); if (!Kind || woken.has(node)) return; woken.add(node);
    guarded(() => { const was = waking; waking = node; Object.setPrototypeOf(node, Kind.prototype); try { new Kind(); } finally { waking = was; } });
    for (const name of Kind.observedAttributes || []) { const value = node.getAttribute(name); if (value !== null && node.attributeChangedCallback) guarded(() => node.attributeChangedCallback(name, null, value, null)); }
  };
  const join = (node) => { if (joined.has(node) || !node.isConnected) return; joined.add(node); if (node.connectedCallback) guarded(() => node.connectedCallback()); };
  // `super()` in such an element gives back the one that is being made, and `new` makes one.
  const taking = (Base) => { const Kind = function () { if (!new.target) throw new TypeError("Illegal constructor"); if (waking) { const node = waking; waking = null; return node; } const name = kinds.get(new.target); if (!name) throw new TypeError("Illegal constructor"); const node = wrap(page, $.make(at, HTML, name)); woken.add(node); Object.setPrototypeOf(node, new.target.prototype); return node; }; Kind.prototype = Base.prototype; Object.setPrototypeOf(Kind, Object.getPrototypeOf(Base)); Object.defineProperty(Kind, "name", { value: Base.name }); Object.defineProperty(Base.prototype, "constructor", { value: Kind, writable: true, configurable: true }); return Kind; };
  const customElements = {
    define(name, Kind, options) { name = String(name); if (own.has(name)) throw wrong("the name \"" + name + "\" has already been used with this registry", "NotSupportedError"); if (!/^[a-z][^\s"'<>\/=,:]*-[^\s"'<>\/=,:]*$/.test(name)) throw wrong("\"" + name + "\" is not a valid custom element name", "SyntaxError"); if (options && options.extends) { gap("a custom element that extends <" + options.extends + ">"); return; } own.set(name, Kind); kinds.set(Kind, name); for (const node of $.query(at, document.$id, name, true).map((id) => wrap(page, id))) { awake(node); join(node); } (waiting.get(name) || []).forEach((go) => go(Kind)); },
    get: (name) => own.get(name), getName: (Kind) => kinds.get(Kind) ?? null, upgrade: (node) => wake(node), whenDefined: (name) => (own.has(name) ? Promise.resolve(own.get(name)) : new Promise((go) => { waiting.set(name, [...(waiting.get(name) || []), go]); })),
  };
  const shades = new WeakMap();
  const shade = (host, init) => {
    if (shades.has(host)) throw wrong("Shadow root cannot be created on a host which already hosts a shadow tree.", "NotSupportedError");
    const root = document.createDocumentFragment(); root.$host = host; Object.assign(root, { host, mode: (init && init.mode) || "closed", adoptedStyleSheets: [], activeElement: null }); shades.set(host, { root, mode: root.mode }); $.shade(at, host.$id, root.$id); return root;
  };

  // ---- elements of the web ----
  const { HTMLInputElement, HTMLTextAreaElement, HTMLSelectElement, HTMLOptionElement, HTMLButtonElement, Control, HTMLImageElement, HTMLCanvasElement } = D;
  const flagged = (name) => ({ get() { return this.hasAttribute(name); }, set(value) { this.toggleAttribute(name, Boolean(value)); }, configurable: true });
  const texts = (Kind, names) => { for (const name of names) Object.defineProperty(Kind.prototype, name === "for" ? "htmlFor" : name, { get() { return this.getAttribute(name.toLowerCase()) || ""; }, set(value) { this.setAttribute(name.toLowerCase(), value); }, configurable: true }); };
  const numbers = (Kind, all) => { for (const [name, none] of Object.entries(all)) Object.defineProperty(Kind.prototype, name, { get() { const own = parseFloat(this.getAttribute(name.toLowerCase())); return Number.isFinite(own) ? own : none; }, set(value) { this.setAttribute(name.toLowerCase(), Number(value) || 0); }, configurable: true }); };
  const alike = (box) => { const name = box.getAttribute("name"), form = box.form; return name ? (form || document).querySelectorAll('input[type="radio" i]').filter((one) => one !== box && one.getAttribute("name") === name && one.form === form) : []; };
  let focused = null; const reads = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "innerText").get;
  define(HTMLElement.prototype, {
    click() { if (this.disabled) return; press(this, new events.PointerEvent("click", { bubbles: true, cancelable: true, composed: true })); },
    focus() { if (focused === this || !this.isConnected || this.disabled) return; if (focused) focused.blur(); focused = this; fire(this, new events.FocusEvent("focus")); fire(this, new events.FocusEvent("focusin", { bubbles: true })); },
    blur() { if (focused !== this) return; focused = null; fire(this, new events.FocusEvent("blur")); fire(this, new events.FocusEvent("focusout", { bubbles: true })); },
    get outerText() { return this.innerText; }, set innerText(value) { this.textContent = ""; String(value).split("\n").forEach((line, from) => { if (from) this.append(document.createElement("br")); if (line) this.append(line); }); }, get innerText() { return reads.call(this); },
    get contentEditable() { return this.getAttribute("contenteditable") ?? "inherit"; }, set contentEditable(value) { this.setAttribute("contenteditable", value); }, get draggable() { return this.getAttribute("draggable") === "true"; }, set draggable(value) { this.setAttribute("draggable", value); },
    showPopover() { gap("popovers"); }, hidePopover() {}, togglePopover() { gap("popovers"); }, attachInternals() { return { setFormValue() {}, setValidity() {}, states: new Set() }; },
  });
  texts(HTMLElement, ["slot", "nonce", "accessKey"]);
  define(Control.prototype, {
    get form() { const name = this.getAttribute("form"); return name ? document.getElementById(name) : this.closest("form"); },
    get disabled() { return this.hasAttribute("disabled") || Boolean(this.closest("fieldset[disabled]")); }, set disabled(value) { this.toggleAttribute("disabled", Boolean(value)); }, set readOnly(value) { this.toggleAttribute("readonly", Boolean(value)); }, get readOnly() { return this.hasAttribute("readonly"); },
    get validity() { const missing = this.required && !this.value, odd = this.type === "email" && this.value && !/^\S+@\S+$/.test(this.value); return { valid: !missing && !odd, valueMissing: Boolean(missing), typeMismatch: Boolean(odd), customError: false }; }, get validationMessage() { return this.validity.valid ? "" : "Please fill out this field."; },
    checkValidity() { const fine = this.validity.valid; if (!fine) fire(this, new Event("invalid", { cancelable: true })); return fine; }, reportValidity() { return this.checkValidity(); }, setCustomValidity() {}, select() {}, setSelectionRange() {}, get willValidate() { return !this.disabled; },
  });
  texts(HTMLInputElement, ["min", "max", "step", "pattern", "accept", "autocomplete", "inputMode"]);
  define(HTMLInputElement.prototype, {
    get type() { return (this.getAttribute("type") || "text").toLowerCase(); }, set type(value) { this.setAttribute("type", value); },
    get value() { const own = this.getAttribute("value"); if (this.type === "range") { const [low, high] = [Number(this.min) || 0, this.max === "" ? 100 : Number(this.max)]; return String(Math.min(high, Math.max(low, own === null ? low + (high - low) / 2 : Number(own)))); } return own ?? (/^(checkbox|radio)$/.test(this.type) ? "on" : this.type === "color" ? "#000000" : ""); },
    set value(value) { const own = value === null ? "" : String(value); if (this.getAttribute("value") !== own) $.setAttribute(at, this.$id, "value", own); }, get defaultValue() { return this.getAttribute("value") || ""; }, set defaultValue(value) { this.setAttribute("value", value); },
    get valueAsNumber() { return this.value === "" ? NaN : Number(this.value); }, set valueAsNumber(value) { this.value = String(value); }, get valueAsDate() { return this.value ? new Date(this.value) : null; }, set valueAsDate(value) { this.value = value.toISOString().slice(0, 10); },
    get checked() { return this.hasAttribute("checked"); }, set checked(value) { if (Boolean(value) === this.checked) return; $.check(at, this.$id, Boolean(value)); if (value && this.type === "radio") for (const one of alike(this)) if (one.checked) $.check(at, one.$id, false); }, get defaultChecked() { return this.checked; }, set defaultChecked(value) { this.checked = value; },
    set indeterminate(value) { this.$some = Boolean(value); $.some(at, this.$id, this.$some); }, get indeterminate() { return Boolean(this.$some); }, get files() { return []; }, stepUp(by = 1) { this.valueAsNumber = (this.valueAsNumber || 0) + by * (Number(this.step) || 1); }, stepDown(by = 1) { this.stepUp(-by); }, get list() { return document.getElementById(this.getAttribute("list") || ""); },
  });
  define(HTMLTextAreaElement.prototype, { get value() { return $.words(at, this.$id) ?? this.textContent.replace(/^\n/, ""); }, set value(value) { $.setWords(at, this.$id, value === null ? "" : String(value).toWellFormed()); }, get defaultValue() { return this.textContent; }, get textLength() { return this.value.length; } }); numbers(HTMLTextAreaElement, { rows: 2, cols: 20 });
  define(HTMLButtonElement.prototype, { get type() { return (this.getAttribute("type") || "submit").toLowerCase(); }, set type(value) { this.setAttribute("type", value); }, get value() { return this.getAttribute("value") || ""; }, set value(value) { this.setAttribute("value", value); } });
  const choose = (select, all) => { for (const one of select.options) if (one.hasAttribute("selected") !== all.includes(one)) $.setAttribute(at, one.$id, "selected", all.includes(one) ? "" : null); };
  define(HTMLSelectElement.prototype, {
    get value() { const on = this.options[this.selectedIndex]; return on ? on.value : ""; }, set value(value) { choose(this, this.options.filter((one) => one.value === String(value)).slice(0, 1)); }, get selectedIndex() { const all = this.options, on = all.map((one) => one.hasAttribute("selected")).lastIndexOf(true); return on >= 0 ? on : all.length && !this.multiple && !this.$none ? 0 : -1; }, set selectedIndex(from) { choose(this, this.options.slice(from, from + 1)); },
    add(option, before = null) { this.insertBefore(option, typeof before === "number" ? this.options[before] || null : before); }, get length() { return this.options.length; }, item(from) { return this.options[from] || null; },
  });
  define(HTMLOptionElement.prototype, { get value() { return this.getAttribute("value") ?? this.text; }, set value(value) { this.setAttribute("value", value); }, get text() { return this.textContent.replace(/\s+/g, " ").trim(); }, set text(value) { this.textContent = value; }, get selected() { const own = this.closest("select"); return own ? own.selectedOptions.includes(this) : this.hasAttribute("selected"); }, set selected(value) { const own = this.closest("select"); if (own && !own.multiple) choose(own, value ? [this] : []); else this.toggleAttribute("selected", Boolean(value)); }, get index() { const own = this.closest("select"); return own ? own.options.indexOf(this) : 0; } });
  Object.defineProperty(HTMLOptionElement.prototype, "disabled", flagged("disabled"));
  class HTMLFormElement extends HTMLElement {
    get elements() { const all = list(document.querySelectorAll("input, select, textarea, button, output, fieldset").filter((one) => (one.form === undefined ? one.closest("form") : one.form) === this)); for (const one of all) for (const name of [one.id, one.getAttribute("name")]) if (name && !(name in all)) all[name] = one; return all; } get length() { return this.elements.length; }
    submit() {} reset() { fire(this, new Event("reset", { bubbles: true, cancelable: true })); } requestSubmit(submitter = null) { if (this.checkValidity()) fire(this, new events.SubmitEvent("submit", { bubbles: true, cancelable: true, submitter })); } checkValidity() { return this.hasAttribute("novalidate") || this.elements.every((one) => !one.checkValidity || one.checkValidity()); } reportValidity() { return this.checkValidity(); }
  } texts(HTMLFormElement, ["name", "action", "method", "target"]);
  class HTMLLabelElement extends HTMLElement { get control() { const name = this.getAttribute("for"); return name ? document.getElementById(name) : this.querySelector("input, select, textarea, button, meter, progress, output"); } get form() { const own = this.control; return own ? own.form : null; } } texts(HTMLLabelElement, ["for"]);
  class HTMLOutputElement extends HTMLElement { get value() { return this.textContent; } set value(value) { this.textContent = value; } get form() { return this.closest("form"); } }
  class HTMLTemplateElement extends HTMLElement { get content() { return wrap(page, $.content(at, this.$id)); } }
  class HTMLScriptElement extends HTMLElement { get text() { return this.textContent; } set text(value) { this.textContent = value; } get src() { return link(this.getAttribute("src"), document.baseURI); } set src(value) { this.setAttribute("src", value); } } texts(HTMLScriptElement, ["type"]); for (const name of ["async", "defer"]) Object.defineProperty(HTMLScriptElement.prototype, name, flagged(name));
  class HTMLDialogElement extends HTMLElement { show() { this.setAttribute("open", ""); } showModal() { if (this.open) throw wrong("The element already has an 'open' attribute.", "InvalidStateError"); this.setAttribute("open", ""); this.style.position ||= "fixed"; if (!this.style.inset) this.style.inset = "0"; gap("a dialog's backdrop"); } close(value) { if (!this.open) return; this.removeAttribute("open"); if (value !== undefined) this.returnValue = value; later(() => fire(this, new Event("close")), 0); } }
  Object.defineProperty(HTMLDialogElement.prototype, "open", flagged("open"));
  class HTMLSlotElement extends HTMLElement { assignedNodes() { return []; } assignedElements() { return []; } }
  define(D.HTMLDetailsElement.prototype, { get open() { return this.hasAttribute("open"); }, set open(value) { if (Boolean(value) === this.open) return; this.toggleAttribute("open", Boolean(value)); later(() => fire(this, new events.ToggleEvent("toggle")), 0); } });
  define(D.HTMLMediaElement.prototype, { play() { return Promise.reject(wrong("play() failed because the user didn't interact with the document first.", "NotAllowedError")); }, pause() {}, load() {}, canPlayType() { return ""; }, get muted() { return this.hasAttribute("muted"); }, set muted(_) {}, volume: 1, duration: NaN, readyState: 0, get src() { return this.getAttribute("src") || ""; }, set src(value) { this.setAttribute("src", value); } });
  const Meter = KINDS.meter; define(Meter.prototype, { get value() { return Number(this.getAttribute("value")) || 0; }, set value(value) { this.setAttribute("value", value); }, get max() { return Number(this.getAttribute("max")) || 1; }, set max(value) { this.setAttribute("max", value); }, get min() { return Number(this.getAttribute("min")) || 0; }, set min(value) { this.setAttribute("min", value); } });
  define(HTMLImageElement.prototype, { get src() { return link(this.getAttribute("src"), document.baseURI); }, set src(value) { this.setAttribute("src", value); }, get width() { return this.isConnected ? this.offsetWidth : Number(this.getAttribute("width")) || this.naturalWidth; }, set width(value) { this.setAttribute("width", value); }, get height() { return this.isConnected ? this.offsetHeight : Number(this.getAttribute("height")) || this.naturalHeight; }, set height(value) { this.setAttribute("height", value); } }); texts(HTMLImageElement, ["alt", "srcset", "sizes", "loading", "decoding"]);
  texts(KINDS.a, ["target", "rel", "download"]); define(KINDS.a.prototype, { get hash() { return (/#.*/.exec(this.href) || [""])[0]; }, get pathname() { return guarded(() => new URL(this.href).pathname) || ""; }, get text() { return this.textContent; } });
  for (const Kind of [KINDS.style, KINDS.link]) Object.defineProperty(Kind.prototype, "disabled", { get() { return this.$off !== undefined; }, set(value) { if (Boolean(value) === this.disabled) return; if (value) { this.$off = this.getAttribute("media") ?? ""; this.setAttribute("media", "not all"); } else { const was = this.$off; this.$off = undefined; if (was) this.setAttribute("media", was); else this.removeAttribute("media"); } }, configurable: true }); texts(KINDS.link, ["type", "media", "as"]); texts(KINDS.style, ["type", "media"]);
  for (const [Kind, names] of [[KINDS.td, ["colSpan", "rowSpan"]]]) numbers(Kind, Object.fromEntries(names.map((name) => [name, 1])));
  define(KINDS.table.prototype, { insertRow(from = -1) { const row = document.createElement("tr"), all = this.rows, body = this.tBodies.at(-1) || this.appendChild(document.createElement("tbody")); if (from < 0 || from >= all.length) body.append(row); else all[from].before(row); return row; }, deleteRow(from) { this.rows.at(from).remove(); }, createTHead() { return this.tHead || this.insertBefore(document.createElement("thead"), this.firstChild); }, createTBody() { return this.appendChild(document.createElement("tbody")); }, createCaption() { const own = document.createElement("caption"); this.prepend(own); return own; } });
  define(KINDS.tr.prototype, { insertCell(from = -1) { const cell = document.createElement("td"), all = this.cells; if (from < 0 || from >= all.length) this.append(cell); else all[from].before(cell); return cell; }, deleteCell(from) { this.cells.at(from).remove(); }, get sectionRowIndex() { return this.parentElement ? this.parentElement.children.indexOf(this) : -1; } });
  define(D.HTMLIFrameElement.prototype, { get contentWindow() { return null; }, get contentDocument() { return null; }, setAttribute(name, value) { Element.prototype.setAttribute.call(this, name, value); }, get src() { return link(this.getAttribute("src"), document.baseURI); }, set src(value) { this.setAttribute("src", value); } });
  // `transform` as a list. What is put in it is written out as the attribute.
  class Turn { constructor() { this.type = 1; this.matrix = new G.DOMMatrix(); this.angle = 0; this.$says = ""; } $set(type, says, angle = 0) { this.type = type; this.$says = says; this.angle = angle; this.matrix = new G.DOMMatrix(type === 2 ? [1, 0, 0, 1, ...this.$at] : type === 3 ? [this.$at[0], 0, 0, this.$at[1], 0, 0] : undefined); if (this.$up) this.$up.$write(); } setTranslate(x, y) { this.$at = [x, y]; this.$set(2, `translate(${x} ${y})`); } setScale(x, y) { this.$at = [x, y]; this.$set(3, `scale(${x} ${y})`); } setRotate(angle, x, y) { this.$set(4, `rotate(${angle} ${x} ${y})`, angle); } setMatrix(m) { this.$set(1, `matrix(${[m.a, m.b, m.c, m.d, m.e, m.f].join(" ")})`); this.matrix = m; } }
  const turnsOf = (node) => {
    const all = [...(node.getAttribute("transform") || "").matchAll(/\w+\s*\([^)]*\)/g)].map(([says]) => { const own = new Turn(); own.$says = says; const n = (says.match(/-?[\d.]+(?:e-?\d+)?/gi) || []).map(Number); if (/^translate/.test(says)) { own.type = 2; own.matrix = new G.DOMMatrix([1, 0, 0, 1, n[0] || 0, n[1] || 0]); } else if (/^matrix/.test(says)) own.matrix = new G.DOMMatrix(n); return own; });
    return { get numberOfItems() { return all.length; }, get length() { return all.length; }, getItem: (at) => all[at], $write() { if (all.length) node.setAttribute("transform", all.map((one) => one.$says).join(" ")); else node.removeAttribute("transform"); }, clear() { all.length = 0; this.$write(); }, appendItem(one) { one.$up = this; all.push(one); this.$write(); return one; }, initialize(one) { all.length = 0; return this.appendItem(one); }, removeItem(at) { const [one] = all.splice(at, 1); this.$write(); return one; }, consolidate: () => all[0] || null };
  };
  define(D.SVGElement.prototype, {
    get transform() { return { baseVal: (this.$turns ??= turnsOf(this)), animVal: this.$turns }; }, createSVGTransform: () => new Turn(), createSVGMatrix: () => new G.DOMMatrix(), createSVGPoint: () => ({ x: 0, y: 0, matrixTransform(m) { return { x: this.x * m.a + this.y * m.c + m.e, y: this.x * m.b + this.y * m.d + m.f }; } }),
    getBBox() { const own = this.getBoundingClientRect(), root = this.ownerSVGElement; if (!root) return new D.DOMRect(0, 0, own.width, own.height); const box = root.getBoundingClientRect(), view = root.viewBox.baseVal, [x, y] = view.width && view.height ? [view.width / box.width, view.height / box.height] : [1, 1], by = Math.max(x, y) || 1; return new D.DOMRect((own.x - box.x - (box.width - view.width / by) / 2 * (view.width ? 1 : 0)) * by + view.x, (own.y - box.y - (box.height - view.height / by) / 2 * (view.height ? 1 : 0)) * by + view.y, own.width * by, own.height * by); },
    getComputedTextLength() { return this.getBBox().width; }, focus() {}, blur() {}, createSVGPoint() { return { x: 0, y: 0, matrixTransform() { return this; } }; }, get dataset() { return Object.getOwnPropertyDescriptor(Element.prototype, "dataset").get.call(this); },
  });
  Object.assign(KINDS, { form: HTMLFormElement, label: HTMLLabelElement, output: HTMLOutputElement, template: HTMLTemplateElement, script: HTMLScriptElement, dialog: HTMLDialogElement, slot: HTMLSlotElement });

  // ---- a canvas: what is drawn on it is kept, and handed over as a drawing once it is done ----
  const inks = new Map();
  define(HTMLCanvasElement.prototype, {
    get width() { const own = parseInt(this.getAttribute("width")); return own >= 0 ? own : 300; }, set width(value) { this.setAttribute("width", Math.max(0, Number(value) | 0)); const ink = inks.get(this); if (ink) ink.reset(); }, get height() { const own = parseInt(this.getAttribute("height")); return own >= 0 ? own : 150; }, set height(value) { this.setAttribute("height", Math.max(0, Number(value) | 0)); const ink = inks.get(this); if (ink) ink.reset(); },
    getContext(kind) { if (kind !== "2d") { gap("a canvas that uses " + kind); return null; } if (!inks.has(this)) inks.set(this, new (part("canvas"))(this)); return inks.get(this); },
    toDataURL() { gap("a canvas saved as a picture"); return "data:,"; }, toBlob(act) { gap("a canvas saved as a picture"); later(() => act(null), 0); },
  });
  const inked = () => { for (const [node, ink] of inks) if (ink.changed) { ink.changed = false; $.draw(at, node.$id, ink.svg()); } };
  const parts = {}, part = (name) => (parts[name] ||= $.part(name)({ $, G, gap, D, document }));

  // ---- the page ----
  let running = null;
  define(Document.prototype, {
    get readyState() { return ready; }, get currentScript() { return running; }, get activeElement() { return (focused && focused.isConnected && focused) || this.body; }, get doctype() { return { name: "html", nodeType: 10 }; }, get cookie() { return ""; }, set cookie(_) {}, get referrer() { return ""; }, get characterSet() { return "UTF-8"; }, get contentType() { return "text/html"; }, get domain() { return ""; }, get lastModified() { return new Date().toLocaleString(); }, get scrollingElement() { return this.documentElement; }, get fullscreenElement() { return null; }, get implementation() { return { createHTMLDocument: () => apart(""), hasFeature: () => true }; }, get baseURI() { return "file:///"; }, get dir() { return this.documentElement.getAttribute("dir") || ""; }, set dir(value) { this.documentElement.setAttribute("dir", value); },
    get childNodes() { return list([this.documentElement]); }, get children() { return list([this.documentElement]); }, get body() { return this.documentElement.children.find((one) => one.localName === "body") || null; }, get head() { return this.documentElement.children.find((one) => one.localName === "head") || null; },
    get title() { const own = this.querySelector("title"); return own ? own.textContent.replace(/\s+/g, " ").trim() : ""; }, set title(value) { let own = this.querySelector("title"); if (!own) { own = this.createElement("title"); if (!this.head) return; this.head.append(own); } own.textContent = value; },
    get forms() { return this.querySelectorAll("form"); }, get images() { return this.querySelectorAll("img"); }, get links() { return this.querySelectorAll("a[href]"); }, get scripts() { return this.querySelectorAll("script"); },
    get adoptedStyleSheets() { return (this.$sheets ||= []); }, set adoptedStyleSheets(all) { for (const own of this.$sheets || []) own.$put(null); this.$sheets = [...all]; for (const own of this.$sheets) own.$put(this.head || this.documentElement); },
    createElement(tag, options) { tag = String(tag); if (!/^[a-zA-Z][^\s\/>\0]*$/.test(tag)) throw wrong("The tag name provided ('" + tag + "') is not a valid name.", "InvalidCharacterError"); const node = this.createElementNS(HTML, tag.toLowerCase()); if (options && options.is) node.setAttribute("is", options.is); return node; },
    createElementNS(space, tag) { tag = String(tag); if (!/^[a-zA-Z_][^\s\/>\0]*$/.test(tag)) throw wrong("The tag name provided ('" + tag + "') is not a valid name.", "InvalidCharacterError"); const node = wrap(page, $.make(at, space === null ? HTML : String(space), tag.replace(/^svg:/, ""))); if (!node) throw wrong("The page is full.", "QuotaExceededError"); if (tag === "script") fresh.add(node); if (own.size) awake(node); return node; },
    createTextNode(words) { return wrap(page, $.makeText(at, String(words))); }, createComment(words) { return wrap(page, $.comment(at, String(words))); }, createDocumentFragment() { return wrap(page, $.make(at, HTML, "#document-fragment")); },
    createAttribute(name) { return { name, value: "" }; }, createEvent(name) { const Kind = events[name.replace(/s$/, "")] || events.Event; return new Kind(""); }, importNode(node, deeply) { return node.cloneNode(deeply); }, adoptNode(node) { node.remove(); return node; },
    querySelector(selector) { return wrap(page, $.query(at, this.$id, sound(selector), false)[0] ?? -1); }, querySelectorAll(selector) { return list($.query(at, this.$id, sound(selector), true).map((id) => wrap(page, id))); },
    getElementById(id) { return id === "" ? null : wrap(page, $.byId(at, String(id))); }, getElementsByTagName(name) { return this.querySelectorAll(name); }, getElementsByClassName(name) { return Element.prototype.getElementsByClassName.call(this, name); }, getElementsByName(name) { return this.querySelectorAll('[name="' + G.CSS.escape(name) + '"]'); },

    hasFocus() { return false; }, execCommand() { return false; }, getSelection() { return G.getSelection(); }, getAnimations() { return []; }, startViewTransition(act) { const done = Promise.resolve(act && act()); return { finished: done, ready: done, updateCallbackDone: done, skipTransition() {} }; }, open() { return this; }, close() {},
    write(...all) { const html = all.join(""); if (stack.length && running) { stack.push({ up: running.parentNode || this.body || this.documentElement, all: parsed(html, (running.parentNode || {}).localName || "div") }); return; } if (this.body) fill(this.body, html); }, writeln(...all) { this.write(all.join("") + "\n"); },
    createNodeIterator(root, show, filter) { return this.createTreeWalker(root, show, filter); },
  });
  delete document.readyState;
  define(document, { get defaultView() { return G; } });
  const walker = Document.prototype.createTreeWalker;
  Document.prototype.createTreeWalker = function (root, show = -1, filter) { const own = walker.call(this, root, show, filter), all = [], next = own.nextNode; for (let node = next.call(own); node; node = next.call(own)) all.push(node); let from = -1; return { root, currentNode: root, nextNode() { if (from + 1 >= all.length) return null; from += 1; return (this.currentNode = all[from]); }, previousNode() { if (from <= 0) return null; from -= 1; return (this.currentNode = all[from]); } }; };
  const apart = (html) => { const top = document.createElement("html"), head = document.createElement("head"), body = document.createElement("body"); top.append(head, body); fill(body, html); return { documentElement: top, head, body, nodeType: 9, title: "", querySelector: (one) => top.querySelector(one), querySelectorAll: (one) => top.querySelectorAll(one), getElementById: (id) => top.querySelector("#" + G.CSS.escape(id)), getElementsByTagName: (one) => top.querySelectorAll(one), createElement: (tag) => document.createElement(tag), createElementNS: (space, tag) => document.createElementNS(space, tag), createTextNode: (words) => document.createTextNode(words) }; };

  // ---- the window ----
  const stored = () => { const all = new Map(); const base = { getItem: (name) => all.get(String(name)) ?? null, setItem: (name, value) => { all.set(String(name), String(value)); }, removeItem: (name) => { all.delete(String(name)); }, clear: () => all.clear(), key: (from) => [...all.keys()][from] ?? null };
    return new Proxy(base, { get: (_, name) => (name === "length" ? all.size : name in base ? base[name] : all.get(name)), set: (_, name, value) => { all.set(String(name), String(value)); return true; }, has: (_, name) => name in base || all.has(name), deleteProperty: (_, name) => { all.delete(name); return true; }, ownKeys: () => [...all.keys()], getOwnPropertyDescriptor: (_, name) => (all.has(name) ? { value: all.get(name), enumerable: true, configurable: true, writable: true } : undefined) }); };
  const media = (query) => String(query).toLowerCase().split(",").some((one) => { const not = /^\s*not\b/.test(one), [wide, tall] = $.size(at); let on = true;
    for (const word of one.replace(/\([^()]*\)/g, " ").split(/\s+/)) if (word === "print" || word === "speech") on = false;
    for (const [, inside] of one.matchAll(/\(([^()]*)\)/g)) { let [name, value = ""] = inside.split(":").map((part) => part.trim()); const px = (v) => parseFloat(v) * (/r?em$/.test(v) ? 16 : 1), range = /^(?:([\d.]+\w*)\s*(<=?)\s*)?(width|height)(?:\s*([<>]=?|=)\s*([\d.]+\w*))?$/.exec(inside.trim());
      if (range) { const is = range[3] === "width" ? wide : tall, cmp = (a, sign, b) => (sign === "<" ? a < b : sign === "<=" ? a <= b : sign === ">" ? a > b : sign === ">=" ? a >= b : a === b); on = on && (!range[1] || cmp(px(range[1]), range[2], is)) && (!range[4] || cmp(is, range[4], px(range[5]))); continue; }
      on = on && Boolean(({ "min-width": () => wide >= px(value), "max-width": () => wide <= px(value), "min-height": () => tall >= px(value), "max-height": () => tall <= px(value), "prefers-color-scheme": () => value === "light", "prefers-reduced-motion": () => value === "no-preference", "prefers-contrast": () => value === "no-preference", "prefers-reduced-transparency": () => value === "no-preference", orientation: () => value === (tall >= wide ? "portrait" : "landscape"), hover: () => value === "none", "any-hover": () => value === "none", pointer: () => value === "none", "any-pointer": () => value === "none", "display-mode": () => value === "browser", scripting: () => value === "enabled" || !value, color: () => true, "min-resolution": () => 2 >= parseFloat(value) / (/dpi$/.test(value) ? 96 : 1), "forced-colors": () => value === "none", "-webkit-min-device-pixel-ratio": () => 2 >= parseFloat(value), "min-device-pixel-ratio": () => 2 >= parseFloat(value) }[name] || (() => false))()); }
    return on !== not; });
  const lists = new Set(), sizes = new Set(), sights = new Set(); let size = null;
  class ResizeObserver { constructor(act) { this.$act = act; this.$on = new Map(); } observe(node) { if (!this.$on.has(node)) this.$on.set(node, null); sizes.add(this); } unobserve(node) { this.$on.delete(node); } disconnect() { this.$on.clear(); sizes.delete(this); } }
  class IntersectionObserver {
    constructor(act, options = {}) { this.$act = act; this.$on = new Map(); this.root = options.root || null; this.rootMargin = options.rootMargin || "0px"; this.thresholds = [options.threshold ?? 0].flat(); }
    observe(node) { if (!this.$on.has(node)) this.$on.set(node, null); sights.add(this); } unobserve(node) { this.$on.delete(node); } disconnect() { this.$on.clear(); sights.delete(this); } takeRecords() { return []; }
  }
  const look = () => {
    const [wide, tall] = $.size(at); if (size && (size[0] !== wide || size[1] !== tall)) { size = [wide, tall]; fire(G, new events.UIEvent("resize")); if (typeof G.visualViewport.onresize === "function") guarded(G.visualViewport.onresize); } size = [wide, tall];
    for (const one of lists) { const is = media(one.media); if (is !== one.$was) { one.$was = is; fire(one, Object.assign(new Event("change"), { matches: is, media: one.media })); } }
  };
  const watch = () => {
    for (const one of [...sizes]) { const all = []; for (const [node, was] of one.$on) { const box = node.getBoundingClientRect(), side = (name) => parseFloat($.style(at, node.$id, name, "")) || 0, x = side("padding-left"), y = side("padding-top"), wide = Math.max(0, node.clientWidth ? node.clientWidth - x - side("padding-right") : box.width), tall = Math.max(0, node.clientHeight ? node.clientHeight - y - side("padding-bottom") : box.height), key = wide + "x" + tall; if (was === key || (was === null && key === "0x0" && !node.isConnected)) continue; one.$on.set(node, key); all.push({ target: node, contentRect: new D.DOMRect(x, y, wide, tall), contentBoxSize: [{ inlineSize: wide, blockSize: tall }], borderBoxSize: [{ inlineSize: box.width, blockSize: box.height }], devicePixelContentBoxSize: [{ inlineSize: wide * 2, blockSize: tall * 2 }] }); } if (all.length) guarded(() => one.$act.call(one, all, one)); }
    for (const one of [...sights]) { const all = [], [wide, tall] = $.size(at), by = one.rootMargin.trim().split(/\s+/), m = [by[0], by[1] ?? by[0], by[2] ?? by[0], by[3] ?? by[1] ?? by[0]].map((v, side) => parseFloat(v) * (/%$/.test(v) ? (side % 2 ? wide : tall) / 100 : 1) || 0), base = one.root instanceof Element ? one.root.getBoundingClientRect() : new D.DOMRect(0, 0, wide, tall), view = new D.DOMRect(base.x - m[3], base.y - m[0], base.width + m[1] + m[3], base.height + m[0] + m[2]);
      for (const [node, was] of one.$on) { const box = node.getBoundingClientRect(), x = Math.max(box.left, view.left), y = Math.max(box.top, view.top), w = Math.min(box.right, view.right) - x, h = Math.min(box.bottom, view.bottom) - y, isIntersecting = node.isConnected && node.getClientRects().length > 0 && w >= 0 && h >= 0, area = box.width * box.height, ratio = isIntersecting ? (area ? (w * h) / area : 1) : 0, step = isIntersecting ? 1 + one.thresholds.filter((t) => ratio >= t && (t > 0 || ratio > 0)).length : 0;
        if (was === step) continue; one.$on.set(node, step); all.push({ target: node, isIntersecting: isIntersecting && (one.thresholds.some((t) => ratio >= t)), intersectionRatio: ratio, boundingClientRect: box, intersectionRect: isIntersecting ? new D.DOMRect(x, y, w, h) : new D.DOMRect(), rootBounds: view, time: START + now }); }
      if (all.length) guarded(() => one.$act.call(one, all, one)); }
  };
  // A browser without a window draws a frame only where something makes it: two at the start, one when the page is
  // drawn over, and a few when the picture is taken. The first two are as good as one, so nothing has moved yet when the
  // page is read.
  const frame = () => { look(); const all = wanted; wanted = []; for (const one of all) guarded(() => one.act.call(G, now < 500 ? START : START + now)); watch(); inked(); };
  const waits = () => wanted.length || sizes.size || sights.size || lists.size || (heard.has(G) && (heard.get(G).get("resize") || []).length) || typeof G.onresize === "function" || inks.size;

  const motion = (node, steps, options) => {
    const own = typeof options === "number" ? { duration: options } : options || {}, all = Array.isArray(steps) ? steps : Object.entries(steps || {}).reduce((out, [name, value]) => { (Array.isArray(value) ? value : [value]).forEach((one, from) => { (out[from] ||= {})[name] = one; }); return out; }, []), time = (own.delay || 0) + (own.duration || 0) * (own.iterations || 1);
    const put = (one) => { for (const [name, value] of Object.entries(one || {})) if (!/^(offset|easing|composite)$/.test(name)) node.style[name] = value; };
    let finish; const finished = new Promise((go) => { finish = go; }), it = Object.assign(new EventTarget(), { finished, ready: Promise.resolve(), playState: "running", currentTime: 0, effect: { target: node }, onfinish: null, play() {}, pause() {}, reverse() {}, commitStyles() {}, cancel() { cancel(id); }, finish() { cancel(id); end(); } });
    const end = () => { it.playState = "finished"; if (/forwards|both/.test(own.fill || "")) put(all.at(-1)); finish(it); fire(it, new Event("finish")); }, id = Number.isFinite(time) ? later(end, time) : 0;
    return it;
  };
  class URLSearchParams {
    constructor(from = "") { this.$all = typeof from === "string" ? from.replace(/^\?/, "").split("&").filter(Boolean).map((one) => { const [name, ...value] = one.split("="); return [name, value.join("=")].map((part) => decodeURIComponent(part.replace(/\+/g, " "))); }) : from && from[Symbol.iterator] ? [...from].map(([name, value]) => [String(name), String(value)]) : Object.entries(from || {}).map(([name, value]) => [name, String(value)]); }
    get(name) { const own = this.$all.find((one) => one[0] === name); return own ? own[1] : null; } getAll(name) { return this.$all.filter((one) => one[0] === name).map((one) => one[1]); } has(name) { return this.$all.some((one) => one[0] === name); } append(name, value) { this.$all.push([String(name), String(value)]); } delete(name) { this.$all = this.$all.filter((one) => one[0] !== name); } set(name, value) { const own = this.$all.find((one) => one[0] === name); if (own) own[1] = String(value); else this.append(name, value); }
    sort() { this.$all.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0)); } forEach(act) { for (const [name, value] of this.$all) act(value, name, this); } entries() { return this.$all[Symbol.iterator](); } keys() { return this.$all.map((one) => one[0])[Symbol.iterator](); } values() { return this.$all.map((one) => one[1])[Symbol.iterator](); } [Symbol.iterator]() { return this.entries(); } get size() { return this.$all.length; } toString() { return this.$all.map((one) => one.map((part) => encodeURIComponent(part).replace(/%20/g, "+")).join("=")).join("&"); }
  }
  class URL {
    constructor(href, base) { const whole = base === undefined ? $.join(String(href), "") : $.join(String(base), String(href)), own = /^([a-z][a-z0-9+.-]*:)(\/\/(?:([^@\/?#]*)@)?([^:\/?#]*)(?::(\d+))?)?([^?#]*)(\?[^#]*)?(#.*)?$/i.exec(whole); if (!own) throw new TypeError("Invalid URL"); [, this.protocol, , , this.hostname = "", this.port = "", this.pathname, this.search = "", this.hash = ""] = own; this.username = this.password = ""; this.$slashes = own[2] !== undefined; this.searchParams = new URLSearchParams(this.search); }
    get host() { return this.hostname + (this.port && ":" + this.port); } get origin() { return /^https?:/.test(this.protocol) ? this.protocol + "//" + this.host : "null"; } get href() { const search = String(this.searchParams); return this.protocol + (this.$slashes ? "//" + this.host : "") + this.pathname + (search ? "?" + search : "") + this.hash; } toString() { return this.href; } toJSON() { return this.href; }
    static canParse(href, base) { try { new URL(href, base); return true; } catch { return false; } } static createObjectURL() { gap("a link to something a script made"); return "blob:null/0"; } static revokeObjectURL() {}
  }
  const SET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  const btoa = (value) => { const own = String(value); let out = ""; for (let from = 0; from < own.length; from += 3) { const three = [0, 1, 2].map((by) => own.charCodeAt(from + by)); if (three.some((code) => code > 255)) throw wrong("The string to be encoded contains characters outside of the Latin1 range.", "InvalidCharacterError"); const n = (three[0] << 16) | ((three[1] || 0) << 8) | (three[2] || 0), have = Math.min(3, own.length - from); for (let by = 0; by < 4; by += 1) out += by <= have ? SET[(n >> (18 - 6 * by)) & 63] : "="; } return out; };
  const atob = (value) => { const own = String(value).replace(/[\s=]/g, ""); let out = "", bits = 0, held = 0; for (const one of own) { const code = SET.indexOf(one); if (code < 0) throw wrong("The string to be decoded is not correctly encoded.", "InvalidCharacterError"); held = ((held << 6) | code) & 0xffffff; bits += 6; if (bits >= 8) { bits -= 8; out += String.fromCharCode((held >> bits) & 255); } } return out; };
  class TextEncoder { get encoding() { return "utf-8"; } encode(words = "") { return Uint8Array.from(unescape(encodeURIComponent(String(words).toWellFormed())), (one) => one.charCodeAt(0)); } }
  class TextDecoder { get encoding() { return "utf-8"; } decode(bytes) { if (!bytes) return ""; const own = bytes.buffer ? new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength) : new Uint8Array(bytes); let out = ""; for (const one of own) out += String.fromCharCode(one); try { return decodeURIComponent(escape(out)); } catch { return out; } } }
  class AbortSignal extends EventTarget { constructor() { super(); this.aborted = false; this.reason = undefined; } throwIfAborted() { if (this.aborted) throw this.reason; } static timeout() { return new AbortSignal(); } static abort() { const own = new AbortSignal(); own.aborted = true; return own; } }
  class AbortController { constructor() { this.signal = new AbortSignal(); } abort(reason = wrong("signal is aborted without reason", "AbortError")) { if (this.signal.aborted) return; this.signal.aborted = true; this.signal.reason = reason; fire(this.signal, new Event("abort")); } }
  const inData = (url) => { const own = /^data:([^,]*),(.*)$/s.exec(String(url)); return own && { type: own[1].replace(/;base64$/, "") || "text/plain", body: /;base64$/.test(own[1]) ? new TextDecoder().decode(Uint8Array.from(atob(decodeURIComponent(own[2])), (one) => one.charCodeAt(0))) : decodeURIComponent(own[2]) }; };
  const offline = (url) => { if (/^https?:|^\/\//.test(String(url))) $.tell("Not loaded, it is on the web: " + url); };
  const fetch = (from) => { const url = from && from.url ? from.url : from, own = inData(url); if (!own) { offline(url); return Promise.reject(new TypeError("Failed to fetch")); } const text = () => Promise.resolve(own.body); return Promise.resolve({ ok: true, status: 200, statusText: "OK", url, headers: new Map([["content-type", own.type]]), text, json: () => text().then(JSON.parse), clone() { return this; } }); };
  class XMLHttpRequest extends EventTarget { constructor() { super(); Object.assign(this, { readyState: 0, status: 0, responseText: "", response: "", statusText: "" }); } open(_, url, wait = true) { this.$url = url; this.$wait = wait; this.readyState = 1; } setRequestHeader() {} overrideMimeType() {} getResponseHeader() { return null; } getAllResponseHeaders() { return ""; } abort() {}
    send() { const own = inData(this.$url), end = () => { this.readyState = 4; if (own) Object.assign(this, { status: 200, responseText: own.body, response: own.body }); fire(this, new Event("readystatechange")); fire(this, new Event(own ? "load" : "error")); fire(this, new Event("loadend")); }; if (!own) offline(this.$url); if (this.$wait) later(end, 1); else { end(); if (!own) throw wrong("Failed to execute 'send' on 'XMLHttpRequest': Failed to load.", "NetworkError"); } } }
  class CSSStyleSheet { constructor() { this.$text = ""; this.$nodes = []; } replaceSync(value) { this.$text = String(value); for (const node of this.$nodes) node.textContent = this.$text; } replace(value) { this.replaceSync(value); return Promise.resolve(this); } insertRule(rule, from = 0) { this.replaceSync(from ? this.$text + rule : rule + this.$text); return from; } get cssRules() { return []; } $put(up) { if (!up) { this.$nodes.forEach((node) => node.remove()); this.$nodes = []; return; } const node = document.createElement("style"); node.textContent = this.$text; up.append(node); this.$nodes.push(node); } }
  const sheets = D.sheetOf; for (const Kind of [KINDS.style, KINDS.link]) Object.defineProperty(Kind.prototype, "sheet", { get() { const node = this, own = sheets(node); if (own) Object.assign(own, { insertRule(rule, from = 0) { const all = [...own.cssRules].map((one) => one.cssText); all.splice(from, 0, String(rule)); node.textContent = all.join("\n"); return from; }, deleteRule(from) { const all = [...own.cssRules].map((one) => one.cssText); all.splice(from, 1); node.textContent = all.join("\n"); } }); return own; }, configurable: true });
  class FormData { constructor(form) { this.$all = []; if (form) for (const one of form.elements) { const name = one.getAttribute("name"); if (!name || one.disabled || /^(button|submit|reset|image|file)$/.test(one.type) || (/^(checkbox|radio)$/.test(one.type) && !one.checked)) continue; if (one.localName === "select") for (const own of one.selectedOptions) this.append(name, own.value); else if ("value" in one) this.append(name, one.value); } } }
  for (const name of ["get", "getAll", "has", "append", "delete", "set", "forEach", "entries", "keys", "values", Symbol.iterator]) Object.defineProperty(FormData.prototype, name, Object.getOwnPropertyDescriptor(URLSearchParams.prototype, name));
  class Blob { constructor(all = [], options = {}) { this.$text = all.map(String).join(""); this.type = options.type || ""; } get size() { return new TextEncoder().encode(this.$text).length; } text() { return Promise.resolve(this.$text); } }
  // The page around this one is there, as it is in a browser, but nothing in it can be reached.
  const outside = new Proxy(Object.create(null), { get: (_, name) => (name === "postMessage" || name === "focus" ? () => {} : name === "length" ? 0 : name === "closed" ? false : name === "then" || typeof name === "symbol" ? undefined : (() => { throw wrong("Blocked a frame from accessing a cross-origin frame.", "SecurityError"); })()), set() { throw wrong("Blocked a frame from accessing a cross-origin frame.", "SecurityError"); }, has: () => false, ownKeys: () => [] });
  const chance = (into) => { for (let from = 0; from < into.length; from += 1) into[from] = Math.floor(Math.random() * 2 ** 32); return into; };
  const RealDate = Date, opened = RealDate.now();
  const place = { href: "about:srcdoc", protocol: "about:", host: "", hostname: "", port: "", pathname: "srcdoc", search: "", origin: "null", ancestorOrigins: [], hash: "", assign() {}, replace() {}, reload() {}, toString() { return this.href; } };
  Object.setPrototypeOf(G, EventTarget.prototype);
  // An element with an id is there under that name, where nothing else is.
  const names = () => { for (const node of document.querySelectorAll("[id]")) { const name = node.id; if (name && !(name in G)) Object.defineProperty(G, name, { get: () => wrap(page, $.byId(at, name)) ?? undefined, set(value) { Object.defineProperty(G, name, { value, writable: true, enumerable: true, configurable: true }); }, configurable: true }); } };
  for (const name of ["addEventListener", "removeEventListener", "dispatchEvent"]) delete G[name];
  Object.assign(G, events, { NodeList, HTMLCollection: NodeList, DOMException, MutationObserver, ResizeObserver, IntersectionObserver, CSSStyleSheet, FormData, Blob, File: Blob, FileList: class FileList {}, SVGAngle: class SVGAngle {}, SVGMatrix: D.DOMMatrix, FileReader: class FileReader extends EventTarget { readAsText() {} readAsDataURL() {} readAsArrayBuffer() {} abort() {} }, AbortController, AbortSignal, URL, URLSearchParams, TextEncoder, TextDecoder, XMLHttpRequest, fetch, atob, btoa, customElements, DocumentFragment, ShadowRoot: DocumentFragment, CharacterData: D.CharacterData, Window: EventTarget,
    HTMLFormElement, HTMLLabelElement, HTMLOutputElement, HTMLTemplateElement, HTMLScriptElement, HTMLDialogElement, HTMLSlotElement, HTMLTextAreaElement, HTMLSelectElement, HTMLOptionElement, HTMLButtonElement, HTMLAnchorElement: KINDS.a, HTMLStyleElement: KINDS.style, HTMLLinkElement: KINDS.link, HTMLTableElement: KINDS.table, HTMLTableRowElement: KINDS.tr, HTMLTableCellElement: KINDS.td, HTMLDetailsElement: D.HTMLDetailsElement, HTMLMediaElement: D.HTMLMediaElement, HTMLVideoElement: D.HTMLMediaElement, HTMLAudioElement: D.HTMLMediaElement, HTMLElement: taking(HTMLElement),
    setTimeout: timer(false), setInterval: timer(true), setImmediate: undefined, clearTimeout: cancel, clearInterval: cancel, requestAnimationFrame(act) { if (typeof act !== "function") throw new TypeError("The callback provided as parameter 1 is not a function."); const id = ++order; wanted.push({ id, act }); return id; }, cancelAnimationFrame(id) { wanted = wanted.filter((one) => one.id !== id); }, requestIdleCallback: (act) => later(() => act({ didTimeout: false, timeRemaining: () => 50 }), 1), cancelIdleCallback: cancel, queueMicrotask(act) { Promise.resolve().then(() => guarded(act)); }, reportError: report,
    localStorage: stored(), sessionStorage: stored(), location: place, history: { length: 1, state: null, scrollRestoration: "auto", pushState(state) { this.state = state; }, replaceState(state) { this.state = state; }, back() {}, forward() {}, go() {} }, origin: "file://", name: "", closed: false, length: 0, opener: null, parent: outside, top: outside, frameElement: null, isSecureContext: true, crossOriginIsolated: false, status: "",
    navigator: { userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/140.0.0.0 Safari/537.36", language: "en-US", languages: ["en-US"], platform: "Linux x86_64", vendor: "Google Inc.", onLine: true, appVersion: "5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/140.0.0.0 Safari/537.36", appName: "Netscape", appCodeName: "Mozilla", product: "Gecko", plugins: [], mimeTypes: [], doNotTrack: null, maxTouchPoints: 0, hardwareConcurrency: 4, cookieEnabled: false, webdriver: false, clipboard: { writeText: () => Promise.reject(wrong("Document is not focused.", "NotAllowedError")), readText: () => Promise.reject(wrong("Document is not focused.", "NotAllowedError")) }, sendBeacon: () => false, vibrate: () => false, share: undefined }, screen: { width: 400, height: 300, availWidth: 400, availHeight: 300, colorDepth: 24, pixelDepth: 24, orientation: { type: "landscape-primary", angle: 0 } },
    performance: Object.assign(new EventTarget(), { now: () => START + now + (RealDate.now() - opened) / 1e6, timeOrigin: opened, mark() {}, measure() {}, clearMarks() {}, clearMeasures() {}, getEntriesByType: () => [], getEntriesByName: () => [], getEntries: () => [], timing: { navigationStart: opened } }), visualViewport: { get width() { return $.size(at)[0]; }, get height() { return $.size(at)[1]; }, scale: 1, offsetLeft: 0, offsetTop: 0, addEventListener() {}, removeEventListener() {} },
    crypto: { getRandomValues: chance, randomUUID: () => "10000000-1000-4000-8000-100000000000".replace(/[018]/g, (one) => (one ^ (Math.floor(Math.random() * 16) >> (one / 4))).toString(16)) }, alert() {}, confirm: () => false, prompt: () => null, print() {}, open: () => null, close() {}, stop() {}, focus() {}, blur() {}, scrollTo() {}, scroll() {}, scrollBy() {}, moveTo() {}, resizeTo() {}, postMessage(data) { later(() => fire(G, new events.MessageEvent("message", { data, origin: "file://", source: G })), 0); },
    matchMedia(query) { const own = Object.assign(new EventTarget(), { media: String(query), onchange: null, $was: media(query), addListener(act) { this.addEventListener("change", act); }, removeListener(act) { this.removeEventListener("change", act); } }); Object.defineProperty(own, "matches", { get: () => media(own.media), enumerable: true }); const add = own.addEventListener; own.addEventListener = function (...all) { lists.add(own); add.apply(own, all); }; return own; },
    getSelection: () => ({ rangeCount: 0, isCollapsed: true, anchorNode: null, focusNode: null, removeAllRanges() {}, addRange() {}, getRangeAt() { throw wrong("0 is not a valid index.", "IndexSizeError"); }, toString: () => "" }), structuredClone(value) { const seen = new Map(), copy = (one) => { if (typeof one === "function" || one instanceof Node) throw wrong("It could not be cloned.", "DataCloneError"); if (typeof one !== "object" || one === null) return one; if (seen.has(one)) return seen.get(one); const keep = (made) => { seen.set(one, made); return made; }; if (one instanceof RealDate) return keep(new RealDate(+one)); if (one instanceof RegExp) return keep(new RegExp(one)); if (one instanceof Map) { const made = keep(new Map()); for (const [a, b] of one) made.set(copy(a), copy(b)); return made; } if (one instanceof Set) { const made = keep(new Set()); for (const a of one) made.add(copy(a)); return made; } if (ArrayBuffer.isView(one)) return keep(one.slice()); const made = keep(Array.isArray(one) ? [] : {}); for (const name of Object.keys(one)) made[name] = copy(one[name]); return made; }; return copy(value); },
    Option: function (words = "", value, _, selected) { const own = document.createElement("option"); own.textContent = words; if (value !== undefined) own.setAttribute("value", value); if (selected) own.setAttribute("selected", ""); return own; }, Audio: function (src) { const own = document.createElement("audio"); if (src) own.setAttribute("src", src); return own; }, DOMParser: class { parseFromString(html) { return apart(html); } }, XMLSerializer: class { serializeToString(node) { return node.outerHTML ?? inner(node); } },
    BroadcastChannel: class extends EventTarget { postMessage() {} close() {} }, WebSocket: class extends EventTarget { constructor(url) { super(); offline(String(url).replace(/^ws/, "http")); this.readyState = 3; later(() => { fire(this, new Event("error")); fire(this, new Event("close")); }, 1); } send() {} close() {} }, EventSource: class extends EventTarget { constructor(url) { super(); offline(url); this.readyState = 2; later(() => fire(this, new Event("error")), 1); } close() {} },
    console: Object.fromEntries(["log", "warn", "error", "info", "debug", "table", "dir", "group", "groupCollapsed", "groupEnd", "time", "timeEnd", "timeLog", "trace", "assert", "count", "clear"].map((name) => [name, (...all) => { if (/^(log|warn|error)$/.test(name)) $.say(all.map((one) => { try { return String(one); } catch { return "?"; } }).join(" ")); }])) });
  Object.defineProperties(G, { outerWidth: { get: () => $.size(at)[0], configurable: true }, outerHeight: { get: () => $.size(at)[1], configurable: true }, event: { value: undefined, writable: true, configurable: true } });
  for (const tag of ["Div", "Span", "Paragraph", "Heading", "UList", "OList", "LI", "Body", "Head", "Html", "TableSection", "TableCaption", "TableCol", "Pre", "Quote", "HR", "BR", "FieldSet", "Legend", "DataList", "OptGroup", "Title", "Meta", "Picture", "Source", "Track", "Map", "Object", "Embed", "Data", "Time", "Mod", "Unknown"]) G["HTML" + tag + "Element"] = HTMLElement;
  for (const tag of ["SVG", "G", "Path", "Circle", "Rect", "Line", "Text", "Graphics", "Geometry", "Polygon", "Polyline", "Ellipse", "TSpan", "Use", "Defs"]) G["SVG" + tag + "Element"] = D.SVGElement;
  G.HTMLProgressElement = G.HTMLMeterElement = Meter; G.webkitURL = URL; G.self = G.window = G; G.document = document;
  const fonts = document.fonts; Object.assign(fonts, { size: 0, forEach() {}, delete() {}, clear() {}, has: () => false }); G.FontFace = class { constructor(family) { this.family = family; this.status = "loaded"; this.loaded = Promise.resolve(this); gap("a font that a script loads"); } load() { return this.loaded; } };
  // The hour is the real one, moved on by as much as has passed here.
  G.Date = new Proxy(RealDate, { construct: (_, all, to) => Reflect.construct(RealDate, all.length ? all : [RealDate.now() + now], to === G.Date ? RealDate : to), apply: () => new RealDate(RealDate.now() + now).toString(), get: (own, name) => (name === "now" ? () => RealDate.now() + Math.floor(now) : Reflect.get(own, name)) }); RealDate.prototype.constructor = G.Date;
  // The engine has no Intl. What pages use most of it is made up for, in American English.
  Object.defineProperty(G, "Intl", { get: () => part("intl"), set(value) { Object.defineProperty(G, "Intl", { value, writable: true, configurable: true }); }, configurable: true });
  define(Number.prototype, { toLocaleString(where, options) { return part("intl").NumberFormat(where, options).format(this.valueOf()); } }); define(BigInt.prototype, { toLocaleString(where, options) { return part("intl").NumberFormat(where, options).format(this.valueOf()); } });
  define(RealDate.prototype, { toLocaleString(where, options) { return part("intl").$date(this, where, options, "both"); }, toLocaleDateString(where, options) { return part("intl").$date(this, where, options, "date"); }, toLocaleTimeString(where, options) { return part("intl").$date(this, where, options, "time"); } });
  define(String.prototype, { localeCompare(other, where, options) { return part("intl").$compare(this, other, options); }, toLocaleUpperCase() { return this.toUpperCase(); }, toLocaleLowerCase() { return this.toLowerCase(); } });
  define(Array.prototype, { toLocaleString() { return this.map((one) => (one === null || one === undefined ? "" : one.toLocaleString())).join(","); } });
  for (const [to, names] of [[Number.prototype, ["toLocaleString"]], [BigInt.prototype, ["toLocaleString"]], [RealDate.prototype, ["toLocaleString", "toLocaleDateString", "toLocaleTimeString"]], [String.prototype, ["localeCompare", "toLocaleUpperCase", "toLocaleLowerCase"]], [Array.prototype, ["toLocaleString"]]]) for (const name of names) Object.defineProperty(to, name, { enumerable: false });

  // ---- running what is written in the page, in the order a browser comes to it ----
  // What comes after a script is not there yet when it runs. So the page is taken apart from its first script on, and put
  // back a piece at a time.
  const stack = [], modules = []; let count = 0;
  const follows = (node) => runs(node) || (node.nodeType === 1 && node.localName !== "template" && node.childElementCount > 0 && node.querySelectorAll("script").some(runs));
  const split = (up) => { const all = up.childNodes, from = all.findIndex(follows); if (from < 0) return; const rest = all.slice(from); for (const one of rest) $.remove(at, one.$id); stack.push({ up, all: rest }); };
  const begin = (node, late) => {
    const type = (node.getAttribute("type") || "").trim().toLowerCase(); if (!runs(node) || (node.hasAttribute("nomodule") && type !== "module")) return;
    const src = node.getAttribute("src"); let code = node.textContent;
    if (src !== null) {
      const web = /^https?:\/\//i.test(src.trim()), got = web ? $.load(link(src.trim(), document.baseURI)) : type === "module" ? "" : $.ownFile(src), own = got[0] === "=" ? { body: got.slice(1) } : inData(src); if (!own) { $.tell(web ? "Not loaded, it is on the web: " + src + " (" + got.slice(1) + ")" : /^\/\//.test(src.trim()) ? "Not loaded, it is on the web: " + src : (type === "module" ? "Not run, as a browser runs no module from a file: " : "Not run, there is no such script beside the page: ") + src); later(() => fire(node, new Event("error")), 0); return; }
      // One that says `defer` waits for the whole page, and one that says `async` comes when it comes.
      code = own.body; if (type !== "module" && !late && node.hasAttribute("async")) late = true; else if (type !== "module" && !late && node.hasAttribute("defer")) { modules.push([node, code, type]); later(() => fire(node, new Event("load")), 0); return; }
      if (late) { later(() => { run(node, code, type); fire(node, new Event("load")); }, 0); return; } later(() => fire(node, new Event("load")), 0);
    }
    if (type === "module" && !late) modules.push([node, code]); else run(node, code, type);
  };
  const run = (node, code, type) => {
    if (!code.trim()) return; count += 1; const was = running, name = "script " + count; running = type === "module" ? null : node;
    try { if (type === "module") $.module(code, name).catch((error) => { if (/could not load|not find|resolv/i.test(String(error))) $.tell("Not run, a script takes in another: " + error); else report(error); }); else $.run(code, name); }
    catch (error) { if (type === "module" && /could not load|not find|resolv/i.test(String(error))) $.tell("Not run, a script takes in another: " + error); else report(error); } finally { running = was; }
  };
  // One thing at a time, so that what stops one of them leaves the others. -1: there is more to do now.
  const todo = [];
  const parse = () => {
    while (stack.length) {
      const top = stack.at(-1), node = top.all.shift(); if (!node) { stack.pop(); if (own.size && top.up.nodeType === 1) for (const one of customs(top.up)) join(one); continue; }
      const script = runs(node), more = !script && follows(node); if (more) split(node);
      // Put last below what is in it, which goes on first.
      const inside = more ? stack.pop() : null; if (!$.insert(at, top.up.$id, node.$id, -1)) continue; if (watchers.size) noted("childList", top.up, { addedNodes: list([node]) });
      if (own.size && node.nodeType === 1) { wake(node); if (!more) for (const one of customs(node)) join(one); } if (node.nodeType === 1 && (/^(style|link)$/.test(node.localName) || node.querySelector("style, link"))) inOrder(node);
      if (inside) stack.push(inside); if (script) { names(); begin(node, false); return false; }
    }
    ready = "interactive"; for (const [node, code, type = "module"] of modules) todo.push(() => run(node, code, type));
    todo.push(() => { fire(document, new Event("readystatechange")); fire(document, new Event("DOMContentLoaded", { bubbles: true })); }, () => { for (const image of document.querySelectorAll("img")) seen(image); }, drain, () => { ready = "complete"; fire(document, new Event("readystatechange")); fire(G, new Event("load")); fire(G, new events.PageTransitionEvent("pageshow")); }, () => { frames = [5, 525, ...Array(9).fill(END)]; });
    todo.unshift(drain, frame); return true;
  };
  const drain = () => { for (let least = 0; due.length && due[0].at <= now && least < 1000; least += 1) guarded(due.shift().act); };
  let parsing = false;
  return (what, time) => {
    if (what === "begin") { size = $.size(at); parsing = true; split(document.documentElement); return -1; }
    if (what === "tick") now = Math.max(now, time);
    if (parsing) { parsing = !parse(); if (!parsing) names(); return -1; }
    if (todo.length) { guarded(todo.shift()); return -1; }
    const next = due.length ? due[0].at : Infinity;
    if (next <= now && !(frames[0] <= now && frames[0] < next)) { guarded(due.shift().act); return -1; }
    while (frames.length && frames[0] <= now) { frames.shift(); if (waits()) { guarded(frame); return -1; } }
    if (now < 525) inked();
    return Math.min(due.length ? due[0].at : Infinity, waits() && frames.length ? frames[0] : Infinity);
  };
})
