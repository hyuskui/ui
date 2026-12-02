// Entry point. Lays the file out like shadcn/ui's community Figma kit: Cover, About the library,
// Foundations and Icons, then a divider and one docs page per component, and the same for AI
// Elements, Crypto Elements, Forms, Blocks and Charts. Safe to re-run: it replaces only what it drew.

// Drawn by hand in the file, on the Components page. The plugin never moves, redraws or deletes
// them; their pages show instances of them.
const HANDMADE = [
  { name: "Alert", file: "alert", desc: "A callout for a message that needs the user's attention." },
  { name: "Avatar", file: "avatar", desc: "An image for a person, with initials while it loads or if it fails." },
  { name: "Badge", file: "badge", desc: "A small label for a status or a count." },
  { name: "Button", file: "button", desc: "A button, or something that looks like one." },
  { name: "Card", file: "card", desc: "A surface with a header, content and footer." },
  { name: "Checkbox", file: "checkbox", desc: "A control to turn an option on or off." },
  { name: "Input", file: "input", desc: "A text field." },
  { name: "Switch", file: "switch", desc: "A control to switch a setting on or off." },
].map((e) => ({ ...e, handmade: true }));

const CHART_TYPES = [["area", "Area Charts"], ["bar", "Bar Charts"], ["line", "Line Charts"], ["pie", "Pie Charts"], ["radar", "Radar Charts"],
  ["radial", "Radial Charts"], ["tooltip", "Chart Tooltips"], ["orderbook", "Order Book"], ["portfolio", "Portfolio Chart"]];

const PAGE_TAG = "page"; // pluginData TAG on a page the plugin created and owns
// Pages older runs drew whole before they were tagged: owned too.
const LEGACY_OWNED = new Set(["AI Elements", "Crypto Elements", "Forms", "Blocks", "Charts"]);
// Real Figma dividers: a page named with only em dashes. Each needs its own name.
const divider = (i) => "—".repeat(3 + i);
const isDivider = (p) => p.isPageDivider === true || /^[—–*\s-]+$/.test(p.name);
// The plugin draws an owned page whole, so anything on it that isn't tagged is a leftover from a
// failed build. Components (hand-made masters), Icons and every page it didn't create are not owned.
const isOwned = (p) => !isDivider(p) && p.name !== "Components" && p.name !== "Icons" && (p.getPluginData(TAG) === PAGE_TAG || LEGACY_OWNED.has(p.name));

function tagged(page) {
  return page.children.filter((n) => n.getPluginData(TAG) === "1");
}

async function pageNamed(name, own = true) {
  let page = figma.root.children.find((p) => p.name === name && !isDivider(p));
  if (!page) {
    page = figma.createPage();
    page.name = name;
    if (own) page.setPluginData(TAG, PAGE_TAG);
  } else if (own && LEGACY_OWNED.has(name)) page.setPluginData(TAG, PAGE_TAG);
  await page.loadAsync();
  return page;
}

function dividerNamed(name) {
  let page = figma.root.children.find((p) => p.name === name);
  if (!page) {
    if (typeof figma.createPageDivider === "function") page = figma.createPageDivider(name);
    else { page = figma.createPage(); page.name = name; } // Figma draws an all-dash name as a divider
    try { page.setPluginData(TAG, PAGE_TAG); } catch (e) { /* dividers may not hold plugin data */ }
  }
  return page;
}

/** Moves `page` right after `prev` in the page list. */
function moveAfter(page, prev) {
  const kids = figma.root.children;
  if (kids.indexOf(page) === kids.indexOf(prev) + 1) return;
  // Moving a page forward is ambiguous (is the index counted before or after taking it out?), so
  // send it to the end first; from there, inserting after `prev` means the same either way.
  if (kids.indexOf(page) < kids.indexOf(prev)) figma.root.appendChild(page);
  figma.root.insertChild(figma.root.children.indexOf(prev) + 1, page);
}

async function buildIcons() {
  const page = await pageNamed("Icons", false);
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
    comp.x = 240 + (i % 16) * 56; comp.y = 80 + Math.floor(i / 16) * 56;
    ICON_COMPONENTS[name] = comp;
    i++;
  }
  if (!page.children.some((n) => n.type === "TEXT" && n.name === "Icons")) {
    const t = text("Icons", { s: 20, wt: "SemiBold" });
    page.appendChild(t);
    t.setPluginData(TAG, "1");
  }
  return { page, made, total: i };
}

// Earlier runs (up to 2 Dec 2026) built Transaction Status's unused states too. Figma left those nodes at
// 0,0 on whatever page was open, untagged, so re-runs never removed them. Only these exact
// frames, still at 0,0 and untagged, are removed: nothing anyone drew by hand.
const LEFTOVERS = new Set(["Toast", "Badge / 1 of 3", "Badge / Confirmed", "Badge / Failed"]);
async function removeLeftovers(planned) {
  let n = 0;
  for (const page of figma.root.children) {
    if (isDivider(page)) continue;
    await page.loadAsync();
    // A generated page that is no longer planned isn't wiped here: the stale-page rule in run()
    // keeps it if anything on it is hand-made.
    const owned = isOwned(page) && planned.has(page.name);
    for (const node of [...page.children]) {
      if (node.getPluginData(TAG) === "1") continue;
      if (owned || (node.type === "FRAME" && LEFTOVERS.has(node.name) && node.x === 0 && node.y === 0)) { node.remove(); n++; }
    }
  }
  return n;
}

/** The hand-made master for `name` on the Components page: an untagged component set or component. */
function findMaster(components, name) {
  const want = name.toLowerCase();
  return components.findAll((n) => n.getPluginData(TAG) !== "1" && n.name.trim().toLowerCase() === want &&
    (n.type === "COMPONENT_SET" || (n.type === "COMPONENT" && (!n.parent || n.parent.type !== "COMPONENT_SET"))))[0] || null;
}

/** Every page in order after Foundations: [name, draw(page) or null, kind]. */
function plan(components) {
  const used = new Set(["Cover", "About the library", "Foundations", "Icons", "Components"]);
  const unique = (name, section) => { const n = used.has(name) ? `${name} (${section})` : name; used.add(n); return n; };
  const out = [];
  let d = 0;
  const section = (first, draw) => { out.push([divider(d++), null, "divider"]); out.push([first, draw, "page"]); };

  section("Components", null);
  for (const e of [...UI, ...HANDMADE].sort((a, b) => a.name.localeCompare(b.name)))
    out.push([unique(e.name, "Components"), (p) => componentPage(p, e, e.handmade ? findMaster(components, e.name) : null), "page", e]);

  const elements = (title, entries, dir, path, desc) => {
    const names = entries.map((e) => unique(e.name, title));
    section(title, (p) => indexPage(p, { title, desc, url: `${SITE}/docs/${path}`, items: entries.map((e, i) => [names[i], e.desc]) }));
    entries.forEach((e, i) => out.push([names[i], (p) => elementPage(p, e, dir, `${SITE}/docs/${path}/${slugOf(e.file)}`), "page", e]));
  };
  elements("AI Elements", AI, "examples/ai", "ai-elements", "Patterns for agent and chat interfaces, each in the state its demo ends on.");
  elements("Crypto Elements", CRYPTO, "examples/crypto", "crypto-elements", "Patterns for wallets, swaps, bridges and DeFi positions.");

  section("Forms", (p) => sectionPage(p, { title: "Forms", url: `${SITE}/docs/forms`, entries: FORMS, dir: "examples/form",
    desc: "Form state, validation and async actions, built on Field and Input. Demos that show a validation error are component sets with State=Default and State=Error." }));
  section("Blocks", (p) => sectionPage(p, { title: "Blocks", url: `${SITE}/blocks`, entries: BLOCKS, dir: "examples/blocks", bare: true,
    desc: "Whole screens at the site's preview size, 1336 × 800. Images are placeholder rectangles filled with muted." }));

  const types = CHART_TYPES.map(([type, title]) => [type, unique(title, "Charts"), CHARTS.filter((c) => c.file.split("_")[0] === type)]).filter((t) => t[2].length);
  const other = CHARTS.filter((c) => !types.some((t) => t[2].includes(c)));
  if (other.length) throw new Error(`Charts without a type page: ${other.map((c) => c.file).join(", ")}`);
  section("Charts", (p) => indexPage(p, { title: "Charts", url: `${SITE}/charts`, desc: "Charts drawn natively in GPUI, filled with chart/1 to chart/5.",
    items: types.map(([, name, list]) => [name, `${list.length} charts`]) }));
  for (const [type, name, list] of types)
    out.push([name, (p) => sectionPage(p, { title: name, url: `${SITE}/charts/${type}`, entries: list, dir: "examples/charts",
      desc: `The ${name.toLowerCase()} from the /charts gallery.` }), "page"]);
  return out;
}

async function run() {
  const started = Date.now();
  await loadTokens();
  const root = figma.root;
  const components = root.children.find((p) => p.name === "Components" && !isDivider(p));
  if (!components) throw new Error('No "Components" page. Run this in the hyuskui design file.');
  const items = plan(components);
  const leftovers = await removeLeftovers(new Set(["About the library", "AI Elements", ...items.map((it) => it[0])]));
  await components.loadAsync();
  // The old generated components went below the hand-made ones; their pages replace them.
  for (const n of tagged(components)) n.remove();
  const missing = HANDMADE.filter((e) => !findMaster(components, e.name)).map((e) => e.name);

  // Work from a page the plugin owns, so anything a build leaves behind lands where the next run
  // clears it, never on the hand-made Cover, Foundations or Components.
  const home = await pageNamed("AI Elements");
  await figma.setCurrentPageAsync(home);

  const icons = await buildIcons();
  const about = await pageNamed("About the library");
  const pages = [];
  for (const [name, draw, kind] of items)
    pages.push(kind === "divider" ? dividerNamed(name) : name === "Components" ? components : await pageNamed(name));

  // Order: Cover, About the library, Foundations, Icons, then the sections.
  const cover = root.children.find((p) => p.name === "Cover");
  const foundations = root.children.find((p) => p.name === "Foundations");
  if (cover) moveAfter(about, cover);
  let prev = foundations || about;
  for (const p of [icons.page, ...pages]) { moveAfter(p, prev); prev = p; }

  const failed = [];
  const draw = (page, fn, label) => {
    for (const n of tagged(page)) n.remove();
    // Figma keeps every node made on the open page; a build that throws halfway would leave its
    // parts there, untagged, for good.
    const before = new Set([...figma.currentPage.children, ...page.children]);
    try { fn(page); return true; }
    catch (e) {
      failed.push(`${label}: ${e.message}`);
      for (const p of new Set([figma.currentPage, page])) for (const n of [...p.children]) if (!before.has(n) && n.getPluginData(TAG) !== "1") n.remove();
      return false;
    }
  };
  draw(about, aboutPage, "About the library");
  let drawn = 0;
  items.forEach(([name, fn], i) => { if (fn && draw(pages[i], fn, name)) drawn++; });

  // Generated pages no longer in the plan (a component that left the registry, say). A page is
  // removed only if everything on it is the plugin's own; anything else is kept and reported.
  const keep = new Set([...pages, about, icons.page, home]);
  const stale = [];
  let removed = 0;
  for (const p of [...root.children]) {
    if (keep.has(p) || p === figma.currentPage || p.getPluginData(TAG) !== PAGE_TAG) continue;
    if (!isDivider(p)) await p.loadAsync();
    if ((p.children || []).every((n) => n.getPluginData(TAG) === "1")) { p.remove(); removed++; } else stale.push(p.name);
  }

  const vars = `palette ${VARS_ADDED.palette} new, ${VARS_ADDED.aliased} aliased, spacing ${VARS_ADDED.spacing}, radius ${VARS_ADDED.radius}, typography ${VARS_ADDED.typography}`;
  const msg = `hyuskui: ${icons.made} new icons, ${drawn} pages drawn in ${Math.round((Date.now() - started) / 1000)} s; variables: ${vars}` +
    (missing.length ? `; no hand-made master found on Components for ${missing.join(", ")}` : "") +
    (CREATED_TOKENS.length ? `; added ${CREATED_TOKENS.join(", ")}` : "") + (leftovers ? `; removed ${leftovers} stray nodes` : "") +
    (removed ? `; removed ${removed} old pages` : "") + (stale.length ? `; kept old pages with hand-made work: ${stale.join(", ")}` : "") +
    (failed.length ? `, ${failed.length} failed` : "");
  if (failed.length) console.error(failed.join("\n"));
  figma.notify(msg, { timeout: 8000 });
  await figma.setCurrentPageAsync(about);
  return { icons: icons.made, drawn, created: CREATED_TOKENS, failed, stale };
}

// figma.command is the menu entry picked: "sync", "base:<name>", or "" when run without the menu.
const command = figma.command || "sync";
if (command.startsWith("base:")) {
  const base = command.slice("base:".length);
  const name = base.charAt(0).toUpperCase() + base.slice(1);
  applyBase(base)
    .then((n) => figma.closePlugin(`Base color: ${name}. Set ${n} colors in Theme / Light and Theme / Dark, and their tints.`))
    .catch((e) => figma.closePlugin(`hyuskui base color failed: ${e.message}`));
} else {
  run().then((r) => figma.closePlugin(r.failed.length ? `Done with ${r.failed.length} failures; see the console.` : undefined))
    .catch((e) => figma.closePlugin(`hyuskui sync failed: ${e.message}`));
}
