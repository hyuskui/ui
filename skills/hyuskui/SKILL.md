---
name: hyuskui
description: Build GPUI (Zed's Rust UI framework) interfaces with hyuskui components. Use when adding, using, styling or theming hyuskui components in a Rust GPUI app, when running the hyuskui CLI (init, add, list, diff), or when a project has src/theme.rs and src/ui/mod.rs from hyuskui.
---

# hyuskui

hyuskui is a set of copy-paste UI components for GPUI, in the spirit of shadcn/ui. The CLI copies each component's Rust source into the user's project. The code is then theirs to read and edit. There is no hyuskui library dependency to upgrade.

Docs: https://ui.hyuskui.com/docs. Every component's source, API and examples: `https://ui.hyuskui.com/r/<name>.json`.

## Project context

Before writing UI code, check the project:

1. `Cargo.toml` depends on `gpui` and `gpui_platform` from git, pinned to the Zed commit hyuskui is tested against:
   ```toml
   gpui = { git = "https://github.com/zed-industries/zed", rev = "{{zed_rev}}" }
   gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "{{zed_rev}}" }
   ```
   `rust-toolchain.toml` pins the Rust version Zed builds with (`channel = "1.100.0"`). The crates.io release of GPUI is older, and the components don't build against it.
2. `src/theme.rs` holds the design tokens. `theme::init(cx)` must run once at startup, before the first window opens.
3. `src/ui/mod.rs` declares one `pub mod` per installed component. Read it to see what's installed. Don't assume a component exists.
4. `main.rs` (or `lib.rs`) declares `mod theme;` and `mod ui;`.

If `src/theme.rs` is missing, run `cargo hyuskui init` first.

## CLI

Run it from anywhere inside the project. It finds the nearest `Cargo.toml`.

| Command | What it does |
|---|---|
| `cargo hyuskui init` | Writes `src/theme.rs`, creates `src/ui/mod.rs`, and declares both modules. |
| `cargo hyuskui add <name...>` | Copies components into `src/ui/` with what they depend on, and registers them in `mod.rs`. Runs `init` if needed. `--all` adds everything. `--overwrite` replaces existing files. |
| `cargo hyuskui list` | Lists every component. |
| `cargo hyuskui diff <name>` | Shows how the local copy differs from the registry. |

Use `cargo hyuskui add` instead of writing a component from scratch. Without `--overwrite`, it never touches a file the user has edited. Run `diff` before overwriting, so the user's changes aren't lost.

## Using components

```rust
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};

Button::new("save", "Save").variant(ButtonVariant::Outline).on_click(|_, _, cx| { /* ... */ })
```

Patterns all components follow:

- **Builders.** `Component::new(id, ...)` followed by chained setters. Most are `RenderOnce` elements that you pass to `.child(...)`.
- **Ids.** Anything interactive takes an `id` (`impl Into<ElementId>`) that must be unique among its siblings. In lists, use tuples such as `("row", ix)`.
- **Controlled state.** Your view owns the state, and the component reports changes. Open/closed, the selected value and the checked state are passed in, and you update them in a handler:
  ```rust
  Dialog::new("publish", self.open)
      .trigger(Button::new("open", "Publish"))
      .title("Publish v1.4.0")
      .on_open_change(cx.listener(|this, open: &bool, _, cx| {
          this.open = *open;
          cx.notify();
      }))
  ```
  The same shape applies to `Select` (`value`, `open`, `on_change`, `on_open_change`), `Sheet`, `Drawer`, `AlertDialog` and `Popover` (`open`, `on_open_change`), `Tabs` (`selected`, `on_select`), and `Checkbox` and `Switch` (`checked`/`on`, `on_toggle`). Always call `cx.notify()` after changing the state.
- **Text inputs are entities.** `TextInput` keeps its text, selection and IME state, so you create it once and store it:
  ```rust
  let email = cx.new(|cx| TextInput::new(cx).placeholder("Email"));
  ```
  Store the `Entity<TextInput>` on your view and render it directly with `.child(self.email.clone())`. Read it with `email.read(cx).text()`, or subscribe to `InputEvent::Change` / `InputEvent::Submit`. Use `InputGroup::new(entity)` to add icons or buttons around it.
- **Toasts.** Render `Toaster::new()` once at the root of the window. Then call `toast(Toast::new("Saved"), cx)` from anywhere.
- **Overlays.** Dialogs, sheets, drawers and menus are rendered inline, where they're used. They use GPUI's `deferred` to draw above the rest of the window, so you don't need to add them to a portal or root layer.

## Theming

Colors and radius come from `cx.theme()`, which returns `&Theme`. These tokens mirror shadcn's: `background`, `foreground`, `card`, `card_foreground`, `muted`, `muted_foreground`, `primary`, `primary_foreground`, `secondary`, `secondary_foreground`, `accent`, `accent_foreground`, `destructive`, `destructive_foreground`, `border`, `input`, `ring` and `radius`.

- Style your own UI with tokens, not literal colors: `.bg(theme.card).border_color(theme.border).text_color(theme.muted_foreground)`.
- Use `Theme::light()` and `Theme::dark()` for the two built-in themes. To switch at runtime, call `cx.set_global(Theme::dark())` and then `cx.refresh_windows()`.
- To restyle everything, edit `src/theme.rs`. Make component-specific changes in that component's file under `src/ui/`.
- If you need to clone the theme so `cx` can be borrowed mutably (for example to build listeners), use `let theme = cx.theme().clone();`.

## Icons

Icons live in `src/icons.rs` (`cargo hyuskui add icons`, and installed automatically with any component that draws one). Each is a constant of SVG bytes, named after its Lucide name in SCREAMING_SNAKE_CASE: `SEARCH`, `CHEVRON_DOWN`, `SETTINGS_2`. Brand marks are `APPLE`, `GOOGLE`, `GITHUB` and `META`.

```rust
use crate::icons::{icon, SEARCH};

icon(SEARCH).text_color(theme.muted_foreground) // 16px, tinted with the text color
```

Don't paste SVG strings into components. If an icon is missing, add one line to the `lucide!` list in `src/icons.rs`: the name, then the markup between `<svg ...>` and `</svg>` from lucide.dev. The full list is at https://ui.hyuskui.com/docs/icons.

## Charts

`cargo hyuskui add chart` adds `Chart` (bar, line and area), `PieChart`, `RadarChart` and `RadialChart`. They're drawn natively, with no JavaScript. There are 65 ready-made examples at https://ui.hyuskui.com/charts/area: open one and copy its code.

```rust
Chart::new("visitors", ChartKind::Area)
    .categories(["Jan", "Feb", "Mar"])
    .series(ChartSeries::new("Desktop", [186.0, 305.0, 237.0]))
    .gradient(true)
```

## Components

{{components}}

## Rules

- Check `src/ui/mod.rs` before importing a component. If it's missing, `cargo hyuskui add` it instead of writing a substitute.
- Components are the user's code. When a component can't do what's needed, edit its file in `src/ui/`. Don't wrap it in layers of workarounds.
- Keep the GPUI rev in `Cargo.toml` at the one shown above unless the user asks to change it. Components are only tested against that commit.
- For a component's full API, fetch `https://ui.hyuskui.com/r/<name>.json`. Its `api` field lists the builder methods, and `examples` holds working code.
