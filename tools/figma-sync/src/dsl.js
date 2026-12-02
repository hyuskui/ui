// A small layout DSL over the Figma Plugin API. Every colour is bound to a variable in the
// file's "Theme / Light" collection, so the drawings follow the same tokens as theme.rs.

const TAG = "hyuskui-sync";
const V = {}; // token name -> Variable
const FONT = "Geist";
const MONO = "Geist Mono";
const sizing = new WeakMap(); // node -> {w, h} to apply once the node has a parent

// Each theme collection with its variables by name, for tint().
const THEMES = [];

async function loadTokens() {
  const cols = [...(await figma.variables.getLocalVariableCollectionsAsync())];
  const byHex = await ensurePalette(cols);
  await ensureScales(cols);
  for (const name of ["Theme / Light", "Theme / Dark"]) {
    const col = cols.find((c) => c.name === name);
    if (!col) continue;
    const vars = {};
    for (const id of col.variableIds) {
      const v = await figma.variables.getVariableByIdAsync(id);
      if (v) { vars[v.name] = v; VAR_BY_ID[v.id] = v; }
    }
    THEMES.push({ col, vars });
  }
  for (const name of ["Theme / Light", "Radius"]) {
    const col = cols.find((c) => c.name === name);
    if (!col) throw new Error(`Missing variable collection "${name}". Open the hyuskui design file.`);
    for (const id of col.variableIds) {
      const v = await figma.variables.getVariableByIdAsync(id);
      if (v) V[v.name] = v;
    }
  }
  await ensureTokens(cols);
  aliasThemes(byHex);
  for (const style of ["Regular", "Medium", "SemiBold", "Bold"]) await figma.loadFontAsync({ family: FONT, style });
  for (const style of ["Regular", "Medium"]) await figma.loadFontAsync({ family: MONO, style });
}

// Colours the registry draws with that theme.rs doesn't define, so the file may lack them. Values
// come from registry/ui/chart.rs: chart_colors() (Tailwind blue-300 to 800, the same in both
// modes) and market_up() / market_down() (spectrum-ui's green and red). [light, dark]
const EXTRA_TOKENS = {
  "chart/1": [0x8ec5ff, 0x8ec5ff], "chart/2": [0x2b7fff, 0x2b7fff], "chart/3": [0x155dfc, 0x155dfc],
  "chart/4": [0x1447e6, 0x1447e6], "chart/5": [0x193cb8, 0x193cb8],
  "market/up": [0x059669, 0x34d399], "market/down": [0xe11d48, 0xfb7185],
  // The AI composer's send button (chat.rs). Its own name, because a file's chart/4 may differ.
  send: [0x1447e6, 0x1447e6],
  // The "Pending Setup" dot on /create's preview (examples/create/dashboard.rs): a fixed amber,
  // hsla(38°, 92%, 50%), the one colour it doesn't take from the theme.
  pending: [0xf59e0b, 0xf59e0b],
  // The iOS set's system colors (registry/ios/kit.rs `system`), with UIKit's dark variants.
  "ios/blue": [0x007aff, 0x0a84ff], "ios/green": [0x34c759, 0x30d158], "ios/red": [0xff3b30, 0xff453a],
  "ios/orange": [0xff9500, 0xff9f0a], "ios/indigo": [0x5856d6, 0x5e5ce6], "ios/purple": [0xaf52de, 0xbf5af2],
  "ios/gray": [0x8e8e93, 0x8e8e93], "ios/white": [0xffffff, 0xffffff], "ios/black": [0x000000, 0x000000],
  // The phone mockups' bezel.
  "ios/bezel": [0x1c1c1e, 0x1c1c1e],
};
const CREATED_TOKENS = [];

/** Adds the EXTRA_TOKENS the theme collections lack, so every colour stays bound to a variable. */
async function ensureTokens(cols) {
  const rgb = (hex) => ({ r: ((hex >> 16) & 255) / 255, g: ((hex >> 8) & 255) / 255, b: (hex & 255) / 255, a: 1 });
  for (const [name, [light, dark]] of Object.entries(EXTRA_TOKENS)) {
    if (V[name]) continue;
    for (const [colName, hex] of [["Theme / Light", light], ["Theme / Dark", dark]]) {
      const col = cols.find((c) => c.name === colName);
      if (!col) continue;
      const ids = await Promise.all(col.variableIds.map((id) => figma.variables.getVariableByIdAsync(id)));
      const v = ids.find((x) => x && x.name === name) || figma.variables.createVariable(name, col, "COLOR");
      for (const m of col.modes) v.setValueForMode(m.modeId, rgb(hex));
      if (colName === "Theme / Light") V[name] = v;
    }
    CREATED_TOKENS.push(name);
    for (const t of THEMES) {
      const v = (await Promise.all(t.col.variableIds.map((id) => figma.variables.getVariableByIdAsync(id)))).find((x) => x && x.name === name);
      if (v) t.vars[name] = v;
    }
  }
}

const TINTS = [];
/**
 * A variable for `token` at `opacity`, e.g. tint/primary/5, in every theme collection. Figma ignores
 * a paint's own opacity once its colour is bound to a variable, so a 5% tint has to carry its
 * alpha in the variable's value. Each mode copies the token's colour in that mode.
 */
function tint(token, opacity) {
  // Figma rejects "." in variable names, so 4.5% is tint/<token>/4_5.
  const name = `tint/${token}/${String(+(opacity * 100).toFixed(1)).replace(".", "_")}`;
  if (V[name]) return name;
  for (const t of THEMES) {
    const src = t.vars[token];
    if (!src) continue;
    const v = t.vars[name] || figma.variables.createVariable(name, t.col, "COLOR");
    for (const m of t.col.modes) {
      // The token may alias a Palette colour; copy the colour it resolves to.
      const base = resolveColor(src, m.modeId) || { r: 0, g: 0, b: 0, a: 1 };
      v.setValueForMode(m.modeId, { r: base.r, g: base.g, b: base.b, a: (base.a ?? 1) * opacity });
    }
    t.vars[name] = v;
    if (t.col.name === "Theme / Light") V[name] = v;
  }
  if (!V[name]) throw new Error(`Unknown token "${token}"`);
  TINTS.push(name);
  return name;
}

function paint(token, opacity) {
  if (opacity != null && opacity < 1) token = tint(token, opacity);
  const v = V[token];
  if (!v) throw new Error(`Unknown token "${token}"`);
  return figma.variables.setBoundVariableForPaint({ type: "SOLID", color: { r: 0, g: 0, b: 0 } }, "color", v);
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
  for (const n of inst.findAll((n) => n.type !== "INSTANCE" && "fills" in n && n.fills.length > 0)) n.fills = [paint(token)];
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
  const bar = rect(Math.max(Math.round(w * value), 1), 8, { fill: "primary", r: "radius-full", name: "Indicator" });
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

// ---- Vectors and charts, shaped like registry/ui/chart.rs ----

const num = (n) => String(Math.round(n * 100) / 100);

/**
 * A vector from path commands, [["M", x, y], ["L", x, y], ["C", x1, y1, x2, y2, x, y], ["Z"]], in the
 * parent's coordinates. The path is shifted to start at 0,0 and the node placed at its bounds, so
 * it lands in the same spot however Figma normalizes vector paths. Append it to a box("N") frame.
 * o: fill, fillO, stroke, strokeO, sw, dash, name
 */
function shape(cmds, o = {}) {
  const xs = [], ys = [];
  for (const c of cmds) for (let i = 1; i < c.length; i += 2) { xs.push(c[i]); ys.push(c[i + 1]); }
  const x0 = Math.min(...xs), y0 = Math.min(...ys);
  const d = cmds.map((c) => [c[0], ...c.slice(1).map((v, i) => num(v - (i % 2 ? y0 : x0)))].join(" ")).join(" ");
  const v = figma.createVector();
  v.vectorPaths = [{ windingRule: o.fill ? "NONZERO" : "NONE", data: d }];
  v.fills = o.fill ? [paint(o.fill, o.fillO)] : [];
  v.strokes = o.stroke ? [paint(o.stroke, o.strokeO)] : [];
  if (o.stroke) { v.strokeWeight = o.sw || 2; v.strokeJoin = "ROUND"; v.strokeCap = "ROUND"; }
  if (o.dash) v.dashPattern = o.dash;
  v.name = o.name || "Path";
  v.x = x0; v.y = y0;
  sizing.set(v, {});
  return v;
}

// ---- Scales: chart.rs's LinearScale::recharts, Recharts' getNiceTickValues ----

/** A value axis from `min` to `max` in `step`s: ratio(v) is 0 at the top and 1 at the bottom. */
function linearScale(min, max, step) {
  const decimals = Math.min(Math.max(-Math.floor(Math.log10(step)), 0), 6);
  const unit = Math.pow(10, decimals);
  const count = Math.round((max - min) / step);
  return {
    min, max, step,
    ratio: (v) => (max - v) / (max - min),
    ticks: Array.from({ length: count + 1 }, (_, k) => Math.round((min + step * k) * unit) / unit + 0),
    label: (v) => (Math.abs(v) < step * 1e-9 ? 0 : v).toFixed(decimals),
  };
}
/** Recharts' nice ticks over lo..hi (always including 0), e.g. 0–305 gives 0..320 in steps of 80. */
function rechartsScale(lo, hi, ticks = 5) {
  lo = Math.min(lo, 0); hi = Math.max(hi, 0);
  if (!(hi > lo)) { lo = 0; hi = 1; }
  for (let correction = 0; ; correction++) {
    const rough = (hi - lo) / (ticks - 1);
    const digits = Math.floor(Math.log10(Math.abs(rough))) + 1;
    const unit = Math.pow(10, digits);
    const rs = digits === 1 ? 0.1 : 0.05;
    const step = (Math.ceil(rough / unit / rs) * rs + correction * rs) * unit;
    const below = Math.ceil(-lo / step), up = Math.ceil(hi / step);
    const count = below + up + 1;
    if (count > ticks) continue;
    const spare = ticks - count;
    const [b, u] = hi > 0 ? [below, up + spare] : [below + spare, up];
    return linearScale(-b * step, u * step, step);
  }
}

// ---- Curves: Recharts' monotone, natural (d3 curveNatural), linear and step ----

function naturalControls(x) {
  const n = x.length - 1, a = [], b = [], r = [];
  a[0] = 0; b[0] = 2; r[0] = x[0] + 2 * x[1];
  for (let i = 1; i < n - 1; i++) { a[i] = 1; b[i] = 4; r[i] = 4 * x[i] + 2 * x[i + 1]; }
  a[n - 1] = 2; b[n - 1] = 7; r[n - 1] = 8 * x[n - 1] + x[n];
  for (let i = 1; i < n; i++) { const m = a[i] / b[i - 1]; b[i] -= m; r[i] -= m * r[i - 1]; }
  a[n - 1] = r[n - 1] / b[n - 1];
  for (let i = n - 2; i >= 0; i--) a[i] = (r[i] - a[i + 1]) / b[i];
  b[n - 1] = (x[n] + a[n - 1]) / 2;
  for (let i = 0; i < n - 1; i++) b[i] = 2 * x[i + 1] - a[i + 1];
  return [a, b];
}

/** Path commands through `pts` ([[x, y], …]) for shape(). curve: "monotone", "natural", "linear" or "step". */
function trace(pts, curve = "monotone", move = true) {
  const out = [[move ? "M" : "L", ...pts[0]]];
  if (curve === "linear" || pts.length < 3) { for (const p of pts.slice(1)) out.push(["L", ...p]); return out; }
  if (curve === "natural") {
    const [ax, bx] = naturalControls(pts.map((p) => p[0]));
    const [ay, by] = naturalControls(pts.map((p) => p[1]));
    for (let i = 0; i < pts.length - 1; i++) out.push(["C", ax[i], ay[i], bx[i], by[i], ...pts[i + 1]]);
    return out;
  }
  if (curve === "step") {
    for (let i = 1; i < pts.length; i++) {
      const mx = (pts[i - 1][0] + pts[i][0]) / 2;
      out.push(["L", mx, pts[i - 1][1]], ["L", mx, pts[i][1]], ["L", ...pts[i]]);
    }
    return out;
  }
  // Fritsch–Carlson tangents, as d3's curveMonotoneX.
  const n = pts.length, dx = [], sl = [], m = [];
  for (let i = 0; i < n - 1; i++) { dx[i] = pts[i + 1][0] - pts[i][0]; sl[i] = dx[i] ? (pts[i + 1][1] - pts[i][1]) / dx[i] : 0; }
  m[0] = sl[0]; m[n - 1] = sl[n - 2];
  for (let i = 1; i < n - 1; i++) m[i] = sl[i - 1] * sl[i] <= 0 ? 0 : (3 * (dx[i - 1] + dx[i])) / ((2 * dx[i] + dx[i - 1]) / sl[i - 1] + (dx[i] + 2 * dx[i - 1]) / sl[i]);
  for (let i = 0; i < n - 1; i++) {
    const [x0, y0] = pts[i], [x1, y1] = pts[i + 1], h = dx[i] / 3;
    out.push(["C", x0 + h, y0 + m[i] * h, x1 - h, y1 - m[i + 1] * h, x1, y1]);
  }
  return out;
}

// ---- Chart pieces: labels, legend and tooltip ----

/** chart.rs's default value text: integers as is, anything else to 2 decimals. */
const chartValue = (v) => (Number.isInteger(v) ? String(v) : v.toFixed(2));
/** Appends `node` to a box("N") frame at x, y. */
const chartAt = (frame, node, x, y) => { frame.appendChild(node); node.x = x; node.y = y; return node; };
/** 12px text anchored to a point the way chart.rs's paint_text anchors it: above, below, right, left or center. */
function chartLabel(frame, str, x, y, anchor, o = {}) {
  const t = text(str, { s: 12, c: o.c || "foreground", o: o.o, mono: o.mono, wt: o.wt });
  const w = t.width;
  const [lx, ly] = { above: [x - w / 2, y - 20], below: [x - w / 2, y + 4], right: [x, y - 8], left: [x - w, y - 8], center: [x - w / 2, y - 8] }[anchor];
  return chartAt(frame, t, lx, ly);
}
const chartSwatch = (token) => rect(8, 8, { fill: token, r: 2, name: "Swatch" });
const chartLegendItem = (name, token, ic) => row({ name: `Legend / ${name}`, gap: 6 }, [ic ? icon(ic, 12, "muted_foreground") : chartSwatch(token), text(name, { s: 12 })]);
const chartLegend = (items, w, padLeft = 0) => row({ name: "Legend", w, gap: 16, p: [12, 0, 0, padLeft], justify: "center", wrap: true, rowGap: 4 }, items);

// Tailwind's shadow-xl, the chart tooltip's shadow in nova.
const SHADOW_XL = [
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 20 }, radius: 25, spread: -5, visible: true, blendMode: "NORMAL" },
  { type: "DROP_SHADOW", color: { r: 0, g: 0, b: 0, a: 0.1 }, offset: { x: 0, y: 8 }, radius: 10, spread: -6, visible: true, blendMode: "NORMAL" },
];

/** ChartTooltipContent. o: title, rows [{ name, value, token, icon? }], indicator ("dot"|"line"|"dashed"|"none"), total */
function chartTooltip(o) {
  const ind = o.indicator || "dot";
  const nest = o.rows.length === 1 && ind !== "dot";
  const mark = (r) => r.icon ? icon(r.icon, 12, "muted_foreground")
    : ind === "dot" ? rect(10, 10, { fill: r.token, r: 2, name: "Indicator" })
    : ind === "line" ? rect(4, 16, { fill: r.token, r: 2, name: "Indicator" })
    : ind === "dashed" ? row({ name: "Indicator", w: 1, h: 16, stroke: r.token, sides: "l", dashed: true }, [])
    : null;
  // Rows fill a fixed-width column, so the width is estimated from the text.
  const longest = Math.max(...o.rows.map((r) => r.name.length * 6.2 + r.value.length * 7.4), (o.title || "").length * 6.6);
  const w = Math.max(128, Math.ceil(20 + (ind === "none" ? 0 : 18) + 16 + longest));
  const title = (t) => text(t, { s: 12, wt: "Medium" });
  return col({ name: "Tooltip", w, p: [6, 10], gap: 6, fill: "background", stroke: "border", strokeO: 0.5, r: "radius", effects: SHADOW_XL }, [
    o.title && !nest ? title(o.title) : null,
    ...o.rows.map((r) => row({ name: `Row / ${r.name}`, w: "fill", gap: 8, align: ind === "dot" || r.icon ? "center" : "start" }, [
      ind === "none" && !r.icon ? null : mark(r),
      col({ grow: true, gap: 6 }, [o.title && nest ? title(o.title) : null, text(r.name, { s: 12, c: "muted_foreground" })].filter(Boolean)),
      text(r.value, { s: 12, mono: true, wt: "Medium" }),
    ].filter(Boolean))),
    o.total != null ? row({ name: "Total", w: "fill", gap: 8, p: [6, 0, 0, 0], stroke: "border", sides: "t" }, [text("Total", { s: 12, wt: "Medium", grow: true }), text(o.total, { s: 12, mono: true })]) : null,
  ].filter(Boolean));
}

/**
 * registry/ui/chart.rs's Chart: bars, lines or areas with its scale, insets, axes and legend.
 * o: w (content width), kind ("bar"|"line"|"area"), categories, series [{ label, values, token?, colors?, icon? }]
 *    (tokens default to chart/1, chart/2, …), curve ("monotone"|"natural"|"linear"|"step"), stacked, expanded,
 *    horizontal, dots, dotSize, labels, categoryLabels, insideLabels, active (a bar drawn at 0.8 with a dashed
 *    outline), barR (default 4), h (plot height; default 16:9 of w, as chart.rs), yAxis, xAxis, legend (all on
 *    by default, as in chart.rs), grid, hover (category with the open tooltip), indicator, tooltipLabel,
 *    tooltipTitle, total, format (value -> text), inset, marginTop, every (x labels to skip)
 * Returns a frame `w` wide.
 */
function plot(o) {
  const kind = o.kind, cats = o.categories, n = cats.length;
  const horizontal = !!o.horizontal && kind === "bar";
  const series = o.series.map((s, i) => ({ token: `chart/${(i % 5) + 1}`, ...s }));
  const color = (s, c) => (s.colors ? s.colors[c] : s.token);
  const yAxis = o.yAxis !== false, xAxis = o.xAxis !== false, showLegend = o.legend !== false;
  const edge = kind !== "bar";
  const inset = o.inset ?? (edge ? 12 : 0);
  const leftW = horizontal ? (yAxis && !o.insideLabels ? 64 : 0) : yAxis ? 44 : 0;
  const cw = o.w, ox = leftW + inset, pw = cw - leftW - 2 * inset;
  const top = o.marginTop || 0;
  const ph = o.h || Math.round((cw * 9) / 16 - 10 - (xAxis ? 30 : 0) - (showLegend ? 28 : 0) - top);
  const stack = o.stacked || o.expanded;

  // Spans as chart.rs's layout(): each value's low and high end, and the end it's read at.
  const spans = series.map(() => []);
  for (let c = 0; c < n; c++) {
    let pos = 0, neg = 0;
    const total = series.reduce((a, s) => a + Math.abs(s.values[c] || 0), 0) || 1;
    series.forEach((s, i) => {
      let v = s.values[c];
      if (o.expanded) v /= total;
      if (!stack) spans[i][c] = { lo: Math.min(0, v), hi: Math.max(0, v), at: v };
      else if (v >= 0) { spans[i][c] = { lo: pos, hi: pos + v, at: pos + v }; pos += v; }
      else { spans[i][c] = { lo: neg + v, hi: neg, at: neg + v }; neg += v; }
    });
  }
  const all = spans.flat();
  const scale = o.expanded ? linearScale(0, 1, 0.25) : rechartsScale(Math.min(...all.map((s) => s.lo)), Math.max(...all.map((s) => s.hi)), 5);
  const valueText = o.expanded ? (v) => `${Math.round(v * 100)}%` : o.format || chartValue;
  const axisText = o.expanded ? (v) => `${Math.round(v * 100)}%` : o.format || scale.label;

  const frame = box("N", { name: "Plot", w: cw, h: ph + top });
  const y = (v) => top + ph * scale.ratio(v);
  const xh = (v) => ox + pw * (1 - scale.ratio(v));
  const band = (horizontal ? ph : pw) / n;
  const xp = (c) => ox + (edge ? (n <= 1 ? pw / 2 : (pw * c) / (n - 1)) : band * (c + 0.5));

  if (o.grid !== false) for (const t of scale.ticks) {
    if (horizontal) chartAt(frame, rect(1, ph, { fill: "border", name: "Grid" }), Math.min(Math.round(xh(t)), ox + pw - 1), top);
    else chartAt(frame, rect(pw, 1, { fill: "border", name: "Grid" }), ox, Math.min(Math.round(y(t)), top + ph - 1));
  }
  if (o.hover != null) {
    if (kind === "bar") chartAt(frame, rect(band, ph, { fill: "muted", name: "Hover" }), ox + band * o.hover, top);
    else chartAt(frame, rect(1, ph, { fill: "border", name: "Hover" }), Math.floor(xp(o.hover)), top);
  }

  if (kind === "bar") {
    const R = o.barR ?? 4;
    const slots = stack ? 1 : series.length;
    // chart.rs's BandScale: 12% of each band on either side, 4px between grouped bars.
    const thick = Math.max((band * (1 - 0.24) - 4 * (slots - 1)) / slots, 1);
    for (let c = 0; c < n; c++) {
      const topS = series.map((_, s) => s).reverse().find((s) => spans[s][c].hi > 0);
      const botS = series.map((_, s) => s).reverse().find((s) => spans[s][c].lo < 0);
      series.forEach((s, i) => {
        const sp = spans[i][c], slot = stack ? 0 : i;
        const active = o.active === c;
        const look = { fill: color(s, c), fillO: active ? 0.8 : undefined, stroke: active ? color(s, c) : undefined, sw: 2, name: `Bar / ${s.label} / ${cats[c]}` };
        if (horizontal) {
          const y0 = top + band * c + band * 0.12 + (thick + 4) * slot;
          const x0 = xh(sp.lo), x1 = xh(sp.hi);
          const bar = chartAt(frame, rect(Math.max(x1 - x0, 1), thick, look), x0, y0);
          bar.cornerRadius = R;
          if (active) bar.dashPattern = [4, 4];
          if (o.insideLabels && slot === 0) chartLabel(frame, cats[c], x0 + 8, y0 + thick / 2, "right", { c: "background" });
          if (o.labels) chartLabel(frame, valueText(sp.at), sp.at < 0 ? x0 - 6 : x1 + 6, y0 + thick / 2, sp.at < 0 ? "left" : "right");
          return;
        }
        const x0 = ox + band * c + band * 0.12 + (thick + 4) * slot;
        const bar = chartAt(frame, rect(thick, Math.max(y(sp.lo) - y(sp.hi), 1), look), x0, y(sp.hi));
        // Only a bar's outer end is rounded: the top when it rises, the bottom when it falls.
        const up = !stack ? sp.hi > 0 : topS === i && sp.hi > 0;
        const down = !stack ? !(sp.hi > 0) : botS === i && sp.lo < 0;
        if (up) { bar.topLeftRadius = R; bar.topRightRadius = R; }
        else if (down) { bar.bottomLeftRadius = R; bar.bottomRightRadius = R; }
        if (active) bar.dashPattern = [4, 4];
        if (o.labels && (!stack || topS === i)) {
          if (sp.at < 0) chartLabel(frame, valueText(sp.at), x0 + thick / 2, y(sp.lo), "below");
          else chartLabel(frame, valueText(sp.at), x0 + thick / 2, y(sp.hi), "above");
        }
      });
    }
  } else {
    const floor = (sp) => (!stack ? 0 : sp.at === sp.hi ? sp.lo : sp.hi);
    const pts = series.map((_, i) => spans[i].map((sp, c) => [xp(c), y(sp.at)]));
    // Areas first, so every line sits on top. AREA_OPACITY is 0.4; gradients can't bind to a variable.
    if (kind === "area") series.forEach((s, i) => {
      const lower = spans[i].map((sp, c) => [xp(c), y(floor(sp))]).reverse();
      frame.appendChild(shape([...trace(pts[i], o.curve), ...trace(lower, o.curve, false), ["Z"]], { fill: s.token, fillO: 0.4, name: `Area / ${s.label}` }));
    });
    series.forEach((s, i) => {
      frame.appendChild(shape(trace(pts[i], o.curve), { stroke: s.token, sw: 2, name: `Line / ${s.label}` }));
      pts[i].forEach(([px_, py_], c) => {
        const d = o.dotSize || 8;
        if (o.dots) chartAt(frame, dot(d, color(s, c), { name: "Dot" }), px_ - d / 2, py_ - d / 2);
        if (o.labels) chartLabel(frame, o.categoryLabels ? cats[c] : valueText(spans[i][c].at), px_, py_ - 4, "above");
      });
    });
    if (o.hover != null) series.forEach((s, i) => {
      const [px_, py_] = pts[i][o.hover];
      chartAt(frame, dot(12, color(s, o.hover), { stroke: "background", sw: 2, name: "Active dot" }), px_ - 6, py_ - 6);
    });
  }

  // Axes: values down the left (categories, for horizontal bars) and categories along the bottom.
  if (leftW) {
    if (horizontal) cats.forEach((cat, c) => chartLabel(frame, cat, leftW - 8, top + band * (c + 0.5), "left", { c: "muted_foreground" }));
    else for (const t of scale.ticks) {
      const l = text(axisText(t), { s: 12, mono: true, c: "muted_foreground" });
      chartAt(frame, l, leftW - 8 - l.width, y(t) - 8);
    }
  }
  if (o.hover != null) {
    const c = o.hover, center = edge ? (n <= 1 ? 0.5 : c / (n - 1)) : (c + 0.5) / n;
    const rows = series.map((s) => ({ name: s.label, value: valueText(s.values[c]), token: color(s, c), icon: s.icon }));
    const tip = chartTooltip({
      title: o.tooltipLabel === false ? null : o.tooltipTitle ? o.tooltipTitle(cats[c]) : cats[c],
      rows, indicator: o.indicator, total: o.total ? valueText(series.reduce((a, s) => a + s.values[c], 0)) : null,
    });
    const x = ox + pw * center;
    chartAt(frame, tip, center > 0.5 ? x - 14 - tip.width : x + 14, top + 8);
  }
  const kids = [frame];
  if (xAxis) {
    const axis = box("N", { name: "X Axis", w: cw, h: 30 });
    if (horizontal) for (const t of scale.ticks) {
      const l = text(axisText(t), { s: 12, mono: true, c: "muted_foreground" });
      chartAt(axis, l, xh(t) - l.width / 2, 12.5);
    } else {
      // Above MAX_X_LABELS (12) categories, labels are thinned so they don't collide.
      const every = o.every || Math.max(1, Math.ceil(n / 12));
      cats.forEach((cat, c) => {
        if (c % every) return;
        const l = text(cat, { s: 12, c: "muted_foreground" });
        chartAt(axis, l, xp(c) - l.width / 2, 12.5);
      });
    }
    kids.push(axis);
  }
  if (showLegend) {
    const order = series.map((s, i) => i).sort((a, b) => series[a].label.toLowerCase().localeCompare(series[b].label.toLowerCase()));
    kids.push(chartLegend(order.map((i) => chartLegendItem(series[i].label, series[i].token, series[i].icon)), cw, leftW));
  }
  return col({ name: o.name || "Chart", w: cw, gap: 0 }, kids);
}

/** A pie or donut slice as an ellipse arc. Degrees clockwise from 12 o'clock; inner is 0..1 of the radius. */
function slice(d, from, to, token, o = {}) {
  const e = figma.createEllipse();
  e.resize(d, d);
  e.fills = [paint(token, o.o)];
  if (o.stroke) { e.strokes = [paint(o.stroke)]; e.strokeWeight = o.sw || 1; }
  const rad = (a) => ((a - 90) * Math.PI) / 180;
  e.arcData = { startingAngle: rad(from), endingAngle: rad(to), innerRadius: o.inner || 0 };
  e.name = o.name || "Slice";
  sizing.set(e, {});
  return e;
}

/** A closed polygon through `pts`, as for radar charts. o: as for shape(). */
function polygon(pts, o = {}) {
  return shape([["M", ...pts[0]], ...pts.slice(1).map((p) => ["L", ...p]), ["Z"]], o);
}
