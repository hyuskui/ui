# hyuskui sync (Figma plugin)

Draws the registry into the hyuskui design file, organized like the shadcn/ui community kit
("shadcn/ui components with variables & Tailwind classes"). The plugin runs inside Figma, so it
doesn't use any Figma MCP or API calls.

## Pages

In order:

1. **Cover**, **Foundations**: hand-made, never touched.
2. **About the library**: what hyuskui is, how the variables are organized, how light and dark
   work, and links to ui.hyuskui.com.
3. **Icons**: every icon in `registry/icons.rs` as `Icon/<name>` components, stroked with
   `foreground`. Existing icon components are kept, so their instances stay linked.
4. **Create**: ui.hyuskui.com/create's preview (`registry/examples/create/dashboard.rs`) as it
   opens, bound to the theme variables like everything else. Its stat tiles, savings panels, icon
   tiles and balance box are `muted`, which is where a base color shows, so it's the page to
   look at after re-theming. The hyuskui create plugin opens it after Apply.
5. A divider, then **Components**: the hand-made Button, Badge, Input, Checkbox, Switch, Avatar,
   Card and Alert masters. The plugin never moves, redraws or deletes them.
6. One page per `registry/ui` component, A to Z (65; `onchain.rs` renders nothing). Each page is
   one white docs frame:
   - the title, a one-line description, and a "View on hyuskui" link to
     `ui.hyuskui.com/docs/components/<slug>`;
   - **Components**: the variants in a dashed grid, one row per variant. A second property, if a
     component set has one, becomes the columns;
   - **Examples**: one section per `registry/examples/<name>/*.rs`, with the title and first
     paragraph of the file's `//!` comment, its path, and a preview box. The preview is an
     instance of the variant whose name matches the example (`destructive.rs` shows
     `Variant=Destructive`), or else the first variant. It isn't a drawing of that example.
   - For the 8 hand-made components, the grid and previews are instances of the masters on the
     Components page, with a note saying so.
6. A divider, **AI Elements** (an index), then one page per pattern in `registry/examples/ai`.
7. A divider, **Crypto Elements** (an index), then one page per pattern in
   `registry/examples/crypto`.
8. A divider, **Forms**: one page with all 14 demos. Demos that show a validation error are
   component sets with `State=Default` and `State=Error`.
9. A divider, **Blocks**: one page with all 29 blocks at the site's preview size, 1336 × 800.
   Images are placeholder rectangles filled with `muted`.
10. A divider, **Charts** (an index), then one page per chart type, as on `/charts/<type>`: Area,
    Bar, Line, Pie, Radar, Radial, Chart Tooltips, Order Book and Portfolio Chart.

Dividers are real Figma page dividers (names of em dashes only), so they carry no label. Each
section's first page (Components, AI Elements, …) is its label. Where a pattern's name is already
a component's page, the pattern's page gets the section in brackets, e.g. "Message (AI Elements)".

## Variables

| Collection | What's in it |
| --- | --- |
| Palette | Tailwind 4.3.3's colors, 50 to 950, for the base colors and accents ui.hyuskui.com/create offers, plus `white` and `black` (288). Values are in `src/palette.js`; `build.mjs` checks them against `apps/www/src/lib/palettes.ts`. |
| Theme / Light, Theme / Dark | theme.rs's tokens, `chart/1` to `chart/5`, `market/up`, `market/down`, `send` and the `tint/<token>/<pct>` variables. A color that is exactly a palette color (same 8-bit RGB, fully opaque) is an alias to it; dark `border` and `input` are translucent and stay raw. |
| Radius | The file's own names and values. The plugin adds only theme.rs steps that no variable has yet (2xl, 3xl, 4xl, and xl if nothing is 14px). |
| Spacing | Tailwind's spacing scale in px: `spacing/4` is 16, `spacing/0_5` is 2, `spacing/px` is 1. |
| Typography | `font-size/<step>` and `line-height/<step>` from `xs` to `9xl`, and `font-weight/thin` to `black`. |

The file is on Figma's Starter plan, which allows one mode per collection, so light and dark are
two collections with the same variable names. Everything is bound to Theme / Light. Figma rejects
`.` in variable names, so 0.5 is spelled `0_5`.

If `Theme / Light` lacks `chart/1` to `chart/5`, `market/up`, `market/down` or `send`, the plugin
adds them to both theme collections, with values from `registry/ui/chart.rs`. Every color is bound
to a variable and every theme radius to a `Radius` variable, so changing a token updates
everything the plugin drew.

## Run it

1. Open the hyuskui design file in the **Figma desktop app**. Development plugins don't run in the
   browser.
2. Go to Plugins → Development → Import plugin from manifest…, and pick
   `tools/figma-sync/manifest.json`.
3. Go to Plugins → Development → hyuskui sync.

A run ends on About the library and lists what it added in the closing notification.

## Re-running

The plugin tags what it draws: nodes with plugin data `hyuskui-sync = "1"`, and the pages it
creates with `hyuskui-sync = "page"`. A run:

- replaces its tagged nodes on every page it draws;
- on the pages it owns (the ones it created, plus AI Elements, Crypto Elements, Forms, Blocks and
  Charts from older runs), also removes anything untagged. Don't draw by hand on them; use Cover,
  Foundations or Components;
- on Components, removes only its tagged nodes, which were the old generated components;
- removes a page it created that is no longer needed, but only if everything on it is tagged.
  Otherwise it keeps the page and names it in the notification;
- adds only missing variables and sets the same values again.

Instances of generated components that you placed elsewhere will detach, because their main
components are rebuilt. Instances of icons and of the hand-made masters stay linked.

## Editing

`code.js` is generated. Edit `src/` instead, then rebuild and check:

```sh
node tools/figma-sync/build.mjs      # registry/icons.rs, registry/examples, src/*.js -> code.js
node tools/figma-sync/test/mock.mjs  # runs code.js against a strict stand-in for the Figma API
```

The mock runs the plugin twice on the same file, once with the chart and market variables there
and once without. It fails if:

- a fill or stroke isn't bound to a variable, or a Radius value is drawn as pixels;
- a registry file has no component, or a `registry/ui` component has no page or the wrong number
  of examples;
- two pages share a name, or the page order is off;
- a hand-made stand-in is moved, redrawn or deleted, or isn't shown by instances on its page;
- a palette alias doesn't resolve to the color it replaced, or a tint differs from its token;
- a variable name has a `.`;
- an untagged node is left on any page;
- the second run changes the pages or the variable counts.

Add `--only "Charts"` to limit the per-section component checks to one section.

- `src/palette.js`: the Tailwind palette.
- `src/vars.js`: the Palette, Spacing, Radius and Typography collections, and the theme aliases.
- `src/dsl.js`: the layout helpers (`row`, `col`, `text`, `icon`, `button`, `menu`, …) and the
  chart primitives (`plot`, `chartTooltip`, `chartLegend`, `trace`, `shape`, `slice`, `polygon`).
- `src/ui.js`: one entry per generated component. An entry with `variants` becomes a component
  set, e.g. `"State=Open"`.
- `src/ai.js`, `src/crypto.js`, `src/forms.js`, `src/blocks.js` and `src/charts.js`: one entry
  per pattern, demo, block or chart. The build joins all of `src/` into one scope, so each of
  these files keeps its helpers inside one `const NAME = (() => { … })()`.
- `src/docs.js`: the docs frame, variant grid, example sections and index and About pages.
- `src/main.js`: the page plan, page order, ownership and cleanup.
