// Reads /registry and emits:
//   src/__registry__/index.ts   source strings the site renders
//   public/r/<name>.json        per-item payloads a future `cargo hyuskui add` CLI can fetch
//   public/skills/hyuskui/SKILL.md  the agent skill, from /skills/hyuskui/SKILL.md with the
//                               component list and GPUI rev filled in (see /docs/skills)
import {
  copyFile,
  mkdir,
  readdir,
  readFile,
  writeFile,
} from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const www = path.resolve(here, "..");
const registryDir = path.resolve(www, "../../registry");

const manifest = JSON.parse(
  await readFile(path.join(registryDir, "registry.json"), "utf8"),
);
const read = (p) => readFile(path.join(registryDir, p), "utf8");

/**
 * An extra example: registry/examples/<component>/<variant>.rs, headed by `//!` lines:
 *   //! Title
 *   //!
 *   //! One or two sentences of description.
 *   //! @order 2
 *   //! @height 480      (optional preview height in px)
 * The header is stripped from the code shown on the site.
 */
function parseExample(name, source) {
  const lines = source.split("\n");
  const header = [];
  let i = 0;
  while (i < lines.length && lines[i].startsWith("//!"))
    header.push(lines[i++].replace(/^\/\/! ?/, ""));
  while (i < lines.length && lines[i].trim() === "") i++;
  const order = Number(
    header.find((l) => l.startsWith("@order"))?.split(/\s+/)[1] ?? 1000,
  );
  // `@height 480`: how tall the live preview should be, for demos taller than the default.
  const height = Number(
    header.find((l) => l.startsWith("@height"))?.split(/\s+/)[1] ?? 0,
  );
  const [title, ...rest] = header
    .filter((l) => !l.startsWith("@"))
    .join("\n")
    .split(/\n\s*\n/);
  return {
    name,
    title: title?.trim() || name,
    description: rest.join(" ").replace(/\s+/g, " ").trim(),
    order,
    ...(height ? { height } : {}),
    code: lines.slice(i).join("\n"),
  };
}

async function examplesFor(component) {
  const dir = path.join(registryDir, "examples", component);
  let entries = [];
  try {
    entries = await readdir(dir);
  } catch {
    return [];
  }
  const examples = await Promise.all(
    entries
      .filter((file) => file.endsWith(".rs"))
      .map(async (file) =>
        parseExample(
          file.slice(0, -3),
          await readFile(path.join(dir, file), "utf8"),
        ),
      ),
  );
  return examples.sort(
    (a, b) => a.order - b.order || a.name.localeCompare(b.name),
  );
}

/** The `///` doc comment lines directly above `index` in `lines`. */
function docsAbove(lines, index) {
  const docs = [];
  for (let j = index - 1; j >= 0; j--) {
    const line = lines[j].trim();
    if (line.startsWith("///")) docs.unshift(line.replace(/^\/\/\/ ?/, ""));
    else if (line.startsWith("#[")) continue;
    else break;
  }
  return docs.join(" ").trim();
}

/** Public types, their builder methods and enum variants, read from a component's Rust source. */
function apiReference(source) {
  const lines = source.split("\n");
  const types = new Map();
  const typeOf = (name) => {
    if (!types.has(name))
      types.set(name, {
        name,
        kind: "struct",
        description: "",
        methods: [],
        variants: [],
      });
    return types.get(name);
  };

  lines.forEach((line, index) => {
    const struct = line.match(/^pub struct (\w+)/);
    if (struct)
      Object.assign(typeOf(struct[1]), {
        kind: "struct",
        description: docsAbove(lines, index),
      });
    const en = line.match(/^pub enum (\w+)/);
    if (en) {
      const type = Object.assign(typeOf(en[1]), {
        kind: "enum",
        description: docsAbove(lines, index),
      });
      for (
        let j = index + 1;
        j < lines.length && !lines[j].startsWith("}");
        j++
      ) {
        const variant = lines[j].trim().match(/^(\w+)/);
        if (variant && !lines[j].trim().startsWith("#"))
          type.variants.push({
            name: variant[1],
            description: docsAbove(lines, j),
          });
      }
    }
  });

  // Inherent impl blocks only (`impl Name {`), not trait impls (`impl Trait for Name`).
  lines.forEach((line, index) => {
    const impl = line.match(/^impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? \{/);
    if (!impl || !types.has(impl[1])) return;
    let depth = 0;
    for (let j = index; j < lines.length; j++) {
      // Depth at the start of the line: 1 means directly inside the impl block.
      const fn = depth === 1 && lines[j].match(/^    pub fn (\w+)/);
      if (fn) {
        let signature = "";
        for (let k = j; k < lines.length; k++) {
          signature += " " + lines[k].trim();
          if (lines[k].trimEnd().endsWith("{")) break;
        }
        signature = signature
          .replace(/\s+/g, " ")
          .replace(/^ pub fn /, "")
          .replace(/\s*(where.*)?\{$/, "")
          .replace(/\(\s+/g, "(")
          .replace(/,\s*\)/g, ")")
          .trim();
        types.get(impl[1]).methods.push({
          name: fn[1],
          signature,
          description: docsAbove(lines, j),
        });
      }
      depth +=
        (lines[j].match(/\{/g) ?? []).length -
        (lines[j].match(/\}/g) ?? []).length;
      if (depth === 0 && j > index) break;
    }
  });

  return [...types.values()].filter(
    (t) => t.methods.length || t.variants.length,
  );
}

const items = [];
for (const item of manifest.items) {
  const files = await Promise.all(
    item.files.map(async (p) => ({ path: p, content: await read(p) })),
  );
  const example = item.example ? await read(item.example) : null;
  const examples = await examplesFor(item.name);
  const api =
    ["registry:ui", "registry:ios", "registry:android"].includes(item.type)
      ? files.flatMap((file) => apiReference(file.content))
      : [];
  items.push({ ...item, files, example, examples, api });
}

await mkdir(path.join(www, "src/__registry__"), { recursive: true });
await writeFile(
  path.join(www, "src/__registry__/index.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `import type { RegistryItem } from "@/lib/registry-types";\n\n` +
    `export const registry: RegistryItem[] = ${JSON.stringify(items, null, 2)};\n`,
);

await mkdir(path.join(www, "public/r"), { recursive: true });
for (const item of items) {
  // iOS and Android items are named `ios/<name>` and `android/<name>`, so they get a folder.
  await mkdir(path.dirname(path.join(www, `public/r/${item.name}.json`)), { recursive: true });
  await writeFile(
    path.join(www, `public/r/${item.name}.json`),
    JSON.stringify(item, null, 2),
  );
}
await writeFile(
  path.join(www, "public/r/index.json"),
  JSON.stringify(
    manifest.items.map(({ name, type, title, description, dependencies }) => ({
      name,
      type,
      title,
      description,
      dependencies,
    })),
    null,
    2,
  ),
);

// The /charts gallery: registry/examples/charts/<type>_<variant>.rs, one card per file.
let chartEntries = [];
try {
  chartEntries = (
    await readdir(path.join(registryDir, "examples/charts"))
  ).filter((file) => file.endsWith(".rs"));
} catch {}
const charts = (
  await Promise.all(
    chartEntries.map(async (file) => {
      const name = file.slice(0, -3);
      const example = parseExample(
        name,
        await readFile(path.join(registryDir, "examples/charts", file), "utf8"),
      );
      return { ...example, type: name.split("_")[0] };
    }),
  )
).sort(
  (a, b) =>
    a.type.localeCompare(b.type) ||
    a.order - b.order ||
    a.name.localeCompare(b.name),
);
await writeFile(
  path.join(www, "src/__registry__/charts.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `import type { ChartExample } from "@/lib/charts";\n\n` +
    `export const charts: ChartExample[] = ${JSON.stringify(charts, null, 2)};\n`,
);

// The /blocks gallery: registry/examples/blocks/<type>_<nn>.rs, one full-width block per file.
// A header line `@featured` also puts the block on the Featured tab.
let blockEntries = [];
try {
  blockEntries = (
    await readdir(path.join(registryDir, "examples/blocks"))
  ).filter((file) => file.endsWith(".rs"));
} catch {}
const blocks = (
  await Promise.all(
    blockEntries.map(async (file) => {
      const name = file.slice(0, -3);
      const source = await readFile(
        path.join(registryDir, "examples/blocks", file),
        "utf8",
      );
      const example = parseExample(name, source);
      const featured = /^\/\/! @featured/m.test(source);
      return {
        ...example,
        id: name.replaceAll("_", "-"),
        type: name.split("_")[0],
        featured,
      };
    }),
  )
).sort(
  (a, b) =>
    a.type.localeCompare(b.type) ||
    a.order - b.order ||
    a.name.localeCompare(b.name),
);
// Assets blocks embed with include_bytes!, served so the code view can show and download them.
const blockAssets = (
  await readdir(path.join(registryDir, "examples/blocks")).catch(() => [])
).filter((file) => /\.(png|jpe?g|webp|gif)$/i.test(file));
await mkdir(path.join(www, "public/r/blocks"), { recursive: true });
for (const file of blockAssets) {
  await copyFile(
    path.join(registryDir, "examples/blocks", file),
    path.join(www, "public/r/blocks", file),
  );
}
await writeFile(
  path.join(www, "src/__registry__/blocks.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `import type { Block } from "@/lib/blocks";\n\n` +
    `export const blocks: Block[] = ${JSON.stringify(blocks, null, 2)};\n`,
);

// AI Elements: registry/examples/ai/<pattern>.rs, patterns for agentic interfaces composed from the
// components above (like ui.shadcn.com/docs/ai-elements). Each lists the components it uses, read from
// its `use crate::ui::<name>` lines, so the install command can't drift from the code.
const aiDir = path.join(registryDir, "examples/ai");
const aiElements = (
  await Promise.all(
    (await readdir(aiDir).catch(() => []))
      .filter((file) => file.endsWith(".rs"))
      .map(async (file) => {
        const name = file.slice(0, -3);
        const source = await readFile(path.join(aiDir, file), "utf8");
        const uses = [
          ...new Set(
            [...source.matchAll(/^use crate::ui::(\w+)/gm)].map(([, ui]) => ui),
          ),
        ].sort();
        const icons = /^use crate::icons/m.test(source);
        return {
          ...parseExample(name, source),
          slug: name.replaceAll("_", "-"),
          uses,
          icons,
        };
      }),
  )
).sort((a, b) => a.title.localeCompare(b.title));
await writeFile(
  path.join(www, "src/__registry__/ai.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `import type { AiElement } from "@/lib/ai-elements";\n\n` +
    `export const aiElements: AiElement[] = ${JSON.stringify(aiElements, null, 2)};\n`,
);

// Crypto Elements: registry/examples/crypto/<pattern>.rs, wallet, token and DeFi patterns composed from
// the components above, read the same way as AI Elements. `crates` collects the Cargo dependencies of
// the components it uses (registry.json's `crates` field, e.g. hyuskui-qrcode for QR Code).
const cryptoDir = path.join(registryDir, "examples/crypto");
const cratesOf = new Map(manifest.items.map((item) => [item.name, item.crates ?? []]));
const cryptoElements = (
  await Promise.all(
    (await readdir(cryptoDir).catch(() => []))
      .filter((file) => file.endsWith(".rs"))
      .map(async (file) => {
        const name = file.slice(0, -3);
        const source = await readFile(path.join(cryptoDir, file), "utf8");
        const uses = [
          ...new Set(
            [...source.matchAll(/^use crate::ui::(\w+)/gm)].map(([, ui]) => ui),
          ),
        ].sort();
        const icons = /^use crate::icons/m.test(source);
        const crates = [
          ...new Set(uses.flatMap((ui) => cratesOf.get(ui) ?? [])),
        ].sort();
        return {
          ...parseExample(name, source),
          slug: name.replaceAll("_", "-"),
          uses,
          icons,
          crates,
        };
      }),
  )
).sort((a, b) => a.order - b.order || a.title.localeCompare(b.title));
await writeFile(
  path.join(www, "src/__registry__/crypto.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `import type { CryptoElement } from "@/lib/crypto-elements";\n\n` +
    `export const cryptoElements: CryptoElement[] = ${JSON.stringify(cryptoElements, null, 2)};\n`,
);

// The icon set: registry/icons.rs, read back into SVG markup for the /docs/icons grid.
const iconsSource = await read("icons.rs");
const lucideBody = (body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;
const icons = [
  ...[...iconsSource.matchAll(/^\s+([A-Z0-9_]+) => r#"(.*)"#,$/gm)].map(
    ([, name, body]) => ({ name, kind: "lucide", svg: lucideBody(body) }),
  ),
  ...[...iconsSource.matchAll(/^\s+([A-Z0-9_]+) => "([^"]*)",$/gm)].map(
    ([, name, d]) => ({
      name,
      kind: "brand",
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="${d}"/></svg>`,
    }),
  ),
];
await writeFile(
  path.join(www, "src/__registry__/icons.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `export const icons: { name: string; kind: "lucide" | "brand"; svg: string }[] = ${JSON.stringify(icons, null, 2)};\n`,
);

// The agent skill. The template's {{components}} and {{gpui_version}} come from the registry and the CLI,
// so the published skill never lists a component that doesn't exist or a GPUI version nobody tests.
const gpuiVersion = (
  await readFile(
    path.resolve(www, "../../crates/hyuskui/src/project.rs"),
    "utf8",
  )
).match(/TESTED_GPUI: &str = "([0-9.]+)"/)[1];
const listOf = (type) =>
  manifest.items
    .filter((item) => item.type === type)
    .map((item) => `- \`${item.name}\`: ${item.description}`)
    .join("\n");
const componentList = listOf("registry:ui");
const skill = (
  await readFile(path.resolve(www, "../../skills/hyuskui/SKILL.md"), "utf8")
)
  .replaceAll("{{gpui_version}}", gpuiVersion)
  .replace("{{components}}", componentList)
  .replace("{{ios_components}}", listOf("registry:ios"))
  .replace("{{android_components}}", listOf("registry:android"));
await mkdir(path.join(www, "public/skills/hyuskui"), { recursive: true });
await writeFile(path.join(www, "public/skills/hyuskui/SKILL.md"), skill);
await writeFile(
  path.join(www, "src/__registry__/skill.ts"),
  `// Generated by scripts/build-registry.mjs. Do not edit.\n` +
    `export const skill = ${JSON.stringify(skill)};\n`,
);

console.log(
  `registry: ${items.length} items, ${charts.length} chart examples, ${blocks.length} blocks, ${aiElements.length} AI elements, ${cryptoElements.length} crypto elements, ${icons.length} icons`,
);
