export type RegistryFile = { path: string; content: string };

export type RegistryItem = {
  name: string;
  type: "registry:ui" | "registry:lib";
  title: string;
  description: string;
  dependencies: string[];
  files: RegistryFile[];
  example?: string | null;
};

/** URL and CLI spelling of a component: `input_otp` (the Rust module) becomes `input-otp`, as on ui.shadcn.com. */
export function componentSlug(name: string) {
  return name.replaceAll("_", "-");
}

export function componentHref(name: string) {
  return `/docs/components/${componentSlug(name)}`;
}
