// Bundles the plugin: reads the Lucide icons out of registry/icons.rs and each component's examples
// out of registry/examples, and concatenates src/ into code.js, the file Figma runs. Run
// `node tools/figma-sync/build.mjs` after changing any of them.
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const iconsRs = readFileSync(join(here, "../../registry/icons.rs"), "utf8");
const blocks = [...iconsRs.matchAll(/lucide!\s*\{([\s\S]*?)\n\}/g)];
if (!blocks.length) throw new Error("No lucide! block in registry/icons.rs");
const icons = {};
for (const [, block] of blocks)
  for (const [, name, body] of block.matchAll(/([A-Z][A-Z0-9_]*)\s*=>\s*r#"([\s\S]*?)"#/g)) icons[name] = body;
// Brand marks (Apple, GitHub, …) are one filled path each rather than Lucide strokes.
for (const [, block] of iconsRs.matchAll(/brand!\s*\{([\s\S]*?)\n\}/g))
  for (const [, name, d] of block.matchAll(/([A-Z][A-Z0-9_]*)\s*=>\s*"([^"]*)"/g)) icons[name] = `<path fill="black" stroke="none" d="${d}"/>`;

// Each registry/ui component's examples, from the `//!` header of registry/examples/<name>/*.rs
// (title, first paragraph, @order), or from <name>_demo.rs when there is no folder.
const examplesDir = join(here, "../../registry/examples");
function header(path) {
  const doc = [];
  for (const l of readFileSync(path, "utf8").split("\n")) {
    if (!l.startsWith("//!")) break;
    doc.push(l.slice(3).trim());
  }
  if (!doc.length) return null;
  const order = Number((doc.find((l) => l.startsWith("@order")) || "").split(/\s+/)[1]) || 999;
  const body = doc.slice(1).filter((l) => !l.startsWith("@")).join("\n").trim();
  const desc = body.split(/\n\s*\n/)[0].replace(/\s*\n\s*/g, " ").replaceAll("`", "");
  return { title: doc[0], desc, order };
}
const examples = {};
for (const f of readdirSync(join(here, "../../registry/ui")).filter((f) => f.endsWith(".rs"))) {
  const name = f.slice(0, -3);
  const dir = join(examplesDir, name);
  let list = [];
  if (existsSync(dir)) {
    list = readdirSync(dir).filter((x) => x.endsWith(".rs")).map((x) => ({
      file: x.slice(0, -3), path: `${name}/${x}`, ...(header(join(dir, x)) || { title: x.slice(0, -3), desc: "", order: 999 }),
    }));
  } else if (existsSync(join(examplesDir, `${name}_demo.rs`))) {
    const h = header(join(examplesDir, `${name}_demo.rs`));
    if (h) list = [{ file: "demo", path: `${name}_demo.rs`, ...h }];
  }
  list.sort((a, b) => a.order - b.order || a.file.localeCompare(b.file));
  if (list.length) examples[name] = list.map(({ file, path, title, desc }) => ({ file, path, title, desc }));
}

// src/palette.js must be Tailwind's palette, which apps/www/src/lib/palettes.ts holds as rounded
// HSL: each hex must be within one 8-bit step of it.
{
  const ts = readFileSync(join(here, "../../apps/www/src/lib/palettes.ts"), "utf8");
  const hsl = JSON.parse(ts.match(/palettes[^=]*= (\{.*\});/)[1]);
  const palette = new Function(readFileSync(join(here, "src/palette.js"), "utf8") + "; return PALETTE;")();
  const toRgb = ([h, s, l]) => {
    s /= 100; l /= 100;
    const k = (n) => (n + h / 30) % 12;
    const a = s * Math.min(l, 1 - l);
    return [0, 8, 4].map((n) => (l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1))) * 255);
  };
  for (const [name, shades] of Object.entries(palette)) {
    if (typeof shades === "number") continue;
    if (!hsl[name]) throw new Error(`palette.js: ${name} isn't in palettes.ts`);
    for (const [shade, hex] of Object.entries(shades)) {
      const want = toRgb(hsl[name][shade]);
      const got = [(hex >> 16) & 255, (hex >> 8) & 255, hex & 255];
      if (got.some((v, i) => Math.abs(v - want[i]) > 1.5)) throw new Error(`palette.js: ${name}-${shade} #${hex.toString(16)} doesn't match palettes.ts ${hsl[name][shade]}`);
    }
  }
}

// Each base color's Theme / Light and Theme / Dark values, from the same tokens() that
// ui.hyuskui.com/create sends its preview (apps/www/src/lib/create.ts), as {r, g, b, a} in 0..1.
// Node strips the TypeScript; the "@/lib/" imports are pointed at copies in a temp folder.
const lib = join(here, "../../apps/www/src/lib");
const tmp = mkdtempSync(join(tmpdir(), "figma-sync-"));
let BASES;
try {
  for (const f of ["create.ts", "palettes.ts", "shadcn-themes.ts"])
    writeFileSync(join(tmp, f), readFileSync(join(lib, f), "utf8").replace(/from "@\/lib\/([\w-]+)"/g, 'from "./$1.ts"'));
  const create = await import(pathToFileURL(join(tmp, "create.ts")).href);
  const hslToRgba = ([h, s, l, a = 1]) => {
    s /= 100; l /= 100;
    const k = (n) => (n + h / 30) % 12;
    const x = s * Math.min(l, 1 - l);
    const [r, g, b] = [0, 8, 4].map((n) => Math.round((l - x * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1))) * 255) / 255);
    return { r, g, b, a };
  };
  BASES = Object.fromEntries(create.baseColors.map((base) => [base, Object.fromEntries(["light", "dark"].map((mode) => {
    const t = create.tokens({ ...create.defaultConfig, base }, mode === "dark");
    return [mode, Object.fromEntries(create.tokenNames.map((n) => [n, hslToRgba(t[n])]))];
  }))]));
} finally {
  rmSync(tmp, { recursive: true, force: true });
}

// The plugin's menu: Sync, then one Base color entry per base, in /create's order.
const title = (s) => s.charAt(0).toUpperCase() + s.slice(1);
const manifestPath = join(here, "manifest.json");
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
manifest.menu = [
  { name: "Sync components", command: "sync" },
  { separator: true },
  { name: "Base color", menu: Object.keys(BASES).map((b) => ({ name: title(b), command: `base:${b}` })) },
];
writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + "\n");

const files = ["palette.js", "vars.js", "base.js", "dsl.js", "ui.js", "ai.js", "crypto.js", "forms.js", "blocks.js", "charts.js", "docs.js", "main.js"];
const parts = files.map((f) => `// ---- src/${f} ----\n` + readFileSync(join(here, "src", f), "utf8"));
const out = `// Generated by build.mjs from src/, registry/icons.rs and registry/examples. Do not edit.\n"use strict";\n` +
  `const ICONS = ${JSON.stringify(icons)};\nconst EXAMPLES = ${JSON.stringify(examples)};\nconst BASES = ${JSON.stringify(BASES)};\n\n${parts.join("\n")}`;
writeFileSync(join(here, "code.js"), out);
console.log(`code.js: ${Object.keys(icons).length} icons, ${Object.keys(BASES).length} base colors, ${Object.values(examples).flat().length} examples, ${(out.length / 1024).toFixed(1)} KB`);
