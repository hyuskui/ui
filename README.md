# hyuskui

Copy-and-own components for [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the GPU-accelerated Rust UI framework. Pre-release.

## Use it

```sh
cargo install --git https://github.com/hyuskui/ui cargo-hyusk
cargo hyusk add button card   # copies src/theme.rs and src/ui/*.rs into your GPUI project
cargo hyusk list
cargo hyusk diff button       # compare your copy with the registry
```

## Layout

- `registry/`: component sources (`ui/*.rs`, `theme.rs`), usage examples, and `registry.json`
- `crates/cargo-hyusk`: the `cargo hyusk` CLI. It bundles `registry/` at build time.
- `apps/www`: the documentation site (Next.js). `scripts/build-registry.mjs` turns the registry into the site's data and `public/r/*.json`

## Develop the site

```sh
cd apps/www
pnpm install
pnpm dev
```
