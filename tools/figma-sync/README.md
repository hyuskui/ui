# hyuskui sync (Figma plugin)

Draws the rest of the registry into the hyuskui design file. The plugin runs inside Figma, so it
doesn't use any Figma MCP or API calls.

- **Icons** page: every Lucide icon (119 today) from `registry/icons.rs` as `Icon/<name>` components. Their
  strokes are bound to `foreground`.
- **Components** page: the 57 `registry/ui` components the file was missing. They go below the
  hand-made Button, Badge, Input, Checkbox, Switch, Avatar, Card and Alert, which the plugin never
  touches.
- **AI Elements** page: the 21 patterns from `registry/examples/ai`, each in the state its demo
  ends on.
- **Crypto Elements** page: the 17 patterns from `registry/examples/crypto`. Patterns with more
  than one state (Wallet Connect, Token Picker, Transaction Status) are component sets.

Every colour is bound to a variable in `Theme / Light` and every radius to a variable in `Radius`,
so changing a token updates everything the plugin drew. Each component's description links to its
source file.

## Run it

1. Open the hyuskui design file in the **Figma desktop app**. Development plugins don't run in the
   browser.
2. Go to Plugins → Development → Import plugin from manifest…, and pick
   `tools/figma-sync/manifest.json`.
3. Go to Plugins → Development → hyuskui sync.

A run takes a few seconds, then opens the AI Elements page. Crypto Elements is the page after it.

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

- `src/dsl.js` holds the layout helpers (`row`, `col`, `text`, `icon`, `button`, `menu`, …).
- `src/ui.js` holds one entry per component.
- `src/ai.js` holds one entry per AI pattern.
- `src/crypto.js` holds one entry per crypto pattern.
- An entry with `variants` becomes a component set, e.g. `"State=Open"`.
