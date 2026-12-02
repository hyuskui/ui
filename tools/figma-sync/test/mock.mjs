// Runs code.js against a stand-in for the Figma Plugin API that enforces the rules Figma throws on
// (sizing modes, enum values, font loading, sizes > 0, vector path grammar), so mistakes show up
// before opening Figma. Then it checks what was drawn: every fill and stroke is bound to a
// variable, theme radii are bound to Radius variables, each registry file has one component and
// each registry/ui component one page, page names are unique, the hand-made components on the
// Components page survive untouched, palette aliases resolve, and nothing is left lying around.
// Each scenario runs the plugin twice on the same file, which must not change pages or variable
// counts. The scenarios: with the chart/market variables in the file, and without them, when the
// plugin must add them.
// Usage: node tools/figma-sync/test/mock.mjs [--only "Section"]   (--only limits the per-section component checks)
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const here = dirname(fileURLToPath(import.meta.url));
const code = readFileSync(join(here, "../code.js"), "utf8");
const registry = join(here, "../../../registry");

// Sections and the registry directory each must mirror, one component per .rs file.
const PAGES = { "AI Elements": "examples/ai", "Crypto Elements": "examples/crypto", Forms: "examples/form", Blocks: "examples/blocks", Charts: "examples/charts" };
// Pixel radii that equal a Radius variable (radius-sm, -md, radius, -xl, -full) and so must be bound.
const TOKEN_RADII = new Set([6, 8, 10, 14, 999, 9999]);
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

const LIGHT = { background: 0xffffff, foreground: 0x000000, card: 0xffffff, card_foreground: 0x000000, muted: 0xf5f5f5, muted_foreground: 0x737373,
  primary: 0x000000, primary_foreground: 0xfafafa, secondary: 0xf5f5f5, secondary_foreground: 0x171717, accent: 0xf5f5f5, accent_foreground: 0x171717,
  destructive: 0xe7000b, destructive_foreground: 0xfafafa, border: 0xe5e5e5, input: 0xe5e5e5, ring: 0xa1a1a1 };
const DARK = { background: 0x0a0a0a, foreground: 0xfafafa, card: 0x171717, card_foreground: 0xfafafa, muted: 0x262626, muted_foreground: 0xa1a1a1,
  primary: 0xe5e5e5, primary_foreground: 0x171717, secondary: 0x262626, secondary_foreground: 0xfafafa, accent: 0x404040, accent_foreground: 0xfafafa,
  destructive: 0xff6467, destructive_foreground: 0xfafafa, border: [0xffffff, 0.1], input: [0xffffff, 0.15], ring: 0x737373 };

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
      if (["TEXT", "RECTANGLE", "ELLIPSE", "VECTOR"].includes(this.type)) fail(`appendChild on ${this.type}`);
      if (this.type === "INSTANCE") fail("appendChild into an instance");
      if (this.type === "COMPONENT_SET" && c.type !== "COMPONENT") fail(`a component set holds only components, not ${c.type} "${c.name}"`);
      if (this.isPageDivider) fail("a page divider can't have children");
      if (this.type === "DOCUMENT" && c.type !== "PAGE") fail("only pages go in the document");
      if (c.parent) c.parent.children.splice(c.parent.children.indexOf(c), 1);
      c.parent = this; this.children.push(c);
    }
    set hyperlink(v) { if (this.type !== "TEXT") fail("hyperlink on non-text"); if (!v || v.type !== "URL" || !/^https:\/\//.test(v.value)) fail(`hyperlink ${JSON.stringify(v)}`); this._link = v; }
    get hyperlink() { return this._link || null; }
    insertChild(i, c) { this.appendChild(c); }
    remove() { if (this.parent) this.parent.children.splice(this.parent.children.indexOf(this), 1); this.parent = null; }
    findAll(fn) { const out = []; const walk = (n) => { for (const c of n.children) { if (fn(c)) out.push(c); walk(c); } }; walk(this); return out; }
    findAllWithCriteria({ types }) { return this.findAll((n) => types.includes(n.type)); }
    setBoundVariable(k, v) { if (!v || !v.id) fail(`setBoundVariable ${k} without a variable`); }
    setPluginData(k, v) { this._data[k] = v; } getPluginData(k) { return this._data[k] || ""; }
    createInstance() { if (this.type !== "COMPONENT") fail("createInstance on non-component"); const i = new Node("INSTANCE"); i.mainComponent = this; current().appendChild(i); i.children = this.children.map((c) => { const n = new Node(c.type); n.parent = i; n._strokes = c._strokes; n._fills = c._fills; n.children = []; return n; }); return i; }
    async loadAsync() {}
  }

  function current() { return figma.currentPage; }

  // Variables, seeded with theme.rs's values so palette aliasing has something to match.
  const vars = {};
  const hex = (h, a = 1) => ({ r: ((h >> 16) & 255) / 255, g: ((h >> 8) & 255) / 255, b: (h & 255) / 255, a });
  const EXTRA = { "chart/1": 0x8ec5ff, "chart/2": 0x2b7fff, "chart/3": 0x155dfc, "chart/4": 0x1447e6, "chart/5": 0x193cb8, "market/up": 0x059669, "market/down": 0xe11d48, send: 0x1447e6 };
  const RADII = { radius: 10, "radius-card": 14, "radius-md": 8, "radius-sm": 6, "radius-full": 9999 };
  const mkVar = (name, type, col) => {
    if (/[.{}]/.test(name)) fail(`Figma rejects the variable name "${name}"`);
    const id = `VariableID:${nextId++}`;
    const v = {
      id, name, resolvedType: type, values: {}, _scopes: ["ALL_SCOPES"], col,
      get valuesByMode() { return this.values; },
      set scopes(s) { if (!Array.isArray(s)) fail("scopes"); this._scopes = s; }, get scopes() { return this._scopes; },
      setValueForMode(mode, val) {
        if (!col.modes.some((m) => m.modeId === mode)) fail(`setValueForMode ${name}: mode ${mode} isn't in ${col.name}`);
        if (val && val.type === "VARIABLE_ALIAS") { if (!vars[val.id]) fail(`${name}: alias to a missing variable`); if (vars[val.id].resolvedType !== type) fail(`${name}: alias to a ${vars[val.id].resolvedType}`); }
        else if (type === "FLOAT") { if (typeof val !== "number" || Number.isNaN(val)) fail(`${name}: FLOAT value ${val}`); }
        else for (const k of ["r", "g", "b", "a"]) if (!(val[k] >= 0 && val[k] <= 1)) fail(`setValueForMode ${name}: ${k}`);
        this.values[mode] = val;
      },
    };
    vars[id] = v;
    return v;
  };
  const collections = [];
  const mkCol = (name) => { const c = { name, id: `VariableCollectionId:${nextId++}`, modes: [{ modeId: `${name}:0`, name: "Mode 1" }], variableIds: [] }; collections.push(c); return c; };
  const seed = (col, values, type) => {
    for (const [n, val] of Object.entries(values)) {
      const v = mkVar(n, type, col); col.variableIds.push(v.id);
      v.setValueForMode(col.modes[0].modeId, type === "FLOAT" ? val : Array.isArray(val) ? hex(val[0], val[1]) : hex(val));
    }
  };
  seed(mkCol("Theme / Light"), extraVars ? { ...LIGHT, ...EXTRA } : LIGHT, "COLOR");
  seed(mkCol("Theme / Dark"), extraVars ? { ...DARK, ...EXTRA } : DARK, "COLOR");
  seed(mkCol("Radius"), RADII, "FLOAT");
  const created = [];

  const page = (name) => { const p = new Node("PAGE"); p.name = name; return p; };
  const pages = ["Cover", "Foundations", "Components"].map(page);
  const boundFill = (name) => [{ type: "SOLID", color: { r: 0, g: 0, b: 0 }, boundVariables: { color: { type: "VARIABLE_ALIAS", id: collections[0].variableIds[0] } } }];
  // The hand-made components. Alert is an empty set (a master the plugin can't show cells for),
  // Button has two properties, the rest one.
  const handMade = [];
  const handSet = (name, variants, y) => {
    const s = new Node("COMPONENT_SET"); s.name = name; s.y = y; s.height = 116;
    for (const vn of variants) { const c = new Node("COMPONENT"); c.name = vn; const r = new Node("RECTANGLE"); r._fills = boundFill(); c.appendChild(r); s.appendChild(c); }
    pages[2].appendChild(s); handMade.push(s);
  };
  handSet("Alert", [], 1498);
  handSet("Button", ["Variant=Default, Size=sm", "Variant=Default, Size=lg", "Variant=Outline, Size=sm", "Variant=Outline, Size=lg"], 0);
  ["Badge", "Input", "Checkbox", "Switch", "Avatar", "Card"].forEach((n, i) => handSet(n, ["State=Default", "State=Disabled"], 200 + i * 200));
  // A hand-made title next to them, and an old run's generated component below them.
  const title = new Node("TEXT"); title.name = "Buttons"; title._fills = boundFill(); pages[2].appendChild(title); handMade.push(title);
  const oldGen = new Node("COMPONENT"); oldGen.name = "Accordion"; oldGen.setPluginData("hyuskui-sync", "1"); oldGen.y = 3000; pages[2].appendChild(oldGen);
  // A leftover from an older run at 0,0, and a hand-made frame with the same name elsewhere.
  const stray = new Node("FRAME"); stray.name = "Toast"; stray.x = 0; stray.y = 0; pages[0].appendChild(stray);
  const kept = new Node("FRAME"); kept.name = "Toast"; kept.x = 400; kept.y = 80; pages[0].appendChild(kept);
  // An older run's AI Elements page, with a half-built entry left on it.
  const oldAi = page("AI Elements"); const junk = new Node("FRAME"); junk.name = "Half-built"; oldAi.appendChild(junk);
  // Pages an older run generated that the plan no longer has: one holds only the plugin's nodes and
  // must go; the other has a hand-made node on it and must stay, untouched.
  const gone = page("Gone"); gone.setPluginData("hyuskui-sync", "page");
  const goneKid = new Node("FRAME"); goneKid.setPluginData("hyuskui-sync", "1"); gone.appendChild(goneKid);
  const keptPage = page("Kept"); keptPage.setPluginData("hyuskui-sync", "page");
  const handOnKept = new Node("FRAME"); handOnKept.name = "My sketch"; keptPage.appendChild(handOnKept);
  const root = new Node("DOCUMENT"); for (const p of [...pages, oldAi, gone, keptPage]) root.appendChild(p);
  // Figma's insertChild: takes the page out, then puts it at the index.
  root.insertChild = (i, c) => { if (c.parent === root) root.children.splice(root.children.indexOf(c), 1); c.parent = root; root.children.splice(i, 0, c); };

  let closed = null, notice = "";
  const errors = [];
  const figma = {
    root, currentPage: pages[0],
    variables: {
      getLocalVariableCollectionsAsync: async () => [...collections],
      getVariableByIdAsync: async (id) => vars[id],
      setBoundVariableForPaint: (p, field, v) => { if (field !== "color" || !v) fail("setBoundVariableForPaint"); checkPaints([p], "bound paint"); const { opacity: _dropped, ...rest } = p; return { ...rest, boundVariables: { color: { type: "VARIABLE_ALIAS", id: v.id } } }; },
      createVariableCollection: (name) => { if (collections.some((c) => c.name === name)) fail(`collection "${name}" already exists`); return mkCol(name); },
      createVariableAlias: (v) => { if (!v || !vars[v.id]) fail("createVariableAlias"); return { type: "VARIABLE_ALIAS", id: v.id }; },
      createVariable: (name, col, type) => {
        if (!collections.includes(col)) fail("createVariable: pass the collection object");
        if (!["COLOR", "FLOAT"].includes(type)) fail(`createVariable type ${type}`);
        if (col.variableIds.some((id) => vars[id].name === name)) fail(`createVariable: "${name}" already exists in ${col.name}`);
        const v = mkVar(name, type, col); col.variableIds.push(v.id); created.push(`${col.name}/${name}`);
        return v;
      },
    },
    loadFontAsync: async (f) => { loadedFonts.add(`${f.family}/${f.style}`); },
    createPage: () => { const p = new Node("PAGE"); root.appendChild(p); return p; },
    createPageDivider: (name = "---") => { if (!/^([*]+|[–]+|[—]+|[ ]+|-+)$/.test(name)) fail(`divider name "${name}"`); const p = new Node("PAGE"); p.name = name; p.isPageDivider = true; root.appendChild(p); return p; },
    createFrame: () => { const n = new Node("FRAME"); figma.currentPage.appendChild(n); return n; },
    createText: () => { const n = new Node("TEXT"); figma.currentPage.appendChild(n); return n; },
    createRectangle: () => { const n = new Node("RECTANGLE"); figma.currentPage.appendChild(n); return n; },
    createEllipse: () => { const n = new Node("ELLIPSE"); figma.currentPage.appendChild(n); return n; },
    createVector: () => { const n = new Node("VECTOR"); figma.currentPage.appendChild(n); return n; },
    createComponent: () => { const n = new Node("COMPONENT"); figma.currentPage.appendChild(n); return n; },
    createNodeFromSvg: (svg) => { if (!svg.startsWith("<svg")) fail("bad svg"); const f = new Node("FRAME"); const v = new Node("VECTOR"); const black = [{ type: "SOLID", color: { r: 0, g: 0, b: 0 } }]; if (svg.includes('stroke="none"')) v._fills = black; else v._strokes = black; f.appendChild(v); figma.currentPage.appendChild(f); return f; },
    createComponentFromNode: (n) => { if (n.type !== "FRAME") fail(`createComponentFromNode on ${n.type}`); const c = new Node("COMPONENT"); c.name = n.name; c._layoutMode = n._layoutMode; c.width = n.width; c.height = n.height; c._fills = n._fills; c._strokes = n._strokes; c._radii = n._radii; const p = n.parent; for (const ch of [...n.children]) c.appendChild(ch); n.remove(); if (p) p.appendChild(c); return c; },
    combineAsVariants: (comps, parent) => { for (const c of comps) { if (c.type !== "COMPONENT") fail("combineAsVariants needs components"); if (!/^\w+=\S/.test(c.name)) fail(`variant name "${c.name}"`); } const s = new Node("COMPONENT_SET"); parent.appendChild(s); for (const c of comps) s.appendChild(c); return s; },
    setCurrentPageAsync: async (p) => { if (p.isPageDivider) fail("can't open a divider"); figma.currentPage = p; },
    notify: (m) => { notice = m; },
    closePlugin: (msg) => { closed = msg ?? "ok"; },
  };
  // Removing the open page throws in Figma.
  const nodeRemove = Node.prototype.remove;
  Node.prototype.remove = function () { if (this === figma.currentPage) fail("removed the current page"); nodeRemove.call(this); };

  const run = async (command = "") => {
    figma.command = command;
    closed = null; notice = ""; errors.length = 0; created.length = 0;
    vm.runInNewContext(code, { figma, console: { ...console, error: (...a) => errors.push(a.join(" ")) } });
    for (let i = 0; i < 200 && closed === null; i++) await new Promise((r) => setTimeout(r, 10));
    return { closed, notice, errors: [...errors], created: [...created] };
  };
  return { root, run, collections, vars, handMade, handOnKept };
}

const problems = [];
const check = (ok, msg) => { if (!ok) problems.push(msg); };
const T = "hyuskui-sync";
const isComp = (n) => n.type === "COMPONENT" || n.type === "COMPONENT_SET";
const uiFiles = readdirSync(join(registry, "ui")).filter((f) => f.endsWith(".rs") && f !== "onchain.rs").map((f) => f.slice(0, -3));
const HANDMADE = ["alert", "avatar", "badge", "button", "card", "checkbox", "input", "switch"];

for (const extraVars of [true, false]) {
  const world = simulate({ extraVars });
  const { root, collections, vars } = world;
  const tag = extraVars ? "[with chart vars]" : "[without chart vars]";
  const handIds = world.handMade.map((n) => n.id);
  const first = await world.run();
  const snapshot = () => ({ pages: root.children.map((p) => p.name).join("|"), vars: collections.map((c) => `${c.name}:${c.variableIds.length}`).join("|") });
  const after1 = snapshot();
  const second = await world.run();
  const after2 = snapshot();

  for (const [i, r] of [first, second].entries()) {
    check(r.closed === "ok", `${tag} run ${i + 1} closePlugin: ${r.closed}\n  ${r.errors.join("\n  ")}`);
    const themeAdds = r.created.filter((n) => n.startsWith("Theme /") && !n.includes("/tint/"));
    const want = i === 0 && !extraVars ? 16 : 0;
    check(themeAdds.length === want, `${tag} run ${i + 1}: expected ${want} chart/market variables added, got ${themeAdds.join(", ")}`);
  }
  check(first.created.some((n) => n.includes("/tint/")), `${tag} expected tint variables`);
  // Stale generated pages: removed when all theirs, kept (and reported) with hand-made work on them.
  check(!root.children.some((p) => p.name === "Gone"), `${tag} stale page "Gone" (only plugin nodes) wasn't removed`);
  const keptPage = root.children.find((p) => p.name === "Kept");
  check(keptPage && keptPage.children.includes(world.handOnKept), `${tag} stale page "Kept" or its hand-made node was removed`);
  check(first.notice.includes("Kept") && second.notice.includes("Kept"), `${tag} notification doesn't name the kept page: ${first.notice}`);
  check(/pages drawn in \d+ s/.test(first.notice), `${tag} notification lacks the run time: ${first.notice}`);
  check(!first.notice.includes("no hand-made master"), `${tag} masters not found: ${first.notice}`);
  check(second.created.length === 0, `${tag} second run created variables again: ${second.created.slice(0, 10).join(", ")}`);
  check(after1.pages === after2.pages, `${tag} pages changed on the second run:\n  ${after1.pages}\n  ${after2.pages}`);
  check(after1.vars === after2.vars, `${tag} variable counts changed on the second run: ${after1.vars} -> ${after2.vars}`);

  // Variables: collections, names, aliases.
  const colNamed = (n) => collections.find((c) => c.name === n);
  for (const n of ["Palette", "Spacing", "Radius", "Typography"]) check(colNamed(n) && colNamed(n).modes.length === 1, `${tag} collection ${n} missing or not single-mode`);
  for (const v of Object.values(vars)) check(!v.name.includes("."), `${tag} variable "${v.name}" has a dot`);
  const palette = colNamed("Palette");
  check(palette.variableIds.length === 26 * 11 + 2, `${tag} Palette has ${palette.variableIds.length} variables`);
  const rgbHex = (c) => [c.r, c.g, c.b].map((x) => Math.round(x * 255).toString(16).padStart(2, "0")).join("");
  let aliases = 0;
  for (const [cname, src] of [["Theme / Light", LIGHT_HEX()], ["Theme / Dark", DARK_HEX()]]) {
    const c = colNamed(cname);
    for (const id of c.variableIds) {
      const v = vars[id];
      const val = v.values[c.modes[0].modeId];
      if (val && val.type === "VARIABLE_ALIAS") {
        aliases++;
        const target = vars[val.id];
        check(target && palette.variableIds.includes(target.id), `${tag} ${cname}/${v.name} aliases outside Palette`);
        const tv = target.values[palette.modes[0].modeId];
        if (src[v.name] != null) check(rgbHex(tv) === src[v.name].toString(16).padStart(6, "0"), `${tag} ${cname}/${v.name} alias resolves to #${rgbHex(tv)}, want #${src[v.name].toString(16)}`);
      }
      // Tints copy the colour their token resolves to.
      const m = v.name.match(/^tint\/(.+)\/[\d_]+$/);
      if (m) {
        const base = c.variableIds.map((x) => vars[x]).find((x) => x.name === m[1]);
        let bv = base.values[c.modes[0].modeId];
        if (bv.type === "VARIABLE_ALIAS") bv = vars[bv.id].values[palette.modes[0].modeId];
        check(rgbHex(val) === rgbHex(bv), `${tag} ${cname}/${v.name} is #${rgbHex(val)}, its token is #${rgbHex(bv)}`);
      }
    }
    const raw = c.variableIds.map((x) => vars[x]).filter((v) => ["border", "input"].includes(v.name) && v.values[c.modes[0].modeId].type === "VARIABLE_ALIAS");
    if (cname === "Theme / Dark") check(!raw.length, `${tag} translucent dark border/input were aliased`);
  }
  check(aliases >= 30, `${tag} only ${aliases} theme colours alias the palette`);
  const radius = colNamed("Radius").variableIds.map((id) => vars[id].name);
  check(radius.includes("radius-card") && !radius.includes("radius-xl") && radius.includes("radius-2xl"), `${tag} Radius: ${radius.join(", ")} (radius-card is 14px, so no radius-xl)`);

  // Pages.
  const names = root.children.map((p) => p.name);
  check(new Set(names).size === names.length, `${tag} duplicate page names: ${names.filter((n, i) => names.indexOf(n) !== i).join(", ")}`);
  check(names.slice(0, 6).join("|") === ["Cover", "About the library", "Foundations", "Icons", "———", "Components"].join("|"), `${tag} page order: ${names.slice(0, 8).join(", ")}`);
  for (const d of ["———", "————", "—————", "——————", "———————", "————————"]) check(root.children.find((p) => p.name === d)?.isPageDivider, `${tag} divider ${d} missing`);
  const docs = (p) => p.children.filter((n) => n.name.startsWith("Docs / ") && n.getPluginData(T) === "1");
  const byKey = {};
  for (const p of root.children) for (const d of docs(p)) { const k = d.getPluginData("key"); if (k) (byKey[k] = byKey[k] || []).push(p.name); }
  for (const f of uiFiles) check(byKey[`ui/${f}`]?.length === 1, `${tag} registry/ui/${f}.rs: ${byKey[`ui/${f}`]?.length ?? 0} pages`);
  const uiPages = root.children.filter((p) => docs(p).some((d) => d.getPluginData("key").startsWith("ui/"))).map((p) => p.name);
  check(JSON.stringify(uiPages) === JSON.stringify([...uiPages].sort((a, b) => a.localeCompare(b))), `${tag} component pages aren't alphabetical`);
  check(names.indexOf(uiPages[0]) === names.indexOf("Components") + 1, `${tag} component pages don't follow Components`);
  for (const p of root.children) for (const d of docs(p)) {
    const links = d.findAll((n) => n.type === "TEXT" && n.hyperlink);
    check(links.some((t) => t.hyperlink.value.startsWith("https://ui.hyuskui.com")), `${tag} ${p.name}: no link to ui.hyuskui.com`);
    const k = d.getPluginData("key");
    if (k.startsWith("ui/")) {
      const f = k.slice(3);
      check(links[0].hyperlink.value === `https://ui.hyuskui.com/docs/components/${f.replaceAll("_", "-")}`, `${tag} ${p.name}: link ${links[0].hyperlink.value}`);
      let want = 0;
      try { want = readdirSync(join(registry, "examples", f)).filter((x) => x.endsWith(".rs")).length; } catch { want = null; }
      const got = d.children.filter((n) => n.name.startsWith("Example / ")).length;
      if (want != null) check(got === want, `${tag} ${p.name}: ${got} examples, registry/examples/${f} has ${want}`);
      check(d.children.filter((n) => n.type === "FRAME" && n.name === "Variants").length === (HANDMADE.includes(f) && f === "alert" ? 0 : 1), `${tag} ${p.name}: variant grid`);
    }
  }

  // Hand-made components: same nodes, still on Components, shown by instances on their pages.
  const comps = root.children.find((p) => p.name === "Components");
  check(JSON.stringify(comps.children.map((n) => n.id)) === JSON.stringify(handIds), `${tag} Components page should hold exactly the hand-made nodes, got ${comps.children.map((n) => `${n.type} "${n.name}"`).join(", ")}`);
  for (const f of HANDMADE.filter((f) => f !== "alert")) {
    const p = root.children.find((x) => docs(x).some((d) => d.getPluginData("key") === `ui/${f}`));
    const inst = p.findAll((n) => n.type === "INSTANCE" && n.mainComponent && handIds.includes(n.mainComponent.parent?.id));
    check(inst.length > 0, `${tag} ${p.name}: no instances of the hand-made master`);
    check(!p.findAll(isComp).length, `${tag} ${p.name}: redrew a hand-made component`);
  }
  const button = root.children.find((x) => x.name === "Button");
  check(button.findAll((n) => n.name.startsWith("Column / ")).length === 2, `${tag} Button: expected Size columns in its variant grid`);

  // Nothing left behind: Figma puts every new node on the current page, so a node a builder
  // makes but never places stays there, untagged, and piles up on every run.
  const orphans = root.children.flatMap((p) => p.children.filter((n) => n.getPluginData(T) !== "1" && !(p.name === "Components" && handIds.includes(n.id)) && !(p.name === "Cover" && n.name === "Toast" && n.x === 400) && !(p.name === "Icons" && n.name.startsWith("Icon/")) && !(p.name === "Kept" && n === world.handOnKept)).map((n) => `${p.name}: ${n.type} "${n.name}"`));
  const cover = root.children.find((p) => p.name === "Cover");
  check(cover.children.filter((n) => n.name === "Toast").map((n) => n.x).join() === "400", `${tag} leftover cleanup: Cover has Toast at x = ${cover.children.filter((n) => n.name === "Toast").map((n) => n.x).join()}, want only the hand-made one at 400`);
  check(orphans.length === 0, `${tag} ${orphans.length} stray nodes left on pages:\n  ${[...new Set(orphans)].slice(0, 40).join("\n  ")}`);

  // Every fill and stroke anywhere is bound to a variable.
  let paints = 0;
  for (const n of root.findAll(() => true)) for (const [k, ps] of [["fills", n._fills], ["strokes", n._strokes]]) for (const p of ps) {
    paints++;
    check(p.boundVariables?.color?.id, `${tag} ${n.type} "${n.name}" on ${n.parent?.name}: unbound ${k}`);
  }

  // One component per registry file in each folder, named uniquely, with a description linking to its source.
  const counts = {};
  const all = root.findAll((n) => isComp(n) && n.parent?.type !== "COMPONENT_SET" && !n.name.startsWith("Icon/") && !handIds.includes(n.id));
  for (const [name, dir] of Object.entries({ Components: "ui", ...PAGES })) {
    if (!checked(name)) continue;
    let files = readdirSync(join(registry, dir)).filter((f) => f.endsWith(".rs")).map((f) => f.slice(0, -3)).sort();
    if (dir === "ui") files = files.filter((f) => f !== "onchain" && !HANDMADE.includes(f));
    const entries = all.filter((e) => (e.description.match(/Source: registry\/(\S+)\.rs/) || [])[1]?.startsWith(dir + "/"));
    const got = entries.map((e) => e.description.match(/Source: registry\/(\S+)\.rs/)[1].slice(dir.length + 1)).sort();
    check(JSON.stringify(got) === JSON.stringify(files), `${tag} ${name}: components don't match registry/${dir}\n  missing: ${files.filter((f) => !got.includes(f)).join(", ")}\n  extra: ${got.filter((f) => !files.includes(f)).join(", ")}`);
    const ns = entries.map((e) => e.name);
    check(new Set(ns).size === ns.length, `${tag} ${name}: duplicate names ${ns.filter((n, i) => ns.indexOf(n) !== i).join(", ")}`);
    counts[name] = `${entries.length}/${files.length}`;
  }

  // Theme radii on the newer sections go through Radius variables, not pixel values.
  for (const n of all.filter((e) => /registry\/examples\/(crypto|form|blocks|charts)\//.test(e.description)).flatMap((e) => [e, ...e.findAll(() => true)])) {
    const bad = n._radii.filter((r) => TOKEN_RADII.has(r));
    check(!bad.length, `${tag} ${n.type} "${n.name}" has radius ${bad[0]}px; bind a Radius variable instead`);
  }

  // Base color: Stone rewrites both themes (aliasing Palette shades) and their tints, a sync keeps
  // it, and Neutral brings back theme.rs's own values.
  {
    const themeVar = (cname, n) => { const c = colNamed(cname); return vars[c.variableIds.find((id) => vars[id].name === n)]; };
    const color = (v, depth = 0) => {
      const val = v.values[v.col.modes[0].modeId];
      return val && val.type === "VARIABLE_ALIAS" ? (depth > 8 ? null : color(vars[val.id], depth + 1)) : val;
    };
    const close = (c, hex, a = 1) => c && Math.abs((c.a ?? 1) - a) < 1e-3 &&
      [[c.r, hex >> 16], [c.g, (hex >> 8) & 255], [c.b, hex & 255]].every(([x, want]) => Math.abs(x * 255 - want) <= 1.01);
    const aliasName = (v) => { const val = v.values[v.col.modes[0].modeId]; return val && val.type === "VARIABLE_ALIAS" ? vars[val.id].name : null; };
    const tintsFollow = (cname) => {
      const c = colNamed(cname);
      for (const id of c.variableIds) {
        const m = vars[id].name.match(/^tint\/(.+)\/(\d+(?:_\d+)?)$/);
        if (!m) continue;
        const src = color(themeVar(cname, m[1])), t = color(vars[id]);
        const a = (src.a ?? 1) * Number(m[2].replace("_", ".")) / 100;
        if (["r", "g", "b"].some((k) => Math.abs(src[k] - t[k]) > 1e-6) || Math.abs(t.a - a) > 1e-6) return vars[id].name;
      }
      return null;
    };
    const stone = await world.run("base:stone");
    check(stone.closed.startsWith("Base color: Stone."), `${tag} base:stone closePlugin: ${stone.closed}\n  ${stone.errors.join("\n  ")}`);
    check(stone.created.length === 0, `${tag} base:stone created variables: ${stone.created.join(", ")}`);
    check(root.getPluginData("hyuskui-base") === "stone", `${tag} base:stone didn't record the base`);
    // shadcn's stone: foreground stone-950, muted-foreground stone-500, border stone-200; dark background stone-950.
    for (const [cname, n, hex, pal] of [["Theme / Light", "foreground", 0x0c0a09, "stone/950"], ["Theme / Light", "muted_foreground", 0x79716b, "stone/500"],
      ["Theme / Light", "border", 0xe7e5e4, "stone/200"], ["Theme / Dark", "background", 0x0c0a09, "stone/950"]]) {
      const v = themeVar(cname, n);
      check(close(color(v), hex), `${tag} Stone ${cname} ${n} is ${JSON.stringify(color(v))}, want #${hex.toString(16)}`);
      check(aliasName(v) === pal, `${tag} Stone ${cname} ${n} aliases ${aliasName(v)}, want ${pal}`);
    }
    for (const c of ["Theme / Light", "Theme / Dark"]) { const bad = tintsFollow(c); check(!bad, `${tag} Stone: ${c} ${bad} doesn't follow its token`); }
    const resync = await world.run();
    check(resync.closed === "ok", `${tag} sync after Stone: ${resync.closed}`);
    check(close(color(themeVar("Theme / Light", "foreground")), 0x0c0a09), `${tag} sync after Stone reset foreground`);
    const neutral = await world.run("base:neutral");
    check(neutral.closed.startsWith("Base color: Neutral."), `${tag} base:neutral closePlugin: ${neutral.closed}`);
    for (const [cname, src] of [["Theme / Light", LIGHT], ["Theme / Dark", DARK]])
      for (const [n, val] of Object.entries(src)) {
        const [hex, a] = Array.isArray(val) ? val : [val, 1];
        check(close(color(themeVar(cname, n)), hex, a), `${tag} Neutral ${cname} ${n} is ${JSON.stringify(color(themeVar(cname, n)))}, want #${hex.toString(16)}/${a}`);
      }
    for (const c of ["Theme / Light", "Theme / Dark"]) { const bad = tintsFollow(c); check(!bad, `${tag} Neutral: ${c} ${bad} doesn't follow its token`); }
    const bogus = await world.run("base:nope");
    check(bogus.closed.includes("Unknown base color"), `${tag} base:nope closePlugin: ${bogus.closed}`);
  }

  console.log(`${tag} runs: ${first.closed}, ${second.closed}; ${paints} paints, all checked; ${aliases} theme aliases; ${names.length} pages`);
  console.log(`${tag} variables: ${after2.vars}`);
  console.log(`${tag} pages: ${names.join(", ")}`);
  console.log(`${tag} components: ` + Object.entries(counts).map(([k, v]) => `${k}: ${v}`).join(" · "));
}

function LIGHT_HEX() { return { background: 0xffffff, foreground: 0x000000, muted: 0xf5f5f5, muted_foreground: 0x737373, primary: 0x000000, destructive: 0xe7000b, border: 0xe5e5e5, ring: 0xa1a1a1, "chart/1": 0x8ec5ff, send: 0x1447e6 }; }
function DARK_HEX() { return { background: 0x0a0a0a, foreground: 0xfafafa, card: 0x171717, accent: 0x404040, destructive: 0xff6467, ring: 0x737373 }; }

if (problems.length) {
  console.error(`\n${problems.length} problem(s):\n` + problems.slice(0, 40).join("\n"));
  process.exit(1);
}
console.log("ok");
