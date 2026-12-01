/** One block on the /blocks gallery, read from registry/examples/blocks/<type>_<nn>.rs. */
export type Block = {
  /** File name, e.g. sidebar_07; also the preview route `blocks/<name>`. */
  name: string;
  /** shadcn-style id shown as the block's title, e.g. sidebar-07. */
  id: string;
  type: string;
  title: string;
  description: string;
  order: number;
  featured: boolean;
  code: string;
};

/** The gallery's tabs, in shadcn's order. A tab shows only once it has blocks. */
export const blockTypes = [
  { slug: "featured", title: "Featured" },
  { slug: "sidebar", title: "Sidebar" },
  { slug: "login", title: "Login" },
  { slug: "signup", title: "Signup" },
  { slug: "crypto", title: "Crypto" },
] as const;
