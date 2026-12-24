  // The project's own look: a few colours, a typeface and a line. It can change how the picture looks and never
  // whether a change can be seen: what fails to be read, or to be told apart, is put right and reported.
  async function dress(theme, view) {
    const root = document.documentElement.style, used = [], changed = [];
    const put = (name, value) => root.setProperty("--" + name, value);
    const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    const rgb = (value) => {
      if (typeof value !== "string" || !CSS.supports("color", value)) return null;
      canvas.clearRect(0, 0, 1, 1); canvas.fillStyle = value; canvas.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
      return a < 250 ? null : [r, g, b];
    };
    const hex = (colour) => "#" + colour.map((part) => Math.round(part).toString(16).padStart(2, "0")).join("");
    const mix = (a, b, share) => a.map((part, index) => part * share + b[index] * (1 - share));
    const lit = (colour) => { const [r, g, b] = colour.map((part) => { const value = part / 255; return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const contrast = (a, b) => { const [x, y] = [lit(a), lit(b)]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
    // How far apart two colours look, also to someone who does not tell red from green: by lightness and blue to yellow.
    const apart = (a, b) => {
      const [x, y] = [a, b].map((colour) => { const [r, g, l] = colour.map((part) => part / 255); return [0.299 * r + 0.587 * g + 0.114 * l, 0.5 * r + 0.5 * g - l]; });
      const hue = (colour) => { const [r, g, l] = colour; return Math.atan2(Math.sqrt(3) * (g - l), 2 * r - g - l); };
      let turn = Math.abs(hue(a) - hue(b)); if (turn > Math.PI) turn = 2 * Math.PI - turn;
      return { any: Math.hypot(...a.map((part, index) => part - b[index])) / 441, blind: Math.hypot(x[0] - y[0], (x[1] - y[1]) / 1.5), turn };
    };
    const KNOWN = ["paper", "ink", "quiet", "line", "added", "removed", "wash", "space", "font", "titleFont", "titleSize", "titleWeight", "radius", "lineWeight", "lineStyle"];
    const no = (key, why) => changed.push({ key, given: theme[key], why });
    for (const key of Object.keys(theme)) if (!KNOWN.includes(key)) no(key, "not a theme setting");
    const colour = (key) => { if (theme[key] === undefined) return null; const found = rgb(theme[key]); if (found) used.push(key); else no(key, "not a solid colour"); return found; };

    const paper = colour("paper") || [255, 255, 255];
    let ink = colour("ink") || (contrast([24, 24, 27], paper) >= 4.5 ? [24, 24, 27] : [255, 255, 255]);
    if (contrast(ink, paper) < 4.5) { if (theme.ink !== undefined) no("ink", "too close to the paper to read"); ink = contrast([24, 24, 27], paper) > contrast([255, 255, 255], paper) ? [24, 24, 27] : [255, 255, 255]; }
    let quiet = colour("quiet") || mix(ink, paper, 0.62);
    if (contrast(quiet, paper) < 4.5) {
      if (theme.quiet !== undefined) no("quiet", "too faint on the paper to read, so it was darkened or lightened");
      for (let share = 0.1; share <= 1 && contrast(quiet, paper) < 4.5; share += 0.1) quiet = mix(ink, quiet, share);
    }
    let line = colour("line");
    if (line && contrast(line, paper) < 1.25) { no("line", "cannot be seen on the paper"); line = null; }
    put("paper", hex(paper)); put("ink", hex(ink));
    let body2 = mix(ink, paper, 0.84); for (let share = 0.86; share <= 1.001 && contrast(body2, paper) < 4.6; share += 0.02) body2 = mix(ink, paper, share);
    put("ink-2", hex(contrast(body2, paper) < 4.5 ? ink : body2)); put("ink-3", hex(quiet)); put("ink-4", hex(mix(quiet, paper, 0.7)));
    put("rule", hex(mix(ink, paper, 0.14))); put("edge", hex(mix(ink, paper, 0.24)));
    put("leader", hex(line || mix(ink, paper, 0.26))); put("dot", hex(line || mix(ink, paper, 0.55)));
    if (lit(paper) < 0.2) { document.documentElement.dataset.dark = "true"; put("swatch-edge", "rgba(255, 255, 255, .4)"); }

    const range = (key, low, high) => { if (theme[key] === undefined) return null; const value = Number(theme[key]); if (theme[key] === null || theme[key] === "" || !Number.isFinite(value)) { no(key, "not a number"); return null; } used.push(key); const held = Math.max(low, Math.min(high, value)); if (held !== value) no(key, "held between " + low + " and " + high); return held; };

    // Added and removed: two colours that cannot be taken for each other.
    const PALETTE = DiffAnything.palette, usual = { added: rgb(PALETTE.added.solid), removed: rgb(PALETTE.removed.solid) };
    const pair = { added: colour("added") || usual.added, removed: colour("removed") || usual.removed };
    const gap = apart(pair.added, pair.removed);
    if (gap.any < 0.22 || (gap.turn < 0.6 && gap.blind < 0.25)) { for (const key of ["added", "removed"]) if (theme[key] !== undefined) no(key, "added and removed look too much alike"); Object.assign(pair, usual); }
    // The tint behind changed words can be as faint as none. Their strike and underline are always there.
    const wash = range("wash", 0, 0.35);
    for (const key of ["added", "removed"]) {
      const own = theme[key] !== undefined && pair[key] !== usual[key];
      if (!own && wash === null) continue;
      const tint = (share) => "rgba(" + pair[key].map(Math.round).join(", ") + ", " + share + ")";
      PALETTE[key].tint = tint(wash !== null ? wash : key === "added" ? 0.15 : 0.12);
      if (own) Object.assign(PALETTE[key], { solid: hex(pair[key]), ...(key === "removed" ? { strike: hex(pair[key]) } : {}) });
      put(key, hex(pair[key]));
    }
    const space = colour("space");
    if (space) { put("shape", hex(space)); let words = mix(space, [0, 0, 0], 0.5); while (contrast(words, mix(space, [255, 255, 255], 0.26)) < 5) words = mix(words, [0, 0, 0], 0.8); put("shape-ink", hex(words)); }

    // Typefaces the piece itself brings with it can be used beside it.
    const element = (tag) => document.createElement(tag);
    const faces = element("style"); let text = "";
    for (const sheet of view.document.styleSheets) {
      try { for (const rule of sheet.cssRules) if (rule.constructor.name === "CSSFontFaceRule") text += rule.cssText + "\n"; }
      catch (error) { if (sheet.href && /^https:\/\/(fonts\.googleapis\.com|use\.typekit\.net|fonts\.bunny\.net)\//.test(sheet.href)) { const link = element("link"); link.rel = "stylesheet"; link.href = sheet.href; document.head.appendChild(link); } }
    }
    faces.textContent = text; document.head.appendChild(faces);
    const family = (key) => {
      if (theme[key] === undefined) return null;
      const names = String(theme[key]).split(",").map((name) => name.trim().replace(/^["']|["']$/g, "")).filter((name) => /^[\w .&-]+$/.test(name));
      if (!names.length) { no(key, "not a typeface name"); return null; }
      used.push(key);
      return names.map((name) => (/^(ui-)?(serif|sans-serif|monospace|rounded)$|^(system-ui|cursive|-apple-system)$/.test(name) ? name : '"' + name + '"')).join(", ");
    };
    const sans = getComputedStyle(document.documentElement).getPropertyValue("--sans").trim();
    const body = family("font"), title = family("titleFont") || body;
    if (body) put("sans", body + ", " + sans);
    const size = range("titleSize", 16, 44) || 21, weight = range("titleWeight", 100, 900) || 600;
    put("title", weight + " " + size + "px/" + Math.round(size * (size > 28 ? 1.12 : 1.28)) + "px " + (title ? title + ", " : "") + sans);
    const radius = range("radius", 0, 28); if (radius !== null) put("radius", radius + "px");
    const thick = range("lineWeight", 0.5, 3); if (thick !== null) put("line-weight", thick + "px");
    if (theme.lineStyle !== undefined) { if (["solid", "dashed", "dotted"].includes(theme.lineStyle)) { used.push("lineStyle"); if (theme.lineStyle !== "solid") put("line-dash", theme.lineStyle === "dashed" ? "4 4" : "0.1 4"); } else no("lineStyle", "takes solid, dashed or dotted"); }
    await Promise.all([400, 600].map((heavy) => document.fonts.load(heavy + " 14px " + (body || "sans-serif"), "Before 0123")).concat(document.fonts.load(weight + " " + size + "px " + (title || "sans-serif"), "Before 0123"))).catch(() => {});
    const bad = new Set(changed.map((item) => item.key));
    return { used: used.filter((key) => !bad.has(key)), ...(changed.length ? { changed } : {}) };
  }

