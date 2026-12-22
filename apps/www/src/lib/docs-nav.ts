import { registry } from "@/__registry__";
import { aiElements } from "@/__registry__/ai";
import { cryptoElements } from "@/__registry__/crypto";
import { aiElementHref } from "@/lib/ai-elements";
import { cryptoElementHref } from "@/lib/crypto-elements";
import { androidHref, componentHref, iosHref, isAndroidPage, isComponentPage, isIosPage } from "@/lib/registry-types";

/** `soon` marks a page for work that has not shipped yet. */
export type NavItem = { title: string; href: string; soon?: boolean };
export type NavSection = { title: string; items: NavItem[] };

export const docsNav: NavSection[] = [
  {
    title: "Getting Started",
    items: [
      { title: "Introduction", href: "/docs" },
      { title: "Installation", href: "/docs/installation" },
      { title: "Hot Reload", href: "/docs/hot-reload" },
      { title: "Components", href: "/docs/components" },
      { title: "Theming", href: "/docs/theming" },
      { title: "Icons", href: "/docs/icons" },
      { title: "CLI", href: "/docs/cli" },
      { title: "Skills", href: "/docs/skills" },
      { title: "MCP Server", href: "/docs/mcp" },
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
      .filter(isComponentPage)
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
    // Desktop and web share the GPUI components above; the phone gets its own touch-first set.
    title: "iOS",
    items: [
      { title: "Introduction", href: "/docs/ios" },
      ...registry.filter(isIosPage).map((item) => ({ title: item.title, href: iosHref(item.name) })),
    ],
  },
  {
    title: "Android",
    items: [
      { title: "Introduction", href: "/docs/android" },
      ...registry.filter(isAndroidPage).map((item) => ({ title: item.title, href: androidHref(item.name) })),
    ],
  },
];

export const flatNav = docsNav.flatMap((section) => section.items);
