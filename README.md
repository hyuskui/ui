# hyuskui

Copy-and-own components for [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the GPU-accelerated Rust UI framework. Pre-release.

![hero](apps/www/public/opengraph-image.png)

## Use it

```sh
cargo install hyuskui
cargo hyuskui add button card   # copies src/theme.rs and src/ui/*.rs into your GPUI project
cargo hyuskui list
cargo hyuskui diff button       # compare your copy with the registry
```

## Layout

- `registry/`: component sources (`ui/*.rs`, `theme.rs`), usage examples, and `registry.json`
- `crates/hyuskui`: the `cargo hyuskui` CLI (crate `hyuskui`, binary `cargo-hyuskui`). It bundles `registry/` at build time.
- `apps/www`: the documentation site (Next.js). `scripts/build-registry.mjs` turns the registry into the site's data and `public/r/*.json`

## Develop the site

```sh
cd apps/www
pnpm install
pnpm dev
```

## Releases and deploys

- **CI** (`.github/workflows/ci.yml`) runs on every pull request. It checks the CLI (fmt, clippy, tests, a crates.io dry run), compiles every component and example through the WebAssembly previews, and lints, typechecks and builds the site.
- **Releases** (`release.yml`) work like shadcn/ui's changesets flow, using [release-plz](https://release-plz.dev). Every push to `main` opens or updates a release PR with the next version and changelog. Merging that PR publishes `hyuskui` to crates.io with trusted publishing and tags a GitHub release.
- **Deploys** (`deploy.yml`) build the GPUI previews, then deploy ui.hyuskui.com to Vercel: `main` goes to production, and each pull request gets a preview URL.

## License

MIT
