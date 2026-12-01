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
export const cargoAdd = (crates: string[]) => `cargo add ${crates.join(" ")}`;
