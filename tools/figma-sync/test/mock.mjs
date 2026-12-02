// Runs code.js against a stand-in for the Figma Plugin API that enforces the rules Figma throws on
// (sizing modes, enum values, font loading, sizes > 0, vector path grammar), so mistakes show up
// before opening Figma. Then it checks what was drawn: every fill and stroke is bound to a
// variable, theme radii are bound to Radius variables, and each generated page has exactly one
// entry per registry file. It runs twice: once with the chart/market variables in the file, and
// once without, when the plugin must add them.
// Usage: node tools/figma-sync/test/mock.mjs [--only "Page name"]   (--only limits the per-page checks)
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const here = dirname(fileURLToPath(import.meta.url));
const code = readFileSync(join(here, "../code.js"), "utf8");
const registry = join(here, "../../../registry");

// Generated pages and the registry directory each must mirror, one entry per .rs file.
const PAGES = { "AI Elements": "examples/ai", "Crypto Elements": "examples/crypto", Forms: "examples/form", Blocks: "examples/blocks", Charts: "examples/charts" };
// Pixel radii that equal a Radius variable (radius-sm, -md, radius, -xl, -full) and so must be bound.
const TOKEN_RADII = new Set([6, 8, 10, 14, 999, 9999]);
const NEW_PAGES = ["Crypto Elements", "Forms", "Blocks", "Charts"];
const only = process.argv.includes("--only") ? process.argv[process.argv.indexOf("--only") + 1] : null;
const checked = (name) => !only || name === only;

const fail = (m) => { throw new Error(m); };
const oneOf = (v, allowed, what) => allowed.includes(v) || fail(`${what}: ${JSON.stringify(v)} not in ${allowed}`);
const checkPaints = (ps, what) => {
  if (!Array.isArray(ps)) fail(`${what} must be an array`);
  for (const p of ps) {
    if (p.type !== "SOLID") fail(`${what}: only SOLID expected`);
    if ("a" in p.color) fail(`${what}: color has an "a" field`);
    for (const k of ["r", "g", "b"]) if (p.color[k] < 0 || p.color[k] > 1) fail(`${what}: ${k} out of range`);
  }
};
// Figma's path parser: absolute M/L/C/Z (and Q) with space-separated numbers.
const ARITY = { M: 2, L: 2, C: 6, Q: 4, Z: 0 };
const checkPath = (d) => {
  const tok = d.trim().split(/\s+/);
  for (let i = 0; i < tok.length;) {
    const c = tok[i++];
    if (!(c in ARITY)) fail(`vector path: bad command "${c}" in "${d.slice(0, 60)}"`);
    for (let k = 0; k < ARITY[c]; k++, i++) if (!/^-?\d+(\.\d+)?$/.test(tok[i] ?? "")) fail(`vector path: bad number "${tok[i]}" after ${c}`);
  }
  if (tok[0] !== "M") fail("vector path must start with M");
};

function simulate({ extraVars }) {
  let nextId = 100;
  const loadedFonts = new Set();

  class Node {
    constructor(type) {
      this.id = `1:${nextId++}`; this.type = type; this.name = type; this.parent = null; this.children = [];
      this.x = 0; this.y = 0; this.width = 100; this.height = 100; this._data = {};
      this._layoutMode = "NONE"; this._fills = []; this._strokes = []; this.layoutPositioning = "AUTO"; this._radii = [];
    }
    get layoutMode() { return this._layoutMode; }
    set layoutMode(v) { oneOf(v, ["NONE", "HORIZONTAL", "VERTICAL"], "layoutMode"); this._layoutMode = v; }
    get fills() { return this._fills; } set fills(v) { checkPaints(v, `${this.name}.fills`); this._fills = v; }
    get strokes() { return this._strokes; } set strokes(v) { checkPaints(v, `${this.name}.strokes`); this._strokes = v; }
    set primaryAxisAlignItems(v) { oneOf(v, ["MIN", "CENTER", "MAX", "SPACE_BETWEEN"], "primaryAxisAlignItems"); }
    set counterAxisAlignItems(v) { oneOf(v, ["MIN", "CENTER", "MAX", "BASELINE"], `${this.name}.counterAxisAlignItems`); }
    set layoutWrap(v) { if (this._layoutMode !== "HORIZONTAL") fail("layoutWrap needs a horizontal layout"); }
    set strokeAlign(v) { oneOf(v, ["INSIDE", "OUTSIDE", "CENTER"], "strokeAlign"); }
    set strokeCap(v) { oneOf(v, ["NONE", "ROUND", "SQUARE"], "strokeCap"); }
    set strokeJoin(v) { oneOf(v, ["MITER", "BEVEL", "ROUND"], "strokeJoin"); }
    set dashPattern(v) { if (!Array.isArray(v) || v.some((x) => typeof x !== "number" || x < 0)) fail("dashPattern"); }
    set textAutoResize(v) { if (this.type !== "TEXT") fail("textAutoResize on non-text"); oneOf(v, ["NONE", "WIDTH_AND_HEIGHT", "HEIGHT", "TRUNCATE"], "textAutoResize"); }
    set textAlignHorizontal(v) { oneOf(v, ["LEFT", "CENTER", "RIGHT", "JUSTIFIED"], "textAlignHorizontal"); }
    set textDecoration(v) { oneOf(v, ["NONE", "UNDERLINE", "STRIKETHROUGH"], "textDecoration"); }
    set lineHeight(v) { if (typeof v !== "object") fail("lineHeight must be {unit, value}"); }
    set letterSpacing(v) { if (typeof v !== "object") fail("letterSpacing must be {unit, value}"); }
    set itemSpacing(v) { if (typeof v !== "number" || v < 0) fail(`itemSpacing ${v}`); }
    set counterAxisSpacing(v) { if (typeof v !== "number" || v < 0) fail(`counterAxisSpacing ${v}`); }
    set layoutGrow(v) { if (!this.parent || this.parent._layoutMode === "NONE") fail("layoutGrow outside auto layout"); }
    set cornerRadius(v) { if (typeof v !== "number" || v < 0) fail(`cornerRadius ${v}`); this._radii.push(v); }
    set topLeftRadius(v) { this._corner(v); } set topRightRadius(v) { this._corner(v); }
    set bottomLeftRadius(v) { this._corner(v); } set bottomRightRadius(v) { this._corner(v); }
    _corner(v) { if (typeof v !== "number" || v < 0) fail(`corner radius ${v}`); this._radii.push(v); }
    set opacity(v) { if (v < 0 || v > 1) fail(`opacity ${v}`); }
    set fontName(v) { if (!loadedFonts.has(`${v.family}/${v.style}`)) fail(`font not loaded: ${v.family} ${v.style}`); this._font = v; }
    get fontName() { return this._font || { family: "Inter", style: "Regular" }; }
    set characters(v) { const f = this.fontName; if (!loadedFonts.has(`${f.family}/${f.style}`)) fail(`writing text with unloaded font ${f.family} ${f.style}`); if (typeof v !== "string") fail("characters must be a string"); this._chars = v; }
    get characters() { return this._chars; }
    set arcData(v) { if (this.type !== "ELLIPSE") fail("arcData on non-ellipse"); for (const k of ["startingAngle", "endingAngle", "innerRadius"]) if (typeof v[k] !== "number" || Number.isNaN(v[k])) fail(`arcData.${k}`); if (v.innerRadius < 0 || v.innerRadius > 1) fail("arcData.innerRadius"); }
    set vectorPaths(v) {
      if (this.type !== "VECTOR") fail("vectorPaths on non-vector");
      for (const p of v) { oneOf(p.windingRule, ["NONZERO", "EVENODD", "NONE"], "windingRule"); checkPath(p.data); }
    }
    set layoutSizingHorizontal(v) { this._sizing(v, "horizontal"); }
    set layoutSizingVertical(v) { this._sizing(v, "vertical"); }
    _sizing(v, axis) {
      oneOf(v, ["FIXED", "HUG", "FILL"], `layoutSizing ${axis}`);
      const auto = this._layoutMode !== "NONE";
      const parentAuto = this.parent && this.parent._layoutMode && this.parent._layoutMode !== "NONE";
      if (v === "HUG" && !(auto || (this.type === "TEXT" && parentAuto))) fail(`${this.name}: HUG on a node that is not auto layout`);
      if (v === "FILL" && !parentAuto) fail(`${this.name}: FILL needs an auto-layout parent`);
      if (v === "FILL" && this.layoutPositioning === "ABSOLUTE") fail("FILL on an absolute child");
    }
    resize(w, h) {
      if (!(w >= 0.01) || !(h >= 0.01)) fail(`${this.name}: resize(${w}, ${h})`);
      this.width = w; this.height = h;
    }
    rescale(s) { if (!(s > 0)) fail("rescale"); this.width *= s; this.height *= s; }
    appendChild(c) {
      if (c.parent) c.parent.children.splice(c.parent.children.indexOf(c), 1);
      if (["TEXT", "RECTANGLE", "ELLIPSE", "VECTOR"].includes(this.type)) fail(`appendChild on ${this.type}`);
      if (this.type === "INSTANCE") fail("appendChild into an instance");
      c.parent = this; this.children.push(c);
    }
    insertChild(i, c) { this.appendChild(c); }
    remove() { if (this.parent) this.parent.children.splice(this.parent.children.indexOf(this), 1); this.parent = null; }
    findAll(fn) { const out = []; const walk = (n) => { for (const c of n.children) { if (fn(c)) out.push(c); walk(c); } }; walk(this); return out; }
    findAllWithCriteria({ types }) { return this.findAll((n) => types.includes(n.type)); }
    setBoundVariable(k, v) { if (!v || !v.id) fail(`setBoundVariable ${k} without a variable`); }
    setPluginData(k, v) { this._data[k] = v; } getPluginData(k) { return this._data[k] || ""; }
    createInstance() { if (this.type !== "COMPONENT") fail("createInstance on non-component"); const i = new Node("INSTANCE"); i.children = this.children.map((c) => { const n = new Node(c.type); n.parent = i; n._strokes = c._strokes; n._fills = c._fills; n.children = []; return n; }); return i; }
    async loadAsync() {}
  }

  const vars = {};
  const themeNames = ["background", "foreground", "card", "card_foreground", "muted", "muted_foreground", "primary", "primary_foreground", "secondary", "secondary_foreground", "accent", "accent_foreground", "destructive", "destructive_foreground", "border", "input", "ring"];
  const extraNames = ["chart/1", "chart/2", "chart/3", "chart/4", "chart/5", "market/up", "market/down", "send"];
  const radiusNames = ["radius", "radius-card", "radius-md", "radius-sm", "radius-full"];
  const mkVar = (name) => {
    const id = `VariableID:${nextId++}`;
    const v = { id, name, values: {}, get valuesByMode() { return this.values; }, setValueForMode(mode, val) { for (const k of ["r", "g", "b", "a"]) if (!(val[k] >= 0 && val[k] <= 1)) fail(`setValueForMode ${name}: ${k}`); this.values[mode] = val; } };
    vars[id] = v;
    return v;
  };
  const mkCol = (name, names) => ({ name, modes: [{ modeId: `${name}:0`, name: "Mode 1" }], variableIds: names.map((n) => mkVar(n).id) });
  const theme = extraVars ? [...themeNames, ...extraNames] : themeNames;
  const collections = [mkCol("Theme / Light", theme), mkCol("Theme / Dark", theme), mkCol("Radius", radiusNames)];
  const created = [];

  const pages = ["Cover", "Foundations", "Components"].map((n) => { const p = new Node("PAGE"); p.name = n; return p; });
  // The hand-made components already on the page.
  const handMade = new Node("COMPONENT_SET"); handMade.name = "Alert"; handMade.y = 1498; handMade.height = 116; pages[2].appendChild(handMade);
  // A leftover from an older run at 0,0, and a hand-made frame with the same name elsewhere.
  const stray = new Node("FRAME"); stray.name = "Toast"; stray.x = 0; stray.y = 0; pages[0].appendChild(stray);
  const kept = new Node("FRAME"); kept.name = "Toast"; kept.x = 400; kept.y = 80; pages[0].appendChild(kept);
  const root = new Node("DOCUMENT"); for (const p of pages) root.appendChild(p);
  root.insertChild = (i, c) => { root.children.splice(root.children.indexOf(c), 1); root.children.splice(i, 0, c); };

  let closed = null;
  const errors = [];
  const figma = {
    root, currentPage: pages[0],
    variables: {
      getLocalVariableCollectionsAsync: async () => collections,
      getVariableByIdAsync: async (id) => vars[id],
      setBoundVariableForPaint: (p, field, v) => { if (field !== "color" || !v) fail("setBoundVariableForPaint"); checkPaints([p], "bound paint"); const { opacity: _dropped, ...rest } = p; return { ...rest, boundVariables: { color: { type: "VARIABLE_ALIAS", id: v.id } } }; },
      createVariable: (name, col, type) => {
        if (!collections.includes(col)) fail("createVariable: pass the collection object");
        if (type !== "COLOR") fail(`createVariable type ${type}`);
        if (/[.{}]/.test(name)) fail(`createVariable: Figma rejects "${name}"`);
        const v = mkVar(name); col.variableIds.push(v.id); created.push(`${col.name}/${name}`);
        return v;
      },
    },
    loadFontAsync: async (f) => { loadedFonts.add(`${f.family}/${f.style}`); },
    createPage: () => { const p = new Node("PAGE"); root.appendChild(p); return p; },
    createFrame: () => { const n = new Node("FRAME"); figma.currentPage.appendChild(n); return n; },
    createText: () => { const n = new Node("TEXT"); figma.currentPage.appendChild(n); return n; },
    createRectangle: () => { const n = new Node("RECTANGLE"); figma.currentPage.appendChild(n); return n; },
    createEllipse: () => { const n = new Node("ELLIPSE"); figma.currentPage.appendChild(n); return n; },
    createVector: () => { const n = new Node("VECTOR"); figma.currentPage.appendChild(n); return n; },
    createComponent: () => { const n = new Node("COMPONENT"); figma.currentPage.appendChild(n); return n; },
    createNodeFromSvg: (svg) => { if (!svg.startsWith("<svg")) fail("bad svg"); const f = new Node("FRAME"); const v = new Node("VECTOR"); const black = [{ type: "SOLID", color: { r: 0, g: 0, b: 0 } }]; if (svg.includes('stroke="none"')) v._fills = black; else v._strokes = black; f.appendChild(v); figma.currentPage.appendChild(f); return f; },
    createComponentFromNode: (n) => { if (n.type !== "FRAME") fail(`createComponentFromNode on ${n.type}`); const c = new Node("COMPONENT"); c.name = n.name; c._layoutMode = n._layoutMode; c.width = n.width; c.height = n.height; c._fills = n._fills; c._strokes = n._strokes; c._radii = n._radii; const p = n.parent; for (const ch of [...n.children]) c.appendChild(ch); n.remove(); if (p) p.appendChild(c); return c; },
    combineAsVariants: (comps, parent) => { for (const c of comps) { if (c.type !== "COMPONENT") fail("combineAsVariants needs components"); if (!/^\w+=\S/.test(c.name)) fail(`variant name "${c.name}"`); } const s = new Node("COMPONENT_SET"); parent.appendChild(s); for (const c of comps) s.appendChild(c); return s; },
    setCurrentPageAsync: async (p) => { figma.currentPage = p; },
    notify: () => {},
    closePlugin: (msg) => { closed = msg ?? "ok"; },
  };

  vm.runInNewContext(code, { figma, console: { ...console, error: (...a) => errors.push(a.join(" ")) } });
  return new Promise((r) => setTimeout(r, 50)).then(() => ({ root, closed, errors, created }));
}

const problems = [];
const check = (ok, msg) => { if (!ok) problems.push(msg); };

for (const extraVars of [true, false]) {
  const { root, closed, errors, created } = await simulate({ extraVars });
  const tag = extraVars ? "[with chart vars]" : "[without chart vars]";
  const page = (name) => root.children.find((p) => p.name === name);
  const isComp = (n) => n.type === "COMPONENT" || n.type === "COMPONENT_SET";
  // Patterns sit inside a "Preview / <name>" frame, as on the docs site.
  const comps = (name) => (page(name)?.children ?? []).flatMap((n) => isComp(n) ? [n] : n.name?.startsWith("Preview / ") ? n.children.filter(isComp) : []);

  check(closed === "ok", `${tag} closePlugin: ${closed}\n  ${errors.join("\n  ")}`);
  const tints = created.filter((n) => n.includes("/tint/"));
  check(tints.length > 0 && tints.length % 2 === 0, `${tag} expected tint variables in both theme collections, got ${tints.length}`);
  created.splice(0, created.length, ...created.filter((n) => !n.includes("/tint/")));
  if (!extraVars) check(created.length === 16, `${tag} expected 8 variables added to both theme collections, got ${created.join(", ")}`);
  if (extraVars) check(created.length === 0, `${tag} added variables the file already had: ${created.join(", ")}`);

  // Nothing left behind: Figma puts every new node on the current page, so a node a builder
  // makes but never places stays there, untagged, and piles up on every run.
  const orphans = root.children.flatMap((p) => p.children.filter((n) => n.getPluginData("hyuskui-sync") !== "1" && !(p.name === "Components" && n.name === "Alert") && !(p.name === "Cover" && n.name === "Toast" && n.x === 400) && !(p.name === "Icons" && (n.name.startsWith("Icon/") || n.name === "Icons" || n.name === "icons.rs"))).map((n) => `${p.name}: ${n.type} "${n.name}"`));
  const cover = root.children.find((p) => p.name === "Cover");
  check(cover.children.filter((n) => n.name === "Toast").map((n) => n.x).join() === "400", `${tag} leftover cleanup: Cover has Toast at x = ${cover.children.filter((n) => n.name === "Toast").map((n) => n.x).join()}, want only the hand-made one at 400`);
  check(orphans.length === 0, `${tag} ${orphans.length} stray nodes left on pages:\n  ${[...new Set(orphans)].slice(0, 40).join("\n  ")}`);

  // Page order: each new page right after the previous one.
  const order = root.children.map((p) => p.name);
  const want = ["AI Elements", "Crypto Elements", "Forms", "Blocks", "Charts"];
  check(want.every((n, i) => !i || order.indexOf(n) === order.indexOf(want[i - 1]) + 1), `${tag} page order: ${order.join(", ")}`);

  // Every fill and stroke anywhere is bound to a variable.
  let paints = 0;
  for (const n of root.findAll(() => true)) for (const [k, ps] of [["fills", n._fills], ["strokes", n._strokes]]) for (const p of ps) {
    paints++;
    check(p.boundVariables?.color?.id, `${tag} ${n.type} "${n.name}" on ${n.parent?.name}: unbound ${k}`);
  }

  // One entry per registry file, with a unique name and a description linking to its source.
  const counts = {};
  for (const [name, dir] of Object.entries(PAGES)) {
    if (!checked(name)) continue;
    const files = readdirSync(join(registry, dir)).filter((f) => f.endsWith(".rs")).map((f) => f.slice(0, -3)).sort();
    const entries = comps(name);
    const sources = entries.map((e) => (e.description.match(/Source: registry\/(\S+)\.rs/) || [])[1]);
    const got = sources.map((s) => s && s.startsWith(dir + "/") ? s.slice(dir.length + 1) : `?${s}`).sort();
    check(JSON.stringify(got) === JSON.stringify(files), `${tag} ${name}: entries don't match registry/${dir}\n  missing: ${files.filter((f) => !got.includes(f)).join(", ")}\n  extra: ${got.filter((f) => !files.includes(f)).join(", ")}`);
    const names = entries.map((e) => e.name);
    check(new Set(names).size === names.length, `${tag} ${name}: duplicate names ${names.filter((n, i) => names.indexOf(n) !== i).join(", ")}`);
    counts[name] = `${entries.length}/${files.length}`;
  }

  // Theme radii on the new pages go through Radius variables, not pixel values.
  for (const name of NEW_PAGES.filter(checked)) for (const n of page(name).findAll(() => true)) {
    const bad = n._radii.filter((r) => TOKEN_RADII.has(r));
    check(!bad.length, `${tag} ${name}: ${n.type} "${n.name}" has radius ${bad[0]}px; bind a Radius variable instead`);
  }

  console.log(`${tag} closePlugin: ${closed}; ${paints} paints, all checked`);
  console.log(`${tag} pages: ${order.join(", ")}`);
  console.log(`${tag} Icons: ${comps("Icons").length} · Components: ${comps("Components").length} (incl. 1 hand-made stand-in) · ` +
    Object.entries(counts).map(([k, v]) => `${k}: ${v}`).join(" · "));
}

if (problems.length) {
  console.error(`\n${problems.length} problem(s):\n` + problems.slice(0, 40).join("\n"));
  process.exit(1);
}
console.log("ok");
