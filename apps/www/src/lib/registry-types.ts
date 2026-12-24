export type RegistryFile = { path: string; content: string };

export type RegistryItem = {
  name: string;
  type: "registry:ui" | "registry:ios" | "registry:android" | "registry:lib";
  title: string;
  description: string;
  dependencies: string[];
  /** Crates the component needs in Cargo.toml, such as `hyuskui-qrcode@=0.1.0`. The CLI copies files only. */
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

/**
 * Components whose docs live under Crypto Elements rather than Components: they install like a
 * component, but they are the helpers the crypto patterns are built on.
 */
const CRYPTO_ELEMENT_COMPONENTS = new Set(["onchain"]);

/** Whether a registry item gets its own page under /docs/components. */
export function isComponentPage(item: { name: string; type: string }) {
  return item.type === "registry:ui" && !CRYPTO_ELEMENT_COMPONENTS.has(item.name);
}

export function componentHref(name: string) {
  return CRYPTO_ELEMENT_COMPONENTS.has(name)
    ? `/docs/crypto-elements/${componentSlug(name)}`
    : `/docs/components/${componentSlug(name)}`;
}

/** Whether a registry item gets its own page under /docs/ios: the iOS set, minus the shared kit. */
export function isIosPage(item: { name: string; type: string }) {
  return item.type === "registry:ios" && item.name !== "ios/kit";
}

/** `ios/nav_stack` becomes `nav-stack`, the slug under /docs/ios. */
export function iosSlug(name: string) {
  return componentSlug(name.replace(/^ios\//, ""));
}

export function iosHref(name: string) {
  return `/docs/ios/${iosSlug(name)}`;
}

/** Whether a registry item gets its own page under /docs/android: the Android set, minus the shared kit. */
export function isAndroidPage(item: { name: string; type: string }) {
  return item.type === "registry:android" && item.name !== "android/kit";
}

/** `android/top_app_bar` becomes `top-app-bar`, the slug under /docs/android. */
export function androidSlug(name: string) {
  return componentSlug(name.replace(/^android\//, ""));
}

export function androidHref(name: string) {
  return `/docs/android/${androidSlug(name)}`;
}

/** The cross-platform APIs a native backend plugs into, by registry name: `payments`, `haptics`... */
const SHARED_APIS: Record<string, string> = {
  payments: "purchase API",
  haptics: "haptics API",
  share: "share API",
  review: "review API",
};

/** The cross-platform API an iOS or Android backend installs with, such as `["haptics", "haptics API"]`. */
export function sharedApi(dependencies: string[]): [string, string] | undefined {
  const name = dependencies.find((dependency) => dependency in SHARED_APIS);
  return name ? [name, SHARED_APIS[name]] : undefined;
}
