# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.20](https://github.com/hyuskui/ui/compare/v0.0.19...v0.0.20) - 2026-12-27

### Other

- read and write tags, and open the app on tap, on iOS and Android
- Android under platforms, and the Forms, Skills, MCP Server and Changelog guides

## [0.0.19](https://github.com/hyuskui/ui/compare/v0.0.18...v0.0.19) - 2026-12-25

### Other

- cargo hyuskui dev: hot reload on the iOS Simulator and Android
- describe 0.0.18

## [0.0.18](https://github.com/hyuskui/ui/compare/v0.0.17...v0.0.18) - 2026-12-25

### Added

- `cargo hyuskui new <name>`: an iPhone and Android app in one Rust crate, from a template that ships inside the CLI and works offline. CI creates one on every change and builds it for the iOS Simulator, iPhone and Android.
- `cargo hyuskui dev`: runs your app from one terminal, like `npx expo start`. `i` opens the iOS Simulator, `a` an Android emulator or USB phone, `p` a paired iPhone. Saving a file rebuilds what is open, and the app's logs stream in the terminal.
- `cargo hyuskui deploy`: `doctor`, `ios submit` and `android submit` build, sign and upload to TestFlight and Google Play from your own computer, with a review step before anything uploads.
- `cargo hyuskui clean`: frees the disk space old builds take in `target/`, including outdated crate versions and toolchains inside the builds it keeps, and keeps the `.ipa` and `.aab` files deploy made.

### Changed

- `dev` and `deploy` come from the new `hyuskui-deploy` crate on crates.io: `cargo install hyuskui-deploy`. The CLI prints that command when the crate is missing.

## [0.0.17](https://github.com/hyuskui/ui/compare/v0.0.16...v0.0.17) - 2026-12-24

### Other

- Push Notifications for iOS and Android
- Secure storage and biometric unlock for iOS and Android
- Deep Links for iOS and Android
- list everything in 0.0.16

## [0.0.16](https://github.com/hyuskui/ui/compare/v0.0.15...v0.0.16) - 2026-12-24

### Added

- Payments: one purchase API with iOS and Android paywalls and a Stripe Checkout card, backed by StoreKit, Google Play Billing and Stripe Checkout, with a demo store until product IDs and keys are set up
- Android set: Date Picker, Time Picker, Menu, Tooltip, Carousel and Badge

### Fixed

- Payments fail closed: with no store installed nothing sells, and the app starts out owning nothing
- A quiet ownership check runs at launch and retries if the store can't be reached, so subscribers aren't offered plans they already pay for
- A Stripe Checkout return is confirmed before Buy is offered again, and Buy is refused when the buyer already owns a plan
- Android: plan and ownership lookups that Play drops while it is still connecting run again, so the paywall no longer opens on Try again; purchases are never repeated
- Prices group thousands, such as "₩3,333"
- Docs: the webhook sample respects lapsed subscriptions, and refunds cancel the subscription they paid for

## [0.0.15](https://github.com/hyuskui/ui/compare/v0.0.14...v0.0.15) - 2026-12-22

### Other

- CI also checks the Android set

## [0.0.14](https://github.com/hyuskui/ui/compare/v0.0.13...v0.0.14) - 2026-12-22

### Other

- cargo fmt the CLI's add check
- Android set: seven Material 3 Expressive components on gpui-mobile

## [0.0.13](https://github.com/hyuskui/ui/compare/v0.0.12...v0.0.13) - 2026-12-20

### Other

- Theme Provider component

## [0.0.12](https://github.com/hyuskui/ui/compare/v0.0.11...v0.0.12) - 2026-12-19

### Other

- GPUI 0.3 from crates.io with hot reload; Input text no longer clipped

## [0.0.11](https://github.com/hyuskui/ui/compare/v0.0.10...v0.0.11) - 2026-12-12

### Other

- Sound component

## [0.0.10](https://github.com/hyuskui/ui/compare/v0.0.9...v0.0.10) - 2026-12-08

### Other

- warn before --overwrite replaces components you edited

## [0.0.9](https://github.com/hyuskui/ui/compare/v0.0.8...v0.0.9) - 2026-12-06

### Other

- forge-style layout
- App Menu and System Notification components
- Crypto Elements: coin and chain icons, Address, Token Amount, Tx Hash, QR Code (hyuskui-qrcode), and seven new patterns
- Star History first, under the badges

## [0.0.8](https://github.com/hyuskui/ui/compare/v0.0.7...v0.0.8) - 2026-12-02

### Other

- iOS controls: Button, Text Field, Alert, Segmented Control, Slider, Stepper, Progress View, Activity Indicator ([#9](https://github.com/hyuskui/ui/pull/9))
- touch input for desktop & web components ([#8](https://github.com/hyuskui/ui/pull/8))
- a touch-first component set for iPhone, docs pages and Figma mockups ([#6](https://github.com/hyuskui/ui/pull/6))
- a gallery app on GPUI's iOS backend, checked in CI ([#5](https://github.com/hyuskui/ui/pull/5))
- compile the registry natively on Linux and Windows ([#4](https://github.com/hyuskui/ui/pull/4))
- add a Star History chart
- print a star link once instead of starring with gh
- ask once to star hyuskui/ui after the first init or add
- Shimmer and Scroll Fade: shadcn's two utils as components

## [0.0.7](https://github.com/hyuskui/ui/compare/v0.0.6...v0.0.7) - 2026-12-02

### Other

- LP Range: color each token's side; crates install with cargo hyuskui add
- Move the hyuskui create Figma plugin to hyuskui/figma-create

## [0.0.6](https://github.com/hyuskui/ui/compare/v0.0.5...v0.0.6) - 2026-12-01

### Changed

- Every component follows shadcn's base-nova style, the one ui.shadcn.com uses today: neutral colors, a 10px radius scale and re-measured sizes. Button sizes are 24, 28, 32 and 36px; pass `.style(ButtonStyle::NewYork)` for the old sizes.
- Card, Dialog, Sidebar, Input, Field and Menu gain a `NewYork` style; Drawer, Dialog and Input gain `Rhea`.
- Combobox is a type-to-filter input with chips, and Toast follows Base UI's Toast.
- Chart matches shadcn's /charts gallery: Recharts radii, margins, bar gaps and corner radii, plus new radial, pie, cartesian and radar options.

### Added

- Registry `crates` entries prefixed `wasm:` are added with `cargo add --target` for wasm32 only.
