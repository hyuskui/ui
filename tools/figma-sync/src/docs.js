// Docs-style page frames, laid out like the pages of shadcn/ui's community Figma kit: a white
// frame with the title, a one-line description and a "View on hyuskui" link, then the component's
// variant grid in a dashed frame, then its examples, each in a white bordered preview box.

const SITE = "https://ui.hyuskui.com";
const DOC_W = 1280; // narrowest docs frame; wider content widens it
const DOC_PAD = 64;
const slugOf = (file) => file.replaceAll("_", "-");

/** Text that opens `url` when clicked. */
function linkText(str, url, o = {}) {
  const t = text(str, o);
  t.hyperlink = { type: "URL", value: url };
  return t;
}

function viewButton(url) {
  return row({ name: "View on hyuskui", h: 32, p: [0, 12], gap: 6, fill: "background", stroke: "border", r: "radius-md", effects: SHADOW_SM }, [
    linkText("View on hyuskui", url, { s: 14, wt: "Medium" }), icon("ARROW_UP_RIGHT", 16)]);
}

const h2 = (str) => text(str, { s: 24, wt: "SemiBold", name: str });
const para = (str, o = {}) => text(str, { s: 14, c: "muted_foreground", w: 760, lh: 22, ...o });

/** The white bordered box the docs draw every example in, with `node` centered. */
function previewBox(node, o = {}) {
  return col({ name: `Preview / ${node ? node.name : "empty"}`, w: "fill", p: o.p ?? 48, gap: 8, align: "center", justify: "center", fill: "background", stroke: "border", r: "radius-md" },
    [node || text("Nothing to show: see the note above.", { s: 14, c: "muted_foreground" })]);
}

/** A named example: title, description line, source path and its preview. */
function exampleSection(title, desc, source, node, o = {}) {
  return col({ name: `Example / ${title}`, w: "fill", gap: 8 }, [
    text(title, { s: 18, wt: "SemiBold" }),
    desc ? para(desc) : null,
    source ? text(source, { s: 12, mono: true, c: "muted_foreground" }) : null,
    o.bare ? node : previewBox(node, o),
  ].filter(Boolean));
}

/**
 * The whole page: one docs frame at 0,0 on `page`, tagged. `key` ("ui/accordion") lets checks find
 * which registry file a page documents.
 */
function docsFrame(page, { title, desc, url, key, kids }) {
  const inner = Math.max(DOC_W - 2 * DOC_PAD, ...kids.map((k) => k.width));
  const header = row({ name: "Header", w: "fill", align: "start", gap: 24 }, [
    col({ name: "Title", gap: 8 }, [text(title, { s: 36, wt: "SemiBold", ls: -0.5 }), desc ? text(desc, { s: 16, c: "muted_foreground", w: 760, lh: 24 }) : null].filter(Boolean)),
    spacer(),
    url ? viewButton(url) : null,
  ].filter(Boolean));
  const f = col({ name: `Docs / ${title}`, w: inner + 2 * DOC_PAD, p: DOC_PAD, gap: 32, fill: "background" }, [header, ...kids]);
  page.appendChild(f);
  f.x = 0; f.y = 0;
  f.setPluginData(TAG, "1");
  if (key) f.setPluginData("key", key);
  return f;
}

/** "A=x, B=y" -> [["A", "x"], ["B", "y"]] */
const variantProps = (name) => name.split(",").map((s) => s.split("=").map((x) => x.trim())).filter((p) => p.length === 2);

/**
 * The labelled variant grid in a dashed frame: row labels on the left, column headers on top when
 * there is a second axis (the last property). `cells` are [{ name: "State=Open", node }]. When `set`
 * is given the nodes are its variants and stay inside it (a component set holds only components),
 * so the labels sit beside it in the grid frame.
 */
function variantGrid(cells, set) {
  const PADG = 32, GAP = 32;
  const g = box("N", { name: "Variants", fill: "background", stroke: "border", dashed: true, r: "radius-md" });
  const props = cells.map((c) => variantProps(c.name));
  const n = Math.max(0, ...props.map((p) => p.length));
  const rowKey = (p) => (n <= 1 ? (p[0] ? p[0][1] : "Default") : p.slice(0, -1).map((x) => x[1]).join(", "));
  const colKey = (p) => (n <= 1 ? "" : (p[p.length - 1] || ["", ""])[1]);
  const rows = [], cols = [];
  for (const p of props) {
    if (!rows.includes(rowKey(p))) rows.push(rowKey(p));
    if (!cols.includes(colKey(p))) cols.push(colKey(p));
  }
  const labels = rows.map((r) => text(r, { s: 14, wt: "Medium", c: "muted_foreground", name: `Row / ${r}` }));
  const heads = cols.length > 1 ? cols.map((c) => text(c, { s: 14, wt: "Medium", c: "muted_foreground", name: `Column / ${c}` })) : [];
  for (const t of [...labels, ...heads]) g.appendChild(t);
  const labelW = Math.max(0, ...labels.map((l) => l.width));
  const headH = heads.length ? Math.max(...heads.map((h) => h.height)) + 16 : 0;
  const colW = cols.map((c, ci) => Math.max(1, heads[ci] ? heads[ci].width : 0, ...cells.filter((_, i) => colKey(props[i]) === c).map((x) => x.node.width)));
  const rowH = rows.map((r) => Math.max(1, ...cells.filter((_, i) => rowKey(props[i]) === r).map((x) => x.node.height)));
  const colX = [], rowY = [];
  colW.reduce((x, w, i) => { colX[i] = x; return x + w + GAP; }, 0);
  rowH.reduce((y, h, i) => { rowY[i] = y; return y + h + GAP; }, 0);
  const totalW = colX[cols.length - 1] + colW[cols.length - 1];
  const totalH = rowY[rows.length - 1] + rowH[rows.length - 1];
  const x0 = PADG + (labelW ? labelW + GAP : 0), y0 = PADG + headH;
  if (set) { g.appendChild(set); set.x = x0; set.y = y0; }
  cells.forEach((c, i) => {
    const ci = cols.indexOf(colKey(props[i])), ri = rows.indexOf(rowKey(props[i]));
    if (!set) g.appendChild(c.node);
    c.node.x = (set ? 0 : x0) + colX[ci];
    c.node.y = (set ? 0 : y0) + rowY[ri];
  });
  if (set) set.resize(totalW, totalH);
  labels.forEach((l, ri) => { l.x = PADG; l.y = y0 + rowY[ri] + Math.max(0, (rowH[ri] - l.height) / 2); });
  heads.forEach((h, ci) => { h.x = x0 + colX[ci]; h.y = PADG; });
  g.resize(x0 + totalW + PADG, y0 + totalH + PADG);
  return g;
}

/** The registry entry as a component, or a component set of its variants. */
function makeComponent(entry, dir, o = {}) {
  let node, comps;
  if (entry.variants) {
    comps = Object.entries(entry.variants).map(([variant, build]) => {
      const c = figma.createComponentFromNode(build());
      c.name = variant;
      return c;
    });
    node = figma.combineAsVariants(comps, figma.currentPage);
    if (o.row) {
      node.layoutMode = "HORIZONTAL";
      node.itemSpacing = 32;
      node.paddingTop = node.paddingBottom = node.paddingLeft = node.paddingRight = 24;
      node.counterAxisAlignItems = "MIN";
      node.layoutSizingHorizontal = "HUG";
      node.layoutSizingVertical = "HUG";
      node.strokes = [paint("border")];
      node.dashPattern = [6, 4];
      setRadius(node, "radius-md");
    }
  } else {
    node = figma.createComponentFromNode(entry.build());
    comps = [node];
  }
  node.name = entry.name;
  node.description = `${entry.desc}\n\nSource: registry/${dir}/${entry.file}.rs · ${SITE}`;
  return { node, comps };
}

/** The variant of `comps` an example is most likely about, by name; the first one otherwise. */
function pickVariant(comps, file) {
  const norm = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
  const f = norm(file);
  const values = comps.map((c) => variantProps(c.name).map((p) => norm(p[1])));
  let i = values.findIndex((vs) => vs.includes(f));
  if (i < 0) i = values.findIndex((vs) => vs.some((v) => v.length > 2 && v !== "default" && f.includes(v)));
  return comps[i < 0 ? 0 : i];
}

/** A component's page: header, variant grid, examples. `master` is a hand-made component or set. */
function componentPage(page, entry, master) {
  const kids = [h2("Components"), text(entry.name, { s: 16, wt: "Medium" })];
  let comps = [];
  if (entry.handmade) {
    kids.push(para(master
      ? "Hand-made in Figma. The master lives on the Components page; the cells and previews here are instances of it, so edit it there."
      : `Hand-made in Figma, on the Components page. No component named "${entry.name}" was found there to show here.`, { c: "foreground" }));
    if (master) {
      const isSet = master.type === "COMPONENT_SET";
      comps = isSet ? master.children.filter((c) => c.type === "COMPONENT") : [master];
      if (comps.length) kids.push(variantGrid(comps.map((c) => ({ name: isSet ? c.name : "Default", node: c.createInstance() }))));
    }
  } else {
    const made = makeComponent(entry, "ui");
    comps = made.comps;
    kids.push(variantGrid(comps.map((c) => ({ name: entry.variants ? c.name : "Default", node: c })), entry.variants ? made.node : null));
  }
  const examples = EXAMPLES[entry.file] || [];
  if (examples.length) {
    kids.push(hr(), h2("Examples"));
    for (const e of examples) kids.push(exampleSection(e.title, e.desc, `registry/examples/${e.path}`, comps.length ? pickVariant(comps, e.file).createInstance() : null));
  }
  docsFrame(page, { title: entry.name, desc: entry.desc, url: `${SITE}/docs/components/${slugOf(entry.file)}`, key: `ui/${entry.file}`, kids });
}

/** A page with one docs frame holding several entries, each in its preview box (blocks bare). */
function sectionPage(page, { title, desc, url, key, entries, dir, bare }) {
  const kids = [];
  entries.forEach((entry, i) => {
    if (i) kids.push(hr());
    const { node } = makeComponent(entry, dir, { row: true });
    kids.push(exampleSection(entry.name, entry.desc, `registry/${dir}/${entry.file}.rs`, node, { bare }));
  });
  docsFrame(page, { title, desc, url, key, kids });
}

/** One AI or Crypto Element on its own page, in its preview box. */
function elementPage(page, entry, dir, url) {
  const { node } = makeComponent(entry, dir, { row: true });
  docsFrame(page, { title: entry.name, desc: entry.desc, url, key: `${dir}/${entry.file}`,
    kids: [h2("Preview"), text(`registry/${dir}/${entry.file}.rs`, { s: 12, mono: true, c: "muted_foreground" }), previewBox(node)] });
}

/** A section's first page: what's in it, one line per page. */
function indexPage(page, { title, desc, url, items }) {
  docsFrame(page, { title, desc, url, kids: [
    h2(`${items.length} pages`),
    ...items.map(([name, line]) => col({ name: `Item / ${name}`, gap: 4 }, [text(name, { s: 16, wt: "Medium" }), line ? para(line) : null].filter(Boolean))),
  ] });
}

/** About the library, written for hyuskui. */
function aboutPage(page) {
  const link = (label, path) => linkText(label, SITE + path, { s: 14, c: "primary", under: true });
  const block = (title, lines) => col({ name: title, gap: 12, w: "fill" }, [h2(title), ...lines]);
  docsFrame(page, {
    title: "About the library",
    desc: "hyuskui is shadcn/ui for GPUI, the Rust UI framework behind Zed. This file is its design kit.",
    url: SITE,
    kids: [
      block("What it is", [
        para("hyuskui is a set of copy-and-own components for GPUI apps, written in Rust. It isn't a dependency: `cargo hyuskui add button` copies the component's source into your app, and from then on the code is yours to read and change.", { c: "foreground" }),
        para("Each component has a page here, as on the docs site: its variants in a labelled grid, then the examples from registry/examples, with the description each example's source gives it."),
      ]),
      block("How the variables are organized", [
        para("Palette: Tailwind's colors, 50 to 950, for the base colors and accents ui.hyuskui.com/create offers (neutral, stone, zinc, mauve, olive, mist, taupe, gray, slate, and amber to yellow), plus white and black."),
        para("Theme / Light and Theme / Dark: the semantic colors from registry/theme.rs (background, foreground, primary, muted, border and the rest). A theme color that is exactly a palette color is an alias to it, so you can see which shade it uses."),
        para("Radius: the corner scale theme.rs derives from its 10px radius. Spacing: Tailwind's spacing scale in pixels; spacing/4 is 16px, and spacing/0_5 is 2px because Figma names can't contain dots. Typography: Tailwind's font sizes with their line heights, and font weights."),
        para("tint/<token>/<percent> variables are a theme color at lower opacity. Figma ignores a paint's own opacity once its color is a variable, so the opacity lives in the variable."),
      ]),
      block("Light and dark", [
        para("The file is on Figma's Starter plan, which allows one mode per collection. So instead of one collection with a Light and a Dark mode, there are two collections with the same variable names: Theme / Light and Theme / Dark. Everything in the file is bound to Theme / Light; Foundations shows both side by side. In code they are Theme::light() and Theme::dark()."),
      ]),
      block("Links", [link("ui.hyuskui.com", "/"), link("Components", "/docs/components"), link("Theming", "/docs/theming"), link("Figma", "/docs/figma"), link("Create a theme", "/create")]),
    ],
  });
}
