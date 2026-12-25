---
name: hyuskui
description: Build GPUI (Zed's Rust UI framework) interfaces with hyuskui components. Use when adding, using, styling or theming hyuskui components in a Rust GPUI app, when running the hyuskui CLI (init, add, list, diff, dev, clean, deploy), when building an iOS or Android app with GPUI (payments, push notifications, haptics, share sheet, review prompt, secure storage, biometrics, deep links, QR scanning), when running a GPUI app on the iOS Simulator or an Android emulator, or shipping it to the App Store or Google Play, when the user shares a ui.hyuskui.com/create theme or link, wants an AI Elements, Crypto Elements, Forms or Blocks pattern, or works from the hyuskui Figma file, or when a project has src/theme.rs and src/ui/mod.rs from hyuskui.
---

# hyuskui

hyuskui is a set of copy-paste UI components for GPUI, in the spirit of shadcn/ui. The CLI copies each component's Rust source into the user's project. The code is then theirs to read and edit. There is no hyuskui library dependency to upgrade.

Docs: https://ui.hyuskui.com/docs. Every component's source, API and examples: `https://ui.hyuskui.com/r/<name>.json`.

## Project context

Before writing UI code, check the project:

1. `Cargo.toml` depends on `gpui` and `gpui_platform` from crates.io, at the version hyuskui is tested against:
   ```toml
   gpui = "{{gpui_version}}"
   gpui_platform = { version = "{{gpui_version}}", features = ["font-kit", "wayland", "x11"] }
   ```
   `font-kit` draws text on macOS; `wayland` and `x11` open windows on Linux. Without them an app builds but shows no text, or no window. GPUI 0.3 needs a recent Rust (tested with 1.100): an error such as `use of unstable library feature` in `gpui-macros` means `rustup update stable`. A project that still takes GPUI from the Zed git repository should move to these lines. In GPUI 0.3, `cx.open_window(...)` returns a `Task`: end it with `.detach_and_log_err(cx)`, not `.unwrap()`, and make its closure `move` if it captures anything.
2. `src/theme.rs` holds the design tokens. `theme::init(cx)` must run once at startup, before the first window opens.
3. `src/ui/mod.rs` declares one `pub mod` per installed component. Read it to see what's installed. Don't assume a component exists.
4. `main.rs` (or `lib.rs`) declares `mod theme;` and `mod ui;`.

If `src/theme.rs` is missing, run `cargo hyuskui init` first.

## CLI

Run it from anywhere inside the project. It finds the nearest `Cargo.toml`.

| Command | What it does |
|---|---|
| `cargo hyuskui new <name>` | Creates an iPhone and Android app (one crate, `ios/`, `android/`, deploy settings). `--id com.you.app`, `--display-name`. Start every new phone app here; then `add ios/<name> android/<name>` and call `crate::theme::init(cx)` in `init` in `src/app.rs`. |
| `cargo hyuskui init` | Writes `src/theme.rs`, creates `src/ui/mod.rs`, and declares both modules. |
| `cargo hyuskui add <name...>` | Copies components into `src/ui/` with what they depend on, and registers them in `mod.rs`. Runs `init` if needed. `--all` adds everything. `--overwrite` replaces existing files. |
| `cargo hyuskui list` | Lists every component. |
| `cargo hyuskui diff <name>` | Shows how the local copy differs from the registry. |
| `cargo hyuskui dev` | Runs the app on the iOS Simulator (`i`), a paired iPhone (`p`), or an Android emulator or USB phone (`a`), like `npx expo start`. A save rebuilds what is open; `r` rebuilds, `q` quits. `--ios` / `--iphone` / `--android` open one at start. |
| `cargo hyuskui deploy <doctor\|ios submit\|android submit>` | Checks the machine and keys, then builds, signs and uploads to App Store Connect (TestFlight) or a Google Play track, from this computer. |
| `cargo hyuskui clean` | Frees disk space: removes builds in `target/` not built for 7 days (`--days N`), deploy's dry runs, and, inside the builds it keeps, crates compiled from versions or Rust toolchains the project moved past. `--outdated` removes only those outdated crates, at any age, and keeps every build; `--all` removes every build but keeps deploy's `.ipa`/`.aab`; `--dry-run` only lists; `--yes` skips the question. |

`dev` and `deploy` live in a second crate: `cargo install hyuskui-deploy`.

GPUI builds take gigabytes for each target and profile, and cargo never deletes old ones. Clean up when:

- a build fails with `No space left on device`, or `dev`/`deploy` print that the disk is nearly full (under 10 GB free): run `cargo hyuskui clean --dry-run`, show the user what it lists, then `cargo hyuskui clean --yes`. If that isn't enough, ask before `--all`.
- you just bumped GPUI, ran `cargo update` or changed the Rust toolchain: run `cargo hyuskui clean --outdated --yes`. It keeps every build, so nothing current rebuilds.

Use `cargo hyuskui clean`, not `cargo clean` or `rm -rf target`, which also throw away the current builds and deploy's `.ipa`/`.aab`. Clean only touches a directory cargo tagged as its target, and honours `CARGO_TARGET_DIR`. If several projects share that directory, `--outdated` can make one of them rebuild a crate once.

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

## Hot reload

GPUI can patch a running debug app when a file is saved, keeping its state. It needs the Dioxus CLI (`cargo install dioxus-cli --version 0.7.10 --locked`) and a feature in the app's `Cargo.toml`:

```toml
[features]
hot-reload = ["gpui/hot-reload"]
```

Run it with `~/.cargo/bin/dx serve --hot-patch --platform macos --features hot-reload` (or `linux`, `windows`). Use the full path: Deno also installs a program named `dx`. Changes to code that `render` calls show up in place. Changes to a struct's fields, to `main` or to `Cargo.toml` need a restart. Phone apps from `cargo hyuskui new` need none of this setup: `cargo hyuskui dev` hot reloads them on the iOS Simulator and Android. Details: https://ui.hyuskui.com/docs/cli#hot-reload.

## Theming

Colors and radius come from `cx.theme()`, which returns `&Theme`. These tokens mirror shadcn's: `background`, `foreground`, `card`, `card_foreground`, `muted`, `muted_foreground`, `primary`, `primary_foreground`, `secondary`, `secondary_foreground`, `accent`, `accent_foreground`, `destructive`, `destructive_foreground`, `border`, `input`, `ring` and `radius`.

- Style your own UI with tokens, not literal colors: `.bg(theme.card).border_color(theme.border).text_color(theme.muted_foreground)`.
- Use `Theme::light()` and `Theme::dark()` for the two built-in themes. To switch at runtime, call `cx.set_global(Theme::dark())` and then `cx.refresh_windows()`.
- To restyle everything, edit `src/theme.rs`. Make component-specific changes in that component's file under `src/ui/`.
- If you need to clone the theme so `cx` can be borrowed mutably (for example to build listeners), use `let theme = cx.theme().clone();`.

## Themes from Create

https://ui.hyuskui.com/create builds a theme the way shadcn's Create does: a **base color** (Neutral, Stone, Zinc, Mauve, Olive, Mist, Taupe, Gray, Slate), a **theme** (the base color itself or one of 17 accents for `primary` and `secondary`), **chart colors**, a **radius** and a **font**, with a live preview. Its settings live in the link, for example `https://ui.hyuskui.com/create?base=stone&theme=blue&radius=medium`.

- **Get Code** gives a complete `src/theme.rs` (light and dark tokens and the radius). Replace the project's `src/theme.rs` with it; every component re-themes, since they all read `cx.theme()`.
- When the font or chart colors differ from the defaults, Get Code also gives a startup snippet: load the font with `cx.text_system().add_fonts(...)` and set `div().font_family(...)` on the root element, and set chart colors with `cx.set_global(ChartColors([...]))` (`crate::ui::chart::ChartColors`; set the dark set when switching to `Theme::dark()`).
- When the user asks for a look by name ("stone with a blue accent"), send them the matching Create link and have them paste Get Code's `theme.rs`. Don't hand-edit token values to approximate a Create theme: Create's values are exact.
- In light mode a base color only tints the grays (muted surfaces, gray text, borders); the background stays white. It changes the background and cards in dark mode.

## Patterns: AI Elements, Crypto Elements, Forms and Blocks

Beyond components, the site has larger patterns built from them. Each is one GPUI view to copy into the project; it isn't installed by the CLI. Open the page, copy the view's code into `src/`, and first `cargo hyuskui add` the components the page lists.

| Pattern | Where | Install first, for example |
|---|---|---|
| AI Elements: chat, prompt input, reasoning, tool calls, plans, queues, test results and more | https://ui.hyuskui.com/docs/ai-elements | `cargo hyuskui add trace code-block` |
| Crypto Elements: wallet connect, token picker, swap, bridge, positions, transaction status | https://ui.hyuskui.com/docs/crypto-elements | `cargo hyuskui add onchain button card` |
| Forms: form state, validation and async actions (what React Hook Form, Zod and server actions do in React) | https://ui.hyuskui.com/docs/forms | `cargo hyuskui add form` |
| Blocks: whole screens (sidebars, login and signup pages, crypto screens) | https://ui.hyuskui.com/blocks | the components each block's code imports |

Prefer adapting a pattern over composing the same screen from scratch: they already handle state, focus and the dark theme.

## Figma

The hyuskui Design System file on Figma Community (https://ui.hyuskui.com/docs/figma) has the same tokens as `src/theme.rs`: the `Theme / Light` and `Theme / Dark` variable collections hold the same names (`background`, `muted_foreground`, ...), and the `Radius` collection holds the radius scale. The **hyuskui create** plugin re-themes the file with Create's choices, plus a color picker for custom colors.

- To turn a Figma theme into code, use the plugin's **Copy /create link**, open it, and use Get Code. Custom colors from the plugin's color picker don't fit in a Create link; read their values from the file's `Theme / Light` and `Theme / Dark` variables instead and set them in `src/theme.rs`.
- A component's layout and variants in the file match its Rust source and examples, so build from `cargo hyuskui add`, not from a screenshot of the frame.

## Native iOS and Android

hyuskui also has touch-first sets for phones, separate from the desktop and web components: iOS (https://ui.hyuskui.com/docs/ios, `cargo hyuskui add ios/<name>`, on GPUI's iOS backend) and Android (https://ui.hyuskui.com/docs/android, `cargo hyuskui add android/<name>`, Material 3 Expressive). GPUI has no Android backend of its own, so the Android set runs on the community gpui-mobile platform layer (https://github.com/itsbalamurali/gpui-mobile); the docs page has the tested Cargo.toml and `android_main`.

### Phone features: one API, both platforms

Each of these is a cross-platform module (`cargo hyuskui add <name>`) with a platform half in the iOS and Android sets that does the native work. Use them instead of a paid SDK or hand-written FFI:

| Need | Add | Platform halves |
|---|---|---|
| In-app purchases and subscriptions | `payments` | `ios/storekit` (StoreKit 2), `android/play_billing`; Stripe Checkout on desktop and web; `ios/paywall`, `android/paywall` screens |
| Push notifications | `push` | `ios/push` (APNs), `android/push` (FCM), sent straight from your server; no push service in between |
| Haptics | `haptics` | `ios/haptics`, `android/haptics` |
| Share sheet | `share` | `ios/share`, `android/share` |
| Store rating prompt | `review` | `ios/review`, `android/review` |
| Secrets and biometrics | `secure_storage` | `ios/keychain`, `android/keystore`; `ios/biometric_lock`, `android/biometric_lock` screens |
| Deep links | `deep_links` | `android/deep_links`; iOS Universal Links through the app delegate |
| QR codes | `qr_code` to draw one | `ios/qr_scanner`, `android/qr_scanner` to read one with the camera |

- `payments` and `secure_storage` ship a demo store and a demo vault, so previews and the desktop run without store accounts. Never put a Stripe secret key in the app; Checkout sessions are created on your server.
- Read the module's page (https://ui.hyuskui.com/docs/ios/<name> or /docs/android/<name>) for the Info.plist keys, manifest entries and capabilities each one needs.

### Running and shipping a phone app

- `cargo hyuskui dev` builds and opens the app on the iOS Simulator, an iPhone or Android. An iPhone must be paired once (cable, Trust, Developer Mode) and unlocked when the app opens; dev signs with a development profile on the Mac, or makes one through the App Store Connect API key after asking. Android dev builds install as `<id>.preview` next to the store build, and Rust is built in release (a debug wgpu build crashes on the emulator). When iOS and Android are separate crates, link them so one terminal opens both:
  ```toml
  [package.metadata.hyuskui.dev]
  android = "../android"   # in the iOS crate; ios = "../ios" in the Android one
  ```
- `cargo hyuskui deploy doctor` lists what's missing to ship, each with a fix; `deploy ios submit` puts a build in TestFlight and `deploy android submit` on a Play track (internal by default). Settings live in `[package.metadata.hyuskui.ios]`, `[package.metadata.hyuskui.android]` and `[package.metadata.hyuskui.submit.<profile>]`; keys stay in `~/.config/hyuskui/`, never in the repo. Docs: https://ui.hyuskui.com/docs/cli.
- A GPUI `App` is created once per process. On Android the activity can be destroyed while the process lives, so end the process in the activity's `onDestroy` and move the task to the back on Back (as the gallery's `GalleryActivity` in `apps/android` does) rather than creating `App` again.

iOS set:

{{ios_components}}

Android set:

{{android_components}}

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
- Keep GPUI at the version shown above unless the user asks to change it. Components are only tested against that release.
- For a component's full API, fetch `https://ui.hyuskui.com/r/<name>.json`. Its `api` field lists the builder methods, and `examples` holds working code.
- For a theme, use Create's Get Code rather than inventing token values. For a whole screen or an AI, crypto or form flow, start from the matching pattern page.
