// Entry point: builds the Icons page, adds the missing registry/ui components to the Components
// page, and draws the AI Elements, Crypto Elements, Forms, Blocks and Charts pages. Safe to re-run:
// it replaces only what it drew before.

const GAP = 120; // vertical space between components on a page
const X = 240; // components start here; titles sit at x = 0, like the hand-made ones

function tagged(page) {
  return page.children.filter((n) => n.getPluginData(TAG) === "1");
}

async function pageNamed(name, after) {
  let page = figma.root.children.find((p) => p.name === name);
  if (!page) {
    page = figma.createPage();
    page.name = name;
    if (after) {
      const ix = figma.root.children.indexOf(after);
      if (ix >= 0) figma.root.insertChild(ix + 1, page);
    }
  }
  await page.loadAsync();
  return page;
}

function label(page, title, file, y) {
  const t = figma.createText();
  t.fontName = { family: FONT, style: "SemiBold" };
  t.characters = title; t.fontSize = 20; t.name = title;
  t.fills = [paint("foreground")];
  const s = figma.createText();
  s.fontName = { family: MONO, style: "Regular" };
  s.characters = file; s.fontSize = 12; s.name = file;
  s.fills = [paint("muted_foreground")];
  for (const n of [t, s]) { page.appendChild(n); n.setPluginData(TAG, "1"); }
  t.x = 0; t.y = y; s.x = 0; s.y = y + 30;
}

// The docs show every pattern inside a white, bordered preview box. Without it a pattern floats on
// the gray canvas and fills like the user's message bubble (muted) vanish into it.
const PAD = 48;
function previewBox(page, node, y) {
  const f = figma.createFrame();
  page.appendChild(f);
  f.name = `Preview / ${node.name}`;
  f.layoutMode = "VERTICAL";
  f.primaryAxisAlignItems = "CENTER";
  f.counterAxisAlignItems = "CENTER";
  f.paddingTop = f.paddingBottom = f.paddingLeft = f.paddingRight = PAD;
  f.fills = [paint("background")];
  f.strokes = [paint("border")];
  setRadius(f, "radius-md");
  f.appendChild(node);
  f.layoutSizingHorizontal = "HUG";
  f.layoutSizingVertical = "HUG";
  f.x = X; f.y = y;
  f.setPluginData(TAG, "1");
  return f;
}

/** Builds one registry entry as a component or a component set on `page` at `y`; returns its height. */
function place(page, entry, dir, y, boxed) {
  let node;
  if (entry.variants) {
    const comps = Object.entries(entry.variants).map(([variant, build]) => {
      const f = build();
      const c = figma.createComponentFromNode(f);
      c.name = variant;
      return c;
    });
    for (const c of comps) page.appendChild(c);
    node = figma.combineAsVariants(comps, page);
    node.layoutMode = "HORIZONTAL";
    node.itemSpacing = 32;
    node.paddingTop = node.paddingBottom = node.paddingLeft = node.paddingRight = 24;
    node.counterAxisAlignItems = "MIN";
    node.layoutSizingHorizontal = "HUG";
    node.layoutSizingVertical = "HUG";
    node.strokes = [paint("border")];
    node.dashPattern = [6, 4];
    setRadius(node, "radius-md");
  } else {
    const f = entry.build();
    page.appendChild(f);
    node = figma.createComponentFromNode(f);
  }
  node.name = entry.name;
  node.description = `${entry.desc}\n\nSource: registry/${dir}/${entry.file}.rs · https://ui.hyuskui.com`;
  label(page, entry.name, `${dir}/${entry.file}.rs`, y);
  if (boxed) return Math.max(previewBox(page, node, y).height, 50);
  node.x = X; node.y = y;
  node.setPluginData(TAG, "1");
  return Math.max(node.height, 50);
}

async function buildIcons(after) {
  const page = await pageNamed("Icons", after);
  const existing = {};
  for (const c of page.findAllWithCriteria({ types: ["COMPONENT"] })) existing[c.name] = c;
  let i = 0, made = 0;
  for (const [name, body] of Object.entries(ICONS)) {
    const cname = "Icon/" + name.toLowerCase();
    let comp = existing[cname];
    if (!comp) {
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;
      const frame = figma.createNodeFromSvg(svg);
      comp = figma.createComponent();
      comp.resize(24, 24);
      comp.fills = [];
      for (const ch of [...frame.children]) comp.appendChild(ch);
      frame.remove();
      for (const n of comp.findAll(() => true)) {
        if ("strokes" in n && n.strokes.length) n.strokes = [paint("foreground")];
        if ("fills" in n && n.fills.length) n.fills = [paint("foreground")]; // brand marks are filled
        if ("constraints" in n) n.constraints = { horizontal: "SCALE", vertical: "SCALE" };
      }
      comp.name = cname;
      comp.description = `Lucide ${name} from registry/icons.rs. Use it with icon(${name}).`;
      page.appendChild(comp);
      made++;
    }
    comp.x = X + (i % 16) * 56; comp.y = 80 + Math.floor(i / 16) * 56;
    ICON_COMPONENTS[name] = comp;
    i++;
  }
  if (!page.children.some((n) => n.type === "TEXT" && n.name === "Icons")) label(page, "Icons", "icons.rs", 0);
  return { page, made, total: i };
}

async function buildSection(page, entries, dir, startY, boxed = false) {
  for (const n of tagged(page)) if (!(n.type === "COMPONENT" && n.name.startsWith("Icon/"))) n.remove();
  let y = startY;
  const failed = [];
  for (const entry of entries) {
    // Figma keeps every node made on the open page; a build that throws halfway would leave its
    // parts there, untagged, for good.
    const before = new Set([...figma.currentPage.children, ...page.children]);
    try { y += place(page, entry, dir, y, boxed) + GAP; }
    catch (e) {
      failed.push(`${entry.name}: ${e.message}`);
      for (const p of new Set([figma.currentPage, page])) for (const n of [...p.children]) if (!before.has(n) && n.getPluginData(TAG) !== "1") n.remove();
    }
  }
  return { count: entries.length - failed.length, failed };
}

// Earlier runs (up to 2 Dec 2026) built Transaction Status's unused states too. Figma left those nodes at
// 0,0 on whatever page was open, untagged, so re-runs never removed them. Only these exact
// frames, still at 0,0 and untagged, are removed: nothing anyone drew by hand.
const LEFTOVERS = new Set(["Toast", "Badge / 1 of 3", "Badge / Confirmed", "Badge / Failed"]);
// The plugin draws these pages whole, so anything on them it didn't tag is a leftover: older runs
// left half-built entries there when a build failed. Don't draw on these pages by hand.
const OWNED = new Set(["AI Elements", "Crypto Elements", "Forms", "Blocks", "Charts"]);
async function removeLeftovers() {
  let n = 0;
  for (const page of figma.root.children) {
    await page.loadAsync();
    for (const node of [...page.children]) {
      if (node.getPluginData(TAG) === "1") continue;
      if (OWNED.has(page.name) || (node.type === "FRAME" && LEFTOVERS.has(node.name) && node.x === 0 && node.y === 0)) { node.remove(); n++; }
    }
  }
  return n;
}

async function run() {
  await loadTokens();
  const leftovers = await removeLeftovers();
  // Work from a page the plugin owns, so anything a build leaves behind lands where the next run
  // clears it, never on the hand-made Cover, Foundations or Components.
  const home = figma.root.children.find((p) => p.name === "AI Elements");
  if (home) await figma.setCurrentPageAsync(home);
  const components = figma.root.children.find((p) => p.name === "Components");
  if (!components) throw new Error('No "Components" page. Run this in the hyuskui design file.');
  await components.loadAsync();

  const icons = await buildIcons(components);

  // Below the hand-made components, which the plugin never touches.
  for (const n of tagged(components)) n.remove();
  const bottom = components.children.reduce((m, n) => Math.max(m, n.y + n.height), 0);
  const ui = await buildSection(components, UI, "ui", bottom + 200);

  const aiPage = await pageNamed("AI Elements", icons.page);
  const ai = await buildSection(aiPage, AI, "examples/ai", 0, true);

  // Each page goes right after the one before it.
  const counts = { ui: ui.count, ai: ai.count };
  const failed = [...ui.failed, ...ai.failed];
  let prev = aiPage;
  for (const [key, title, entries, dir] of [
    ["crypto", "Crypto Elements", CRYPTO, "examples/crypto"],
    ["forms", "Forms", FORMS, "examples/form"],
    ["blocks", "Blocks", BLOCKS, "examples/blocks"],
    ["charts", "Charts", CHARTS, "examples/charts"],
  ]) {
    const page = await pageNamed(title, prev);
    const r = await buildSection(page, entries, dir, 0, key !== "blocks");
    counts[key] = r.count;
    failed.push(...r.failed);
    prev = page;
  }

  const msg = `hyuskui: ${icons.made} new icons, ${counts.ui} components, ${counts.ai} AI elements, ${counts.crypto} crypto elements, ` +
    `${counts.forms} forms, ${counts.blocks} blocks, ${counts.charts} charts` +
    (CREATED_TOKENS.length ? `; added variables ${CREATED_TOKENS.join(", ")}` : "") + (leftovers ? `; removed ${leftovers} stray nodes` : "") + (failed.length ? `, ${failed.length} failed` : "");
  if (failed.length) console.error(failed.join("\n"));
  figma.notify(msg, { timeout: 8000 });
  await figma.setCurrentPageAsync(aiPage);
  return { icons: icons.made, ...counts, created: CREATED_TOKENS, failed };
}

run().then((r) => figma.closePlugin(r.failed.length ? `Done with ${r.failed.length} failures; see the console.` : undefined))
  .catch((e) => figma.closePlugin(`hyuskui sync failed: ${e.message}`));
