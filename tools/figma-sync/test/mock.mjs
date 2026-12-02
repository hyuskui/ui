// Runs code.js against a stand-in for the Figma Plugin API that enforces the rules Figma throws on
// (sizing modes, enum values, font loading, sizes > 0), so mistakes show up before opening Figma.
// Usage: node tools/figma-sync/test/mock.mjs
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const here = dirname(fileURLToPath(import.meta.url));
const code = readFileSync(join(here, "../code.js"), "utf8");

let nextId = 100;
const loadedFonts = new Set();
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

class Node {
  constructor(type) {
    this.id = `1:${nextId++}`; this.type = type; this.name = type; this.parent = null; this.children = [];
    this.x = 0; this.y = 0; this.width = 100; this.height = 100; this._data = {};
    this._layoutMode = "NONE"; this._fills = []; this._strokes = []; this.layoutPositioning = "AUTO";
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
  set textAutoResize(v) { if (this.type !== "TEXT") fail("textAutoResize on non-text"); oneOf(v, ["NONE", "WIDTH_AND_HEIGHT", "HEIGHT", "TRUNCATE"], "textAutoResize"); }
  set textAlignHorizontal(v) { oneOf(v, ["LEFT", "CENTER", "RIGHT", "JUSTIFIED"], "textAlignHorizontal"); }
  set textDecoration(v) { oneOf(v, ["NONE", "UNDERLINE", "STRIKETHROUGH"], "textDecoration"); }
  set lineHeight(v) { if (typeof v !== "object") fail("lineHeight must be {unit, value}"); }
  set letterSpacing(v) { if (typeof v !== "object") fail("letterSpacing must be {unit, value}"); }
  set itemSpacing(v) { if (typeof v !== "number" || v < 0) fail(`itemSpacing ${v}`); }
  set counterAxisSpacing(v) { if (typeof v !== "number" || v < 0) fail(`counterAxisSpacing ${v}`); }
  set layoutGrow(v) { if (!this.parent || this.parent._layoutMode === "NONE") fail("layoutGrow outside auto layout"); }
  set cornerRadius(v) { if (typeof v !== "number" || v < 0) fail(`cornerRadius ${v}`); }
  set opacity(v) { if (v < 0 || v > 1) fail(`opacity ${v}`); }
  set fontName(v) { if (!loadedFonts.has(`${v.family}/${v.style}`)) fail(`font not loaded: ${v.family} ${v.style}`); this._font = v; }
  get fontName() { return this._font || { family: "Inter", style: "Regular" }; }
  set characters(v) { const f = this.fontName; if (!loadedFonts.has(`${f.family}/${f.style}`)) fail(`writing text with unloaded font ${f.family} ${f.style}`); if (typeof v !== "string") fail("characters must be a string"); this._chars = v; }
  get characters() { return this._chars; }
  set arcData(v) { if (this.type !== "ELLIPSE") fail("arcData on non-ellipse"); }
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
    if (this.type === "TEXT" || this.type === "RECTANGLE" || this.type === "ELLIPSE") fail(`appendChild on ${this.type}`);
    if (this.type === "INSTANCE") fail("appendChild into an instance");
    c.parent = this; this.children.push(c);
  }
  insertChild(i, c) { this.appendChild(c); }
  remove() { if (this.parent) this.parent.children.splice(this.parent.children.indexOf(this), 1); this.parent = null; }
  findAll(fn) { const out = []; const walk = (n) => { for (const c of n.children) { if (fn(c)) out.push(c); walk(c); } }; walk(this); return out; }
  findAllWithCriteria({ types }) { return this.findAll((n) => types.includes(n.type)); }
  setBoundVariable(k, v) { if (!v || !v.id) fail(`setBoundVariable ${k} without a variable`); }
  setPluginData(k, v) { this._data[k] = v; } getPluginData(k) { return this._data[k] || ""; }
  createInstance() { if (this.type !== "COMPONENT") fail("createInstance on non-component"); const i = new Node("INSTANCE"); i.children = this.children.map((c) => { const n = new Node(c.type); n.parent = i; n._strokes = c._strokes; n.children = []; return n; }); return i; }
  async loadAsync() {}
}

const vars = {};
const lightNames = ["background", "foreground", "card", "card_foreground", "muted", "muted_foreground", "primary", "primary_foreground", "secondary", "secondary_foreground", "accent", "accent_foreground", "destructive", "destructive_foreground", "border", "input", "ring", "chart/1", "chart/2", "chart/3", "chart/4", "chart/5"];
const radiusNames = ["radius", "radius-card", "radius-md", "radius-sm", "radius-full"];
const mkCol = (name, names) => ({ name, variableIds: names.map((n) => { const id = `VariableID:${n}`; vars[id] = { id, name: n }; return id; }) });
const collections = [mkCol("Theme / Light", lightNames), mkCol("Theme / Dark", lightNames), mkCol("Radius", radiusNames)];

const pages = ["Cover", "Foundations", "Components"].map((n) => { const p = new Node("PAGE"); p.name = n; return p; });
// The hand-made components already on the page.
const handMade = new Node("COMPONENT_SET"); handMade.name = "Alert"; handMade.y = 1498; handMade.height = 116; pages[2].appendChild(handMade);
const root = new Node("DOCUMENT"); for (const p of pages) root.appendChild(p);
root.insertChild = (i, c) => { root.children.splice(root.children.indexOf(c), 1); root.children.splice(i, 0, c); };

let closed = null;
const figma = {
  root, currentPage: pages[0],
  variables: {
    getLocalVariableCollectionsAsync: async () => collections,
    getVariableByIdAsync: async (id) => vars[id],
    setBoundVariableForPaint: (p, field, v) => { if (field !== "color" || !v) fail("setBoundVariableForPaint"); checkPaints([p], "bound paint"); return { ...p, boundVariables: { color: { id: v.id } } }; },
  },
  loadFontAsync: async (f) => { loadedFonts.add(`${f.family}/${f.style}`); },
  createPage: () => { const p = new Node("PAGE"); root.appendChild(p); return p; },
  createFrame: () => { const n = new Node("FRAME"); figma.currentPage.appendChild(n); return n; },
  createText: () => { const n = new Node("TEXT"); figma.currentPage.appendChild(n); return n; },
  createRectangle: () => { const n = new Node("RECTANGLE"); figma.currentPage.appendChild(n); return n; },
  createEllipse: () => { const n = new Node("ELLIPSE"); figma.currentPage.appendChild(n); return n; },
  createComponent: () => { const n = new Node("COMPONENT"); figma.currentPage.appendChild(n); return n; },
  createNodeFromSvg: (svg) => { if (!svg.startsWith("<svg")) fail("bad svg"); const f = new Node("FRAME"); const v = new Node("VECTOR"); v._strokes = [{ type: "SOLID", color: { r: 0, g: 0, b: 0 } }]; f.appendChild(v); figma.currentPage.appendChild(f); return f; },
  createComponentFromNode: (n) => { if (n.type !== "FRAME") fail(`createComponentFromNode on ${n.type}`); const c = new Node("COMPONENT"); c.name = n.name; c._layoutMode = n._layoutMode; c.width = n.width; c.height = n.height; const p = n.parent; for (const ch of [...n.children]) c.appendChild(ch); n.remove(); if (p) p.appendChild(c); return c; },
  combineAsVariants: (comps, parent) => { for (const c of comps) { if (c.type !== "COMPONENT") fail("combineAsVariants needs components"); if (!/^\w+=\S/.test(c.name)) fail(`variant name "${c.name}"`); } const s = new Node("COMPONENT_SET"); parent.appendChild(s); for (const c of comps) s.appendChild(c); return s; },
  setCurrentPageAsync: async (p) => { figma.currentPage = p; },
  notify: () => {},
  closePlugin: (msg) => { closed = msg ?? "ok"; },
};

vm.runInNewContext(code, { figma, console });
await new Promise((r) => setTimeout(r, 50));
const count = (name) => root.children.find((p) => p.name === name)?.children.filter((n) => n.type === "COMPONENT" || n.type === "COMPONENT_SET").length;
console.log("closePlugin:", closed);
console.log("pages:", root.children.map((p) => p.name).join(", "));
console.log(`Icons: ${count("Icons")} · Components: ${count("Components")} (incl. 1 hand-made stand-in) · AI Elements: ${count("AI Elements")} · Crypto Elements: ${count("Crypto Elements")}`);
if (closed !== "ok") process.exit(1);
