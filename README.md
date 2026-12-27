<p align="center">
  <img src="https://ui.hyuskui.com/icon.svg" width="72" alt="hyuskui logo">
</p>

<h1 align="center">hyuskui</h1>

<p align="center">
  <strong>Beautifully designed components for GPUI. Copy them in, own the code.</strong><br>
  <a href="https://ui.hyuskui.com">ui.hyuskui.com</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/hyuskui"><img src="https://img.shields.io/crates/v/hyuskui.svg" alt="crates.io"></a>
  <a href="https://ui.hyuskui.com/docs"><img src="https://img.shields.io/badge/docs-ui.hyuskui.com-black" alt="docs"></a>
  <a href="https://github.com/hyuskui/ui/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/hyuskui.svg" alt="license"></a>
</p>

hyuskui is a component kit for [GPUI](https://www.gpui.rs), the GPU-accelerated Rust UI framework behind the Zed editor, plus a `cargo hyuskui` CLI that works the way [shadcn/ui](https://ui.shadcn.com) does for React. It adds no dependency to your app: `cargo hyuskui add button` copies the component's Rust source into your `src/`, where it's yours to read and change.

[![hyuskui components running in GPUI](https://ui.hyuskui.com/opengraph-image.png)](https://ui.hyuskui.com)

## Install

```sh
cargo install hyuskui
```

It installs `cargo-hyuskui`, so you run it as `cargo hyuskui`.

## Quick start

hyuskui is built on [GPUI](https://crates.io/crates/gpui) 0.3 from crates.io, and tested with Rust 1.100. On an older Rust GPUI fails to compile, so run `rustup update stable` first:

```toml
# Cargo.toml
[dependencies]
gpui = "0.3"
gpui_platform = { version = "0.3", features = ["font-kit", "wayland", "x11"] }
```

Then, in your project:

```sh
cargo hyuskui init              # src/theme.rs, src/ui/mod.rs, and `mod theme; mod ui;` in main.rs
cargo hyuskui add button card   # copies src/ui/button.rs and src/ui/card.rs
```

```rust
mod theme;
mod ui;

use gpui::{div, prelude::*, px, size, App, Bounds, Context, Window, WindowBounds, WindowOptions};

use theme::ActiveTheme;
use ui::button::Button;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(cx.theme().background)
            .child(Button::new("hello", "Hello, hyuskui").on_click(|_, _, _| println!("clicked")))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        theme::init(cx);
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Hello),
        )
        .detach_and_log_err(cx);
    });
}
```

## Why hyuskui?

- **91 components**, from Button and Dialog to Form, Data Table, Sidebar, Calendar and Chart, plus Onchain, Address, Asset Icon and QR Code for wallets. Every one is plain GPUI code in your repo, not a crate you wait on.
- **One theme.** Every color and radius lives in a single `src/theme.rs`, with light and dark built in. [Create](https://ui.hyuskui.com/create) generates one from a base color, accent, radius and font.
- **Icons included.** The Lucide set and brand marks in `src/icons.rs`, installed with any component that needs them.
- **Works offline.** The whole registry is built into the binary.
- **Runs everywhere GPUI does.** macOS (Metal), Linux (Vulkan, X11 or Wayland), Windows, iOS, Android through [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile), and the web through WebAssembly. Every preview on [ui.hyuskui.com](https://ui.hyuskui.com) is the real component running in your browser.

## Commands

| Command | What it does | Like |
|---|---|---|
| `cargo hyuskui new <name>` | Creates an app for iPhone and Android, ready for `dev` and `deploy`. `--id` sets the bundle and application ID | `npx create-expo-app` |
| `cargo hyuskui init` | Writes `src/theme.rs`, creates `src/ui/mod.rs`, and declares both modules in `main.rs` or `lib.rs` | `npx shadcn init` |
| `cargo hyuskui add <name...>` | Copies components into `src/ui/` with everything they depend on, and registers them in `mod.rs`. `--all` adds every component. Files you have edited are kept; `--overwrite` replaces them after listing them and asking (`--yes` skips the question) | `npx shadcn add` |
| `cargo hyuskui add icons` | Adds `src/icons.rs` on its own | — |
| `cargo hyuskui list` | Lists every component | `npx shadcn list` |
| `cargo hyuskui diff <name>` | Shows how your copy differs from the registry, before you overwrite it | `npx shadcn diff` |
| `cargo hyuskui dev` | Runs your app on the iOS Simulator (`i`), an iPhone (`p`), or an Android emulator or phone (`a`), and rebuilds on save. Needs the `hyuskui-deploy` crate | `npx expo start` |
| `cargo hyuskui deploy` | `doctor`, then `ios submit` to TestFlight or `android submit` to a Google Play track, built and signed on your computer. Needs the `hyuskui-deploy` crate | `eas submit` |
| `cargo hyuskui clean` | Frees disk space: removes builds in `target/` not built for 7 days and crates from versions or toolchains you've moved past (`--outdated` only those), keeping deploy's `.ipa` and `.aab` files | `cargo clean`, but only what's old |

Run it anywhere inside your project; it finds the nearest `Cargo.toml`. Pass `--path` to point it elsewhere.

## Beyond components

| Collection | Contents |
|---|---|
| [AI Elements](https://ui.hyuskui.com/docs/ai-elements) | 21 patterns for agent apps, such as Chat, Prompt Input, Reasoning, Tool, Plan and Terminal |
| [Crypto Elements](https://ui.hyuskui.com/docs/crypto-elements) | 25 patterns for wallets and dApps on EVM, Solana and Bitcoin, such as passkey accounts, sends with coin control, swaps, transaction review and an explorer |
| [iOS](https://ui.hyuskui.com/docs/ios) | A touch-first set for iPhone, such as Navigation Stack, Tab Bar, Sheet, Swipe Row and a Paywall that sells through StoreKit (`cargo hyuskui add ios/<name>`) |
| [Android](https://ui.hyuskui.com/docs/android) | A Material 3 Expressive set for Android phones, such as List, Bottom Sheet, Date Picker, Menu, Carousel and a Paywall that sells through Google Play Billing, on gpui-mobile (`cargo hyuskui add android/<name>`) |
| [Blocks](https://ui.hyuskui.com/blocks/featured) | Whole screens such as dashboards, sidebars and login pages |
| [Charts](https://ui.hyuskui.com/charts/area) | Area, bar, line, pie, radar and radial charts drawn natively |
| [Figma](https://ui.hyuskui.com/docs/figma) | The theme tokens and components as a Figma design file |

## Documentation

| Guide | Contents |
|---|---|
| [Installation](https://ui.hyuskui.com/docs/installation) | Setting up GPUI and `cargo hyuskui init` |
| [CLI](https://ui.hyuskui.com/docs/cli) | Every command and flag, and hot reload: save a file and see it in the running app, with its state kept |
| [Theming](https://ui.hyuskui.com/docs/theming) | The `theme.rs` tokens, light and dark, and how components read them |
| [Icons](https://ui.hyuskui.com/docs/icons) | The Lucide set and brand marks in `src/icons.rs` |
| [Components](https://ui.hyuskui.com/docs/components/button) | A live preview, usage and source for every component |
| [Forms](https://ui.hyuskui.com/docs/forms) | Form state, validation and async actions in one Rust file you own |
| [Skills](https://ui.hyuskui.com/docs/skills) | Teach your AI assistant the components, the CLI and GPUI patterns |
| [MCP Server](https://ui.hyuskui.com/docs/mcp) | Connect your AI assistant to the registry with the hosted MCP server |
| [Changelog](https://ui.hyuskui.com/docs/changelog) | What each release added and changed |

### Components

[Accordion](https://ui.hyuskui.com/docs/components/accordion), [Address](https://ui.hyuskui.com/docs/components/address), [Alert](https://ui.hyuskui.com/docs/components/alert), [Alert Dialog](https://ui.hyuskui.com/docs/components/alert-dialog), [App Menu](https://ui.hyuskui.com/docs/components/app-menu), [Aspect Ratio](https://ui.hyuskui.com/docs/components/aspect-ratio), [Asset Icon](https://ui.hyuskui.com/docs/components/asset-icon), [Attachment](https://ui.hyuskui.com/docs/components/attachment), [Avatar](https://ui.hyuskui.com/docs/components/avatar), [Badge](https://ui.hyuskui.com/docs/components/badge), [Breadcrumb](https://ui.hyuskui.com/docs/components/breadcrumb), [Bubble](https://ui.hyuskui.com/docs/components/bubble), [Button](https://ui.hyuskui.com/docs/components/button), [Button Group](https://ui.hyuskui.com/docs/components/button-group), [Calendar](https://ui.hyuskui.com/docs/components/calendar), [Card](https://ui.hyuskui.com/docs/components/card), [Carousel](https://ui.hyuskui.com/docs/components/carousel), [Chain Icon](https://ui.hyuskui.com/docs/components/chain-icon), [Chains](https://ui.hyuskui.com/docs/components/chains), [Chart](https://ui.hyuskui.com/docs/components/chart), [Checkbox](https://ui.hyuskui.com/docs/components/checkbox), [Checkout](https://ui.hyuskui.com/docs/components/checkout), [Code Block](https://ui.hyuskui.com/docs/components/code-block), [Coin Icon](https://ui.hyuskui.com/docs/components/coin-icon), [Collapsible](https://ui.hyuskui.com/docs/components/collapsible), [Combobox](https://ui.hyuskui.com/docs/components/combobox), [Command](https://ui.hyuskui.com/docs/components/command), [Context Menu](https://ui.hyuskui.com/docs/components/context-menu), [Crypto Icons](https://ui.hyuskui.com/docs/components/crypto-icons), [Data Table](https://ui.hyuskui.com/docs/components/data-table), [Date Picker](https://ui.hyuskui.com/docs/components/date-picker), [Deep Links](https://ui.hyuskui.com/docs/components/deep-links), [Dialog](https://ui.hyuskui.com/docs/components/dialog), [Drawer](https://ui.hyuskui.com/docs/components/drawer), [Dropdown Menu](https://ui.hyuskui.com/docs/components/dropdown-menu), [Empty](https://ui.hyuskui.com/docs/components/empty), [Field](https://ui.hyuskui.com/docs/components/field), [Form](https://ui.hyuskui.com/docs/components/form), [Haptics](https://ui.hyuskui.com/docs/components/haptics), [Hover Card](https://ui.hyuskui.com/docs/components/hover-card), [Input](https://ui.hyuskui.com/docs/components/input), [Input Group](https://ui.hyuskui.com/docs/components/input-group), [Input OTP](https://ui.hyuskui.com/docs/components/input-otp), [Item](https://ui.hyuskui.com/docs/components/item), [Kbd](https://ui.hyuskui.com/docs/components/kbd), [Label](https://ui.hyuskui.com/docs/components/label), [Marker](https://ui.hyuskui.com/docs/components/marker), [Menubar](https://ui.hyuskui.com/docs/components/menubar), [Message](https://ui.hyuskui.com/docs/components/message), [Message Scroller](https://ui.hyuskui.com/docs/components/message-scroller), [Navigation Menu](https://ui.hyuskui.com/docs/components/navigation-menu), [NFC](https://ui.hyuskui.com/docs/components/nfc), [Onchain](https://ui.hyuskui.com/docs/components/onchain), [Pagination](https://ui.hyuskui.com/docs/components/pagination), [Payments](https://ui.hyuskui.com/docs/components/payments), [Popover](https://ui.hyuskui.com/docs/components/popover), [Progress](https://ui.hyuskui.com/docs/components/progress), [Push Notifications](https://ui.hyuskui.com/docs/components/push), [QR Code](https://ui.hyuskui.com/docs/components/qr-code), [Questionnaire](https://ui.hyuskui.com/docs/components/questionnaire), [Radio Group](https://ui.hyuskui.com/docs/components/radio-group), [Resizable](https://ui.hyuskui.com/docs/components/resizable), [Review](https://ui.hyuskui.com/docs/components/review), [Scroll Area](https://ui.hyuskui.com/docs/components/scroll-area), [Scroll Fade](https://ui.hyuskui.com/docs/components/scroll-fade), [Secure Storage](https://ui.hyuskui.com/docs/components/secure-storage), [Select](https://ui.hyuskui.com/docs/components/select), [Separator](https://ui.hyuskui.com/docs/components/separator), [Share](https://ui.hyuskui.com/docs/components/share), [Sheet](https://ui.hyuskui.com/docs/components/sheet), [Shimmer](https://ui.hyuskui.com/docs/components/shimmer), [Sidebar](https://ui.hyuskui.com/docs/components/sidebar), [Skeleton](https://ui.hyuskui.com/docs/components/skeleton), [Slider](https://ui.hyuskui.com/docs/components/slider), [Sound](https://ui.hyuskui.com/docs/components/sound), [Spinner](https://ui.hyuskui.com/docs/components/spinner), [Stripe Checkout](https://ui.hyuskui.com/docs/components/stripe-checkout), [Switch](https://ui.hyuskui.com/docs/components/switch), [System Notification](https://ui.hyuskui.com/docs/components/system-notification), [Table](https://ui.hyuskui.com/docs/components/table), [Tabs](https://ui.hyuskui.com/docs/components/tabs), [Textarea](https://ui.hyuskui.com/docs/components/textarea), [Theme Provider](https://ui.hyuskui.com/docs/components/theme-provider), [Toast](https://ui.hyuskui.com/docs/components/toast), [Toggle](https://ui.hyuskui.com/docs/components/toggle), [Toggle Group](https://ui.hyuskui.com/docs/components/toggle-group), [Token Amount](https://ui.hyuskui.com/docs/components/token-amount), [Tooltip](https://ui.hyuskui.com/docs/components/tooltip), [Trace](https://ui.hyuskui.com/docs/components/trace), [Tx Hash](https://ui.hyuskui.com/docs/components/tx-hash), [Typography](https://ui.hyuskui.com/docs/components/typography).

## Status

hyuskui is pre-1.0: each release is tested against the GPUI version in [Installation](https://ui.hyuskui.com/docs/installation), and a new GPUI release can mean a component update. Since your copy is yours, `cargo hyuskui diff <name>` shows what changed upstream before you pull it in.

## Contributing

This README is also the crate's page on crates.io (`readme = "../../README.md"`), so keep links absolute. `cargo test` in `crates/hyuskui` fails if the component count or list here falls behind `registry/`.

| Path | Contents |
|---|---|
| `registry/` | Component sources (`ui/*.rs`, `theme.rs`), usage examples, and `registry.json` |
| `crates/hyuskui` | The `cargo hyuskui` CLI (crate `hyuskui`, binary `cargo-hyuskui`). It bundles `registry/` at build time |
| `apps/previews` | Every demo, compiled with the real components: to WebAssembly for the site, and natively. `./dev.sh button` opens one in a window that hot reloads as you edit `registry/` |
| `apps/www` | The documentation site (Next.js). `scripts/build-registry.mjs` turns the registry into the site's data and `public/r/*.json`. Run it with `pnpm install && pnpm dev` |
| `apps/ios` | A gallery of every demo on GPUI's iOS backend. Boot a simulator, then run `apps/ios/run-simulator.sh` (optionally with a demo name, e.g. `calendar`) |
| `apps/android` | A gallery of every demo on Android through gpui-mobile. Start an emulator, then run `RELEASE=1 apps/android/run-emulator.sh` (optionally with a demo name, e.g. `android/list`) |
| `tools/figma-sync` | The Figma plugin that draws the design file from the registry |

The **hyuskui create** Figma plugin, which re-themes that file like /create, lives in its own repo, [hyuskui/figma-create](https://github.com/hyuskui/figma-create). It builds against this repo's `apps/www/src/lib/create.ts` and `tools/figma-sync/src/palette.js`, so keep those paths.

- **CI** ([`ci.yml`](https://github.com/hyuskui/ui/blob/main/.github/workflows/ci.yml)) runs on every pull request: the CLI (fmt, clippy, tests, a crates.io dry run), every component and example through the WebAssembly previews and natively on Linux, Windows and the iOS Simulator, a check for Android through gpui-mobile, and the site's lint, typecheck and build.
- **Releases** ([`release.yml`](https://github.com/hyuskui/ui/blob/main/.github/workflows/release.yml)) use [release-plz](https://release-plz.dev), like shadcn/ui's changesets flow. Every push to `main` opens or updates a release PR; merging it publishes `hyuskui` to crates.io with trusted publishing and tags a GitHub release.
- **Deploys** ([`deploy.yml`](https://github.com/hyuskui/ui/blob/main/.github/workflows/deploy.yml)) build the GPUI previews, then deploy ui.hyuskui.com to Vercel: `main` to production, each pull request to a preview URL.

## Star History

<a href="https://www.star-history.com/#hyuskui/ui&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=hyuskui/ui&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=hyuskui/ui&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=hyuskui/ui&type=Date" />
  </picture>
</a>

## License

MIT
