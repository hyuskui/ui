// A small layout DSL over the Figma Plugin API. Every colour is bound to a variable in the
// file's "Theme / Light" collection, so the drawings follow the same tokens as theme.rs.

const TAG = "hyuskui-sync";
const V = {}; // token name -> Variable
const FONT = "Geist";
const MONO = "Geist Mono";
const sizing = new WeakMap(); // node -> {w, h} to apply once the node has a parent

async function loadTokens() {
  const cols = await figma.variables.getLocalVariableCollectionsAsync();
  for (const name of ["Theme / Light", "Radius"]) {
    const col = cols.find((c) => c.name === name);
    if (!col) throw new Error(`Missing variable collection "${name}". Open the hyuskui design file.`);
    for (const id of col.variableIds) {
      const v = await figma.variables.getVariableByIdAsync(id);
      if (v) V[v.name] = v;
    }
  }
  for (const style of ["Regular", "Medium", "SemiBold", "Bold"]) await figma.loadFontAsync({ family: FONT, style });
  for (const style of ["Regular", "Medium"]) await figma.loadFontAsync({ family: MONO, style });
}

function paint(token, opacity) {
  const p = { type: "SOLID", color: { r: 0, g: 0, b: 0 } };
  if (opacity != null) p.opacity = opacity;
  const v = V[token];
  if (!v) throw new Error(`Unknown token "${token}"`);
  return figma.variables.setBoundVariableForPaint(p, "color", v);
}

/** Radius: a number of px, or a Radius variable name such as "radius-md". */
function setRadius(node, r) {
  if (r == null) return;
  if (typeof r === "number") { node.cornerRadius = r; return; }
  const v = V[r];
  if (!v) throw new Error(`Unknown radius "${r}"`);
  for (const k of ["topLeftRadius", "topRightRadius", "bottomLeftRadius", "bottomRightRadius"]) node.setBoundVariable(k, v);
}

function pad(node, p) {
  if (p == null) return;
  const [t, r, b, l] = typeof p === "number" ? [p, p, p, p] : p.length === 2 ? [p[0], p[1], p[0], p[1]] : p;
  node.paddingTop = t; node.paddingRight = r; node.paddingBottom = b; node.paddingLeft = l;
}

const ALIGN = { start: "MIN", center: "CENTER", end: "MAX", between: "SPACE_BETWEEN", baseline: "BASELINE" };

/** Appends `child` to `parent`, then applies the sizing it asked for (FILL needs a parent). */
function add(parent, child) {
  if (child == null || child === false) return;
  parent.appendChild(child);
  const s = sizing.get(child);
  if (!s) return;
  const auto = "layoutMode" in parent && parent.layoutMode !== "NONE";
  if (s.abs && auto) { child.layoutPositioning = "ABSOLUTE"; child.x = s.abs[0]; child.y = s.abs[1]; return; }
  if (s.w === "fill" && auto) child.layoutSizingHorizontal = "FILL";
  if (s.h === "fill" && auto) child.layoutSizingVertical = "FILL";
  if (s.grow && auto) child.layoutGrow = 1;
}

/**
 * A frame. `dir` is "V", "H" or "N" (no auto layout).
 * o: name, gap, p, fill, fillO, stroke, strokeO, sw, sides, dashed, r, w, h, align, justify, clip, opacity, wrap, abs
 */
function box(dir, o = {}, kids = []) {
  const f = figma.createFrame();
  f.name = o.name || "Frame";
  f.fills = o.fill ? [paint(o.fill, o.fillO)] : [];
  if (dir !== "N") {
    f.layoutMode = dir === "V" ? "VERTICAL" : "HORIZONTAL";
    f.itemSpacing = o.gap || 0;
    pad(f, o.p);
    f.primaryAxisAlignItems = ALIGN[o.justify || "start"];
    f.counterAxisAlignItems = ALIGN[o.align || (dir === "H" ? "center" : "start")];
    if (o.wrap) f.layoutWrap = "WRAP";
    if (o.wrap && o.rowGap != null) f.counterAxisSpacing = o.rowGap;
  }
  if (o.stroke) {
    f.strokes = [paint(o.stroke, o.strokeO)];
    f.strokeWeight = o.sw || 1;
    f.strokeAlign = "INSIDE";
    if (o.sides != null) {
      f.strokeTopWeight = o.sides.includes("t") ? o.sw || 1 : 0;
      f.strokeBottomWeight = o.sides.includes("b") ? o.sw || 1 : 0;
      f.strokeLeftWeight = o.sides.includes("l") ? o.sw || 1 : 0;
      f.strokeRightWeight = o.sides.includes("r") ? o.sw || 1 : 0;
    }
    if (o.dashed) f.dashPattern = [4, 4];
  }
  setRadius(f, o.r);
  f.clipsContent = !!o.clip;
  if (o.opacity != null) f.opacity = o.opacity;
  if (o.effects) f.effects = o.effects;
  for (const k of kids) add(f, k);
  const w = typeof o.w === "number" ? o.w : null;
  const h = typeof o.h === "number" ? o.h : null;
  if (w != null || h != null) f.resize(w ?? Math.max(f.width, 1), h ?? Math.max(f.height, 1));
  if (dir !== "N") {
    f.layoutSizingHorizontal = w != null ? "FIXED" : "HUG";
    f.layoutSizingVertical = h != null ? "FIXED" : "HUG";
  }
  sizing.set(f, { w: o.w, h: o.h, grow: o.grow, abs: o.abs });
  return f;
}
const col = (o, kids) => box("V", o, kids);
const row = (o, kids) => box("H", o, kids);

/** Text. o: s (size), wt (weight style), c (token), mono, w ("fill" or px), lh, align, under, strike, name, ls */
function text(str, o = {}) {
  const t = figma.createText();
  t.fontName = { family: o.mono ? MONO : FONT, style: o.wt || "Regular" };
  t.characters = String(str);
  t.fontSize = o.s || 14;
  t.fills = [paint(o.c || "foreground", o.o)];
  if (o.lh) t.lineHeight = { unit: "PIXELS", value: o.lh };
  if (o.ls) t.letterSpacing = { unit: "PIXELS", value: o.ls };
  if (o.align) t.textAlignHorizontal = o.align;
  if (o.under) t.textDecoration = "UNDERLINE";
  if (o.strike) t.textDecoration = "STRIKETHROUGH";
  t.name = o.name || String(str).slice(0, 40);
  if (typeof o.w === "number") { t.textAutoResize = "HEIGHT"; t.resize(o.w, t.height); }
  else if (o.w === "fill") t.textAutoResize = "HEIGHT";
  sizing.set(t, { w: o.w === "fill" ? "fill" : null, grow: o.grow });
  return t;
}

const ICON_COMPONENTS = {};
/** An instance of an Icons-page component, scaled to `size` and stroked with `token`. */
function icon(name, size = 16, token = "foreground") {
  const comp = ICON_COMPONENTS[name];
  if (!comp) throw new Error(`No icon "${name}" in registry/icons.rs`);
  const inst = comp.createInstance();
  inst.rescale(size / 24);
  for (const n of inst.findAll((n) => "strokes" in n && n.strokes.length > 0)) n.strokes = [paint(token)];
  inst.name = name;
  sizing.set(inst, {});
  return inst;
}

function rect(w, h, o = {}) {
  const r = figma.createRectangle();
  r.resize(w, h);
  r.fills = o.fill ? [paint(o.fill, o.fillO)] : [];
  if (o.stroke) { r.strokes = [paint(o.stroke)]; r.strokeWeight = o.sw || 1; }
  setRadius(r, o.r);
  r.name = o.name || "Rect";
  sizing.set(r, { w: o.fw ? "fill" : null, abs: o.abs, grow: o.grow });
  return r;
}

function dot(d, token, o = {}) {
  const e = figma.createEllipse();
  e.resize(d, d);
  e.fills = token ? [paint(token, o.o)] : [];
  if (o.stroke) { e.strokes = [paint(o.stroke)]; e.strokeWeight = o.sw || 1; }
  e.name = o.name || "Dot";
  sizing.set(e, { abs: o.abs });
  return e;
}

/** A ring arc, as for a progress ring or a spinner. `t` is 0..1 of the circle drawn. */
function arc(d, sw, token, t, o = {}) {
  const e = figma.createEllipse();
  e.resize(d, d);
  e.fills = [];
  e.strokes = [paint(token, o.o)];
  e.strokeWeight = sw;
  e.strokeCap = "ROUND";
  e.arcData = { startingAngle: -Math.PI / 2, endingAngle: -Math.PI / 2 + Math.PI * 2 * t, innerRadius: 1 };
  e.name = o.name || "Arc";
  sizing.set(e, { abs: o.abs });
  return e;
}

/** A fixed-length divider; use hr() for one that fills its row. */
function line(len, token = "border", vertical = false) {
  return rect(vertical ? 1 : len, vertical ? len : 1, { fill: token, name: "Separator" });
}
function hr(token = "border") {
  const r = rect(10, 1, { fill: token, name: "Separator" });
  sizing.set(r, { w: "fill" });
  return r;
}
const spacer = () => { const f = box("H", { name: "Spacer" }); sizing.set(f, { grow: true }); return f; };

const SHADOW_SM = [{ type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.05 }, offset: { x: 0, y: 1 }, radius: 2, spread: 0, visible: true, blendMode: "NORMAL" }];
const SHADOW_MD = [
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 4 }, radius: 6, spread: -1, visible: true, blendMode: "NORMAL" },
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 2 }, radius: 4, spread: -2, visible: true, blendMode: "NORMAL" },
];
const SHADOW_LG = [
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 10 }, radius: 15, spread: -3, visible: true, blendMode: "NORMAL" },
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 4 }, radius: 6, spread: -4, visible: true, blendMode: "NORMAL" },
];

// ---- Shared pieces, shaped like the shadcn/ui defaults the registry follows ----

const BTN = {
  default: { fill: "primary", c: "primary_foreground" },
  secondary: { fill: "secondary", c: "secondary_foreground" },
  outline: { fill: "background", c: "foreground", stroke: "border" },
  ghost: { c: "foreground" },
  destructive: { fill: "destructive", c: "destructive_foreground" },
  link: { c: "primary" },
};
const BTN_H = { xs: 24, sm: 32, default: 36, lg: 40 };
/** A button. kind: default|secondary|outline|ghost|destructive|link. Pass label null for icon-only. */
function button(label, o = {}) {
  const k = BTN[o.kind || "default"];
  const h = BTN_H[o.size || "default"];
  const iconOnly = label == null;
  const kids = [];
  if (o.icon) kids.push(icon(o.icon, 16, k.c));
  if (!iconOnly) kids.push(text(label, { s: o.size === "xs" ? 12 : 14, wt: "Medium", c: k.c, under: o.kind === "link" }));
  if (o.trail) kids.push(icon(o.trail, 16, k.c));
  return row({
    name: o.name || `Button / ${label ?? o.icon}`, gap: 8, fill: k.fill, stroke: k.stroke, r: o.r ?? "radius-md",
    p: iconOnly ? 0 : [0, o.size === "sm" ? 12 : o.size === "lg" ? 24 : o.size === "xs" ? 8 : 16], h,
    w: iconOnly ? h : o.w, justify: "center", effects: k.stroke ? SHADOW_SM : undefined, opacity: o.disabled ? 0.5 : undefined,
  }, kids);
}

function badge(label, kind = "default") {
  const k = { default: ["primary", "primary_foreground"], secondary: ["secondary", "secondary_foreground"], outline: [null, "foreground"], destructive: ["destructive", "destructive_foreground"] }[kind];
  return row({ name: `Badge / ${label}`, fill: k[0], stroke: kind === "outline" ? "border" : null, r: "radius-full", p: [2, 8], gap: 4 }, [text(label, { s: 12, wt: "Medium", c: k[1] })]);
}

/** A text field look-alike. o: w, placeholder (bool), icon, trail, h, focus */
function field(value, o = {}) {
  const kids = [];
  if (o.icon) kids.push(icon(o.icon, 16, "muted_foreground"));
  kids.push(text(value, { s: 14, c: o.placeholder ? "muted_foreground" : "foreground", grow: true }));
  if (o.trail) kids.push(o.trail);
  return row({
    name: o.name || "Input", gap: 8, p: [0, 12], h: o.h || 36, w: o.w ?? "fill", r: "radius-md",
    stroke: o.focus ? "ring" : "input", sw: 1, fill: "background", effects: SHADOW_SM,
  }, kids);
}

function avatar(initials, d = 32) {
  return row({ name: "Avatar", w: d, h: d, r: "radius-full", fill: "muted", justify: "center", clip: true }, [text(initials, { s: d <= 24 ? 10 : 12, wt: "Medium", c: "muted_foreground" })]);
}

function checkbox(checked) {
  return row({ name: "Checkbox", w: 16, h: 16, r: 4, fill: checked ? "primary" : "background", stroke: checked ? "primary" : "input", justify: "center", effects: SHADOW_SM }, checked ? [icon("CHECK", 14, "primary_foreground")] : []);
}

function switcher(on) {
  const s = box("N", { name: "Switch", w: 32, h: 18, r: "radius-full", fill: on ? "primary" : "input" });
  const k = dot(16, "background");
  s.appendChild(k); k.x = on ? 15 : 1; k.y = 1;
  return s;
}

function kbd(label) {
  return row({ name: "Kbd", fill: "muted", r: 4, p: [0, 4], h: 20, gap: 2, justify: "center" }, [text(label, { s: 12, wt: "Medium", c: "muted_foreground" })]);
}

/** A card surface. */
function surface(o, kids) {
  return col({ fill: "card", stroke: "border", r: "radius-card", effects: SHADOW_SM, ...o }, kids);
}

/** A menu panel with rows. items: strings, "-" for a separator, or {label, icon, kbd, check, sub, muted, active, destructive} */
function menu(items, o = {}) {
  const kids = items.map((it) => {
    if (it === "-") return col({ name: "Separator", p: [4, 0], w: "fill" }, [hr()]);
    const i = typeof it === "string" ? { label: it } : it;
    if (i.heading) return row({ name: "Label", p: [6, 8], w: "fill" }, [text(i.heading, { s: 14, wt: "Medium" })]);
    const c = i.destructive ? "destructive" : i.muted ? "muted_foreground" : "foreground";
    return row({ name: `Item / ${i.label}`, gap: 8, p: [6, 8], r: "radius-sm", w: "fill", fill: i.active ? "accent" : null }, [
      i.check != null ? (i.check ? icon("CHECK", 16) : box("H", { w: 16, h: 16 })) : null,
      i.icon ? icon(i.icon, 16, i.destructive ? "destructive" : "muted_foreground") : null,
      text(i.label, { s: 14, c, grow: true }),
      i.kbd ? text(i.kbd, { s: 12, c: "muted_foreground", ls: 1 }) : null,
      i.sub ? icon("CHEVRON_RIGHT", 16, "muted_foreground") : null,
    ].filter(Boolean));
  });
  return col({ name: o.name || "Menu", p: 4, w: o.w || 224, fill: "card", stroke: "border", r: "radius-md", effects: SHADOW_MD }, kids);
}

function progress(value, w = 240) {
  const track = box("N", { name: "Progress", w, h: 8, r: "radius-full", fill: "primary", fillO: 0.2, clip: true });
  const bar = rect(Math.round(w * value), 8, { fill: "primary", r: 999, name: "Indicator" });
  track.appendChild(bar);
  return track;
}

function skeletonBar(w, h, r = "radius-md") {
  return rect(w, h, { fill: "accent", r, name: "Skeleton" });
}

/** A trace row for AI elements: status icon, title, optional chevron. */
function traceRow(title, o = {}) {
  const status = o.status || "done";
  const ic = { done: ["CIRCLE_CHECK", "muted_foreground"], running: ["LOADER_CIRCLE", "foreground"], failed: ["CIRCLE_X", "destructive"], pending: ["CIRCLE_DASHED", "muted_foreground"] }[status];
  return row({ name: `Trace / ${title}`, gap: 8, w: "fill" }, [
    icon(o.icon || ic[0], 16, ic[1]),
    text(title, { s: 14, c: status === "running" ? "foreground" : "muted_foreground", wt: status === "running" ? "Medium" : "Regular", grow: true }),
    o.open != null ? icon(o.open ? "CHEVRON_DOWN" : "CHEVRON_RIGHT", 16, "muted_foreground") : null,
  ].filter(Boolean));
}

/** The person's message: a muted bubble on the right. */
function userMsg(str, w = 520) {
  return row({ name: "Message / user", w, justify: "end" }, [
    col({ fill: "secondary", r: 18, p: [10, 16] }, [text(str, { s: 14, c: "secondary_foreground" })]),
  ]);
}

/** The agent's reply: plain text with action buttons under it. */
function agentMsg(str, w = 520, actions = true) {
  return col({ name: "Message / assistant", w, gap: 8 }, [
    text(str, { s: 14, w: "fill", lh: 22 }),
    actions ? row({ gap: 2 }, ["COPY", "THUMBS_UP", "THUMBS_DOWN", "REFRESH_CCW"].map((n) => button(null, { kind: "ghost", size: "xs", icon: n }))) : null,
  ].filter(Boolean));
}

/** A dark-free code panel in mono type. */
function codePanel(lines, o = {}) {
  return col({ name: o.name || "Code", fill: "muted", r: "radius-md", p: [12, 14], gap: 2, w: o.w ?? "fill", stroke: "border" },
    lines.map((l) => text(l, { mono: true, s: 12, lh: 18, c: l.startsWith("$") ? "foreground" : "muted_foreground" })));
}

/** The prompt composer used by several AI elements. */
function composer(placeholder = "Ask the agent to change your code...", o = {}) {
  return col({ name: "Prompt Input", w: o.w || 520, fill: "background", stroke: "input", r: 16, p: 12, gap: 12, effects: SHADOW_SM }, [
    text(placeholder, { s: 14, c: o.value ? "foreground" : "muted_foreground", w: "fill" }),
    row({ w: "fill", gap: 6 }, [
      button(null, { kind: "outline", size: "sm", icon: "PAPERCLIP", r: "radius-full" }),
      ...(o.tools || []),
      spacer(),
      button(null, { size: "sm", icon: "ARROW_UP", r: "radius-full" }),
    ]),
  ]);
}
