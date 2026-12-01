import { registry } from "@/__registry__";
import { aiElements } from "@/__registry__/ai";
import { cryptoElements } from "@/__registry__/crypto";
import { aiElementHref } from "@/lib/ai-elements";
import { cryptoElementHref } from "@/lib/crypto-elements";
import { componentHref } from "@/lib/registry-types";

/** `soon` marks a page for work that has not shipped yet. */
export type NavItem = { title: string; href: string; soon?: boolean };
export type NavSection = { title: string; items: NavItem[] };

export const docsNav: NavSection[] = [
  {
    title: "Getting Started",
    items: [
      { title: "Introduction", href: "/docs" },
      { title: "Components", href: "/docs/components" },
      { title: "Installation", href: "/docs/installation" },
      { title: "Theming", href: "/docs/theming" },
      { title: "Icons", href: "/docs/icons" },
      { title: "CLI", href: "/docs/cli" },
      { title: "Skills", href: "/docs/skills" },
      { title: "Figma", href: "/docs/figma" },
      { title: "Changelog", href: "/docs/changelog" },
    ],
  },
  {
    // Form state, validation and async actions, built on the Field and Input components.
    title: "Forms",
    items: [
      { title: "Overview", href: "/docs/forms" },
      { title: "Form", href: "/docs/forms/form" },
      { title: "Actions", href: "/docs/forms/actions" },
    ],
  },
  {
    title: "Components",
    items: registry
      .filter((item) => item.type === "registry:ui")
      .map((item) => ({ title: item.title, href: componentHref(item.name) }))
      .sort((a, b) => a.title.localeCompare(b.title)),
  },
  {
    // Patterns for agentic interfaces, composed from the components above.
    title: "AI Elements",
    items: [
      { title: "Introduction", href: "/docs/ai-elements" },
      ...aiElements.map((element) => ({ title: element.title, href: aiElementHref(element.slug) })),
    ],
  },
  {
    // Wallet, token and DeFi patterns, composed from the components above. UI only: the host app
    // talks to wallets and RPC.
    title: "Crypto Elements",
    items: [
      { title: "Introduction", href: "/docs/crypto-elements" },
      ...cryptoElements.map((element) => ({ title: element.title, href: cryptoElementHref(element.slug) })),
    ],
  },
  {
    // Desktop and web share the GPUI components above; mobile gets its own native sets.
    title: "Platforms",
    items: [
      { title: "iOS", href: "/docs/ios", soon: true },
      { title: "Android", href: "/docs/android", soon: true },
    ],
  },
];

export const flatNav = docsNav.flatMap((section) => section.items);
