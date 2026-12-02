// Variable collections beyond the two themes, organized like shadcn/ui's community Figma kit:
// a primitive "Palette" (Tailwind's colors), with theme colors aliasing it where the value is
// exactly a palette color, and FLOAT scales for "Spacing", "Radius" and "Typography".
// The file is on Figma's Starter plan, so every collection has one mode. Re-runs only add what is
// missing and set the same values again.

// Variable id -> {r, g, b, a} for each Palette colour, so tint() can resolve an aliased theme colour.
const VAR_RGBA = {};
const VAR_BY_ID = {};
const VARS_ADDED = { theme: 0, palette: 0, aliased: 0, spacing: 0, radius: 0, typography: 0 };

const rgbOf = (hex) => ({ r: ((hex >> 16) & 255) / 255, g: ((hex >> 8) & 255) / 255, b: (hex & 255) / 255, a: 1 });
const hex8 = (c) => [c.r, c.g, c.b].map((x) => Math.round(x * 255).toString(16).padStart(2, "0")).join("");

/** A colour variable's value in `modeId`, following aliases. */
function resolveColor(v, modeId, depth = 0) {
  const val = (v.valuesByMode || {})[modeId];
  if (val && val.type === "VARIABLE_ALIAS") {
    if (VAR_RGBA[val.id]) return VAR_RGBA[val.id];
    const t = VAR_BY_ID[val.id];
    if (!t || depth > 8) return null;
    const first = Object.keys(t.valuesByMode || {})[0];
    return first ? resolveColor(t, first, depth + 1) : null;
  }
  return val && typeof val === "object" && "r" in val ? val : null;
}

async function collectionNamed(cols, name) {
  let col = cols.find((c) => c.name === name);
  if (!col) { col = figma.variables.createVariableCollection(name); cols.push(col); }
  const vars = {};
  for (const id of col.variableIds) {
    const v = await figma.variables.getVariableByIdAsync(id);
    if (v) { vars[v.name] = v; VAR_BY_ID[v.id] = v; }
  }
  return { col, vars, mode: col.modes[0].modeId };
}

/** The variable `name` in `c`, created with `type` (and `scopes`) if missing. */
function variable(c, name, type, scopes, counter) {
  let v = c.vars[name];
  if (!v) {
    v = figma.variables.createVariable(name, c.col, type);
    if (scopes) v.scopes = scopes;
    c.vars[name] = v; VAR_BY_ID[v.id] = v;
    VARS_ADDED[counter]++;
  }
  return v;
}

/** Palette: "neutral/500", "white", … with Tailwind's values. Returns hex -> variable, first palette wins. */
async function ensurePalette(cols) {
  const c = await collectionNamed(cols, "Palette");
  const byHex = {};
  const put = (name, hex) => {
    const v = variable(c, name, "COLOR", null, "palette");
    const rgba = rgbOf(hex);
    v.setValueForMode(c.mode, rgba);
    VAR_RGBA[v.id] = rgba;
    const h = hex.toString(16).padStart(6, "0");
    if (!byHex[h]) byHex[h] = v;
  };
  for (const [name, shades] of Object.entries(PALETTE)) {
    if (typeof shades === "number") put(name, shades);
    else for (const [shade, hex] of Object.entries(shades)) put(`${name}/${shade}`, hex);
  }
  return byHex;
}

/** Points each theme colour that is exactly a palette colour (opaque, same 8-bit RGB) at it. */
function aliasThemes(byHex) {
  for (const t of THEMES) for (const [name, v] of Object.entries(t.vars)) {
    if (name.startsWith("tint/")) continue;
    for (const m of t.col.modes) {
      const val = (v.valuesByMode || {})[m.modeId];
      if (!val || typeof val !== "object" || !("r" in val) || (val.a ?? 1) !== 1) continue; // already an alias, or translucent
      const p = byHex[hex8(val)];
      if (!p) continue;
      v.setValueForMode(m.modeId, figma.variables.createVariableAlias(p));
      VARS_ADDED.aliased++;
    }
  }
}

// Tailwind's spacing scale: step -> px (1 step = 4px). "." isn't allowed in names, so 0.5 is 0_5.
const SPACING = [["0", 0], ["px", 1], ...[0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64, 72, 80, 96]
  .map((s) => [String(s).replace(".", "_"), s * 4])];
// theme.rs's corner scale at the default radius (10px), named like the file's Radius variables.
const RADIUS_STEPS = [["radius-sm", 6], ["radius-md", 8], ["radius-xl", 14], ["radius-2xl", 18], ["radius-3xl", 22], ["radius-4xl", 26]];
// Tailwind's text-* sizes with their line heights, and its font weights.
const FONT_SIZES = [["xs", 12, 16], ["sm", 14, 20], ["base", 16, 24], ["lg", 18, 28], ["xl", 20, 28], ["2xl", 24, 32], ["3xl", 30, 36],
  ["4xl", 36, 40], ["5xl", 48, 48], ["6xl", 60, 60], ["7xl", 72, 72], ["8xl", 96, 96], ["9xl", 128, 128]];
const FONT_WEIGHTS = [["thin", 100], ["extralight", 200], ["light", 300], ["normal", 400], ["medium", 500], ["semibold", 600], ["bold", 700], ["extrabold", 800], ["black", 900]];

async function ensureScales(cols) {
  const sp = await collectionNamed(cols, "Spacing");
  for (const [name, px] of SPACING) variable(sp, `spacing/${name}`, "FLOAT", ["GAP", "WIDTH_HEIGHT"], "spacing").setValueForMode(sp.mode, px);

  // Radius keeps the file's own names and values; only steps no variable has yet are added.
  const rc = await collectionNamed(cols, "Radius");
  const have = new Set(Object.values(rc.vars).map((v) => (v.valuesByMode || {})[rc.mode]));
  for (const [name, px] of RADIUS_STEPS) if (!rc.vars[name] && !have.has(px)) {
    variable(rc, name, "FLOAT", ["CORNER_RADIUS"], "radius").setValueForMode(rc.mode, px);
    have.add(px);
  }

  const ty = await collectionNamed(cols, "Typography");
  for (const [name, size, lh] of FONT_SIZES) {
    variable(ty, `font-size/${name}`, "FLOAT", ["FONT_SIZE"], "typography").setValueForMode(ty.mode, size);
    variable(ty, `line-height/${name}`, "FLOAT", ["LINE_HEIGHT"], "typography").setValueForMode(ty.mode, lh);
  }
  for (const [name, w] of FONT_WEIGHTS) variable(ty, `font-weight/${name}`, "FLOAT", ["FONT_WEIGHT"], "typography").setValueForMode(ty.mode, w);
}
