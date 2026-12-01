/** One Crypto Elements pattern, read from registry/examples/crypto/<name>.rs. */
export type CryptoElement = {
  /** File name, e.g. swap_card; also the preview route `crypto/<name>`. */
  name: string;
  /** URL spelling, e.g. swap-card. */
  slug: string;
  title: string;
  description: string;
  order: number;
  height?: number;
  code: string;
  /** Registry components the pattern imports from `crate::ui`. */
  uses: string[];
  /** Whether it draws icons from `crate::icons`. */
  icons: boolean;
  /** Crates those components need in Cargo.toml, e.g. `sha3@0.10`. */
  crates: string[];
};

export const cryptoElementHref = (slug: string) => `/docs/crypto-elements/${slug}`;

/** `sha3@0.10` as `cargo add sha3@0.10`. */
/**
 * The `cargo add` command(s) for registry crate specs. A `wasm:` spec is needed only on the
 * web, so it is added under that target, as `cargo hyuskui add` does.
 */
export const cargoAdd = (crates: string[]) => {
  const wasm = crates.filter((c) => c.startsWith("wasm:")).map((c) => c.slice(5));
  const all = crates.filter((c) => !c.startsWith("wasm:"));
  return [
    all.length > 0 ? `cargo add ${all.join(" ")}` : null,
    wasm.length > 0 ? `cargo add --target 'cfg(all(target_arch = "wasm32", target_os = "unknown"))' ${wasm.join(" ")}` : null,
  ]
    .filter(Boolean)
    .join(" && ");
};
