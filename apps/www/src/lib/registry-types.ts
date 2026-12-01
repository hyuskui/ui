export type RegistryFile = { path: string; content: string };

export type RegistryItem = {
  name: string;
  type: "registry:ui" | "registry:lib";
  title: string;
  description: string;
  dependencies: string[];
  /** Crates the component needs in Cargo.toml, such as `sha3@0.10`. The CLI copies files only. */
  crates?: string[];
  files: RegistryFile[];
  example?: string | null;
  /** Height of the main preview when the demo is taller than the default 360px. */
  height?: number;
  /** Extra examples from registry/examples/<name>/*.rs, in display order. */
  examples?: RegistryExample[];
  /** Public types and methods read from the component's Rust source. */
  api?: ApiType[];
};

export type RegistryExample = {
  name: string;
  title: string;
  description: string;
  order: number;
  /** Preview height from the example's `//! @height` line. */
  height?: number;
  code: string;
};

export type ApiType = {
  name: string;
  kind: "struct" | "enum";
  description: string;
  methods: { name: string; signature: string; description: string }[];
  variants: { name: string; description: string }[];
};

/** URL and CLI spelling of a component: `input_otp` (the Rust module) becomes `input-otp`, as on ui.shadcn.com. */
export function componentSlug(name: string) {
  return name.replaceAll("_", "-");
}

export function componentHref(name: string) {
  return `/docs/components/${componentSlug(name)}`;
}
