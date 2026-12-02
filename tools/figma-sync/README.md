# hyuskui sync (Figma plugin)

Draws the rest of the registry into the hyuskui design file. The plugin runs inside Figma, so it
doesn't use any Figma MCP or API calls.

- **Icons** page: every icon in `registry/icons.rs` (167 Lucide icons and 4 brand marks today) as
  `Icon/<name>` components. Lucide strokes and brand-mark fills are bound to `foreground`.
- **Components** page: the 57 `registry/ui` components the file was missing. They go below the
  hand-made Button, Badge, Input, Checkbox, Switch, Avatar, Card and Alert, which the plugin never
  touches. `registry/ui/onchain.rs` isn't drawn: it holds address and amount helpers and renders
  nothing.
- **AI Elements** page: the 21 patterns from `registry/examples/ai`, each in the state its demo
  ends on.
- **Crypto Elements** page: the 17 patterns from `registry/examples/crypto`.
- **Forms** page: the 14 demos from `registry/examples/form`. Demos that show a validation error
  are component sets with `State=Default` and `State=Error`.
- **Blocks** page: the 29 blocks from `registry/examples/blocks` (crypto-01 to 03, login-01 to 05,
  signup-01 to 05, sidebar-01 to 16). Each is one frame at the site's preview size, 1336 × 800.
  Images are placeholder rectangles filled with `muted`.
- **Charts** page: the 70 charts from `registry/examples/charts`. Bars are rectangles and lines,
  areas, pies and radars are vectors, filled with `chart/1` to `chart/5`.

Every colour is bound to a variable in `Theme / Light`, and every theme radius is bound to a
variable in `Radius`, so changing a token updates everything the plugin drew. Fixed pixel radii from
the source, such as the checkbox's 4px, stay numbers. Each component's description links to its
source file.

`theme.rs` has no chart or market colours, so if `Theme / Light` lacks `chart/1` to `chart/5`,
`market/up` or `market/down`, the plugin adds them to `Theme / Light` and `Theme / Dark`. It takes
their values from `registry/ui/chart.rs` (`chart_colors`, `market_up`, `market_down`) and lists
what it added in the closing notification.

## Run it

1. Open the hyuskui design file in the **Figma desktop app**. Development plugins don't run in the
   browser.
2. Go to Plugins → Development → Import plugin from manifest…, and pick
   `tools/figma-sync/manifest.json`.
3. Go to Plugins → Development → hyuskui sync.

A run takes a few seconds, then opens the AI Elements page.

## Re-running

The plugin tags what it draws and replaces only those nodes, so you can run it again after
changing `src/` or `registry/icons.rs`. Existing icon components are kept, so instances stay
linked. Instances of the other generated components that you placed elsewhere will detach, because
their main components are rebuilt.

## Editing

`code.js` is generated. Edit `src/` instead, then rebuild and check:

```sh
node tools/figma-sync/build.mjs      # registry/icons.rs + src/*.js -> code.js
node tools/figma-sync/test/mock.mjs  # runs code.js against a strict stand-in for the Figma API
```

The mock runs the plugin twice: once with the chart and market variables in the file, and once
without them. It fails if any fill or stroke isn't bound to a variable, or if a new page uses a
pixel radius that a `Radius` variable should provide. It also fails unless each generated page has
exactly one entry per `.rs` file in its registry folder. Add `--only "Charts"` to limit the
per-page checks to one page.

- `src/dsl.js` holds the layout helpers (`row`, `col`, `text`, `icon`, `button`, `menu`, …) and the
  chart primitives: `plot` (registry/ui/chart.rs's Chart, with its Recharts scale, curves, insets
  and axes), `chartTooltip`, `chartLegend`, `trace`, `shape`, `slice` and `polygon`.
- `src/ui.js` holds one entry per component.
- `src/ai.js`, `src/crypto.js`, `src/forms.js`, `src/blocks.js` and `src/charts.js` hold one entry
  per pattern, demo, block or chart. The build joins all of `src/` into one scope, so each of
  these files keeps its helpers inside one `const NAME = (() => { … })()`.
- An entry with `variants` becomes a component set, e.g. `"State=Open"`.

## Pages the plugin owns

AI Elements, Crypto Elements, Forms, Blocks and Charts are drawn whole by the plugin. A run removes
anything on them that it didn't draw, so don't add hand-made work to those pages; put it on
Cover, Foundations or Components instead.
