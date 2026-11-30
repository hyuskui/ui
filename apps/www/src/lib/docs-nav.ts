import { registry } from "@/__registry__";

export type NavItem = { title: string; href: string };
export type NavSection = { title: string; items: NavItem[] };

export const docsNav: NavSection[] = [
  {
    title: "Getting Started",
    items: [
      { title: "Introduction", href: "/docs" },
      { title: "Components", href: "/docs/components" },
      { title: "Installation", href: "/docs/installation" },
      { title: "Theming", href: "/docs/theming" },
      { title: "CLI", href: "/docs/cli" },
    ],
  },
  {
    title: "Components",
    items: registry
      .filter((item) => item.type === "registry:ui")
      .map((item) => ({ title: item.title, href: `/docs/components/${item.name}` }))
      .sort((a, b) => a.title.localeCompare(b.title)),
  },
];

export const flatNav = docsNav.flatMap((section) => section.items);
