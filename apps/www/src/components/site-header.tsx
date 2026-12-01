import Link from "next/link";

import { blocks } from "@/__registry__/blocks";
import { type CommandGroup, CommandMenu } from "@/components/command-menu";
import { GitHubIcon } from "@/components/github-icon";
import { Logo } from "@/components/logo";
import { MobileNav } from "@/components/mobile-nav";
import { ThemeToggle } from "@/components/theme-toggle";
import { blockTypes } from "@/lib/blocks";
import { chartTypes } from "@/lib/charts";
import { docsNav } from "@/lib/docs-nav";
import { siteConfig } from "@/lib/utils";

const links = [
  { title: "Docs", href: "/docs" },
  { title: "Components", href: "/docs/components" },
  { title: "Blocks", href: "/blocks/featured" },
  { title: "Charts", href: "/charts/area" },
  { title: "Theming", href: "/docs/theming" },
  { title: "Create", href: "/create" },
];

/** Everything the search palette can jump to, built here so only titles and links reach the client. */
const searchGroups = ([
  ...docsNav.map(
    (section): CommandGroup => ({
      heading: section.title,
      icon:
        section.title === "Components"
          ? "component"
          : section.title === "AI Elements"
            ? "ai"
            : section.title === "Crypto Elements"
              ? "crypto"
              : "page",
      items: section.items.filter((item) => !item.soon).map(({ title, href }) => ({ title, href })),
    }),
  ),
  {
    heading: "Blocks",
    icon: "block" as const,
    items: blocks.map((block) => ({
      title: block.id,
      href: `/blocks/${block.type}#${block.id}`,
      keywords: `${block.description} ${blockTypes.find((t) => t.slug === block.type)?.title ?? ""}`,
    })),
  },
  {
    heading: "Charts",
    icon: "chart" as const,
    items: chartTypes.map((type) => ({ title: type.title, href: `/charts/${type.slug}`, keywords: type.label })),
  },
] satisfies CommandGroup[]).filter((group) => group.items.length > 0);

export function SiteHeader() {
  return (
    <header className="sticky top-0 z-40 w-full border-b bg-background/80 backdrop-blur-md">
      <div className="mx-auto flex h-16 items-center gap-6 px-4 md:px-[26px]">
        <MobileNav />
        <Link href="/" className="flex items-center gap-2 font-semibold tracking-tight">
          <Logo className="size-5" />
          <span>{siteConfig.name}</span>
        </Link>
        <nav className="hidden items-center gap-5 text-sm md:flex">
          {links.map((link) => (
            <Link
              key={link.href}
              href={link.href}
              className="text-sm font-medium text-foreground/80 transition-colors hover:text-foreground"
            >
              {link.title}
            </Link>
          ))}
        </nav>
        <div className="ml-auto flex items-center gap-1">
          <div className="mr-1 w-40 sm:w-auto">
            <CommandMenu groups={searchGroups} />
          </div>
          <a
            href={siteConfig.github}
            target="_blank"
            rel="noreferrer"
            aria-label="GitHub"
            className="inline-flex size-8 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
          >
            <GitHubIcon className="size-4" />
          </a>
          <ThemeToggle />
        </div>
      </div>
    </header>
  );
}
