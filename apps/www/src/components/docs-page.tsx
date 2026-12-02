import { ArrowLeft, ArrowRight, ChevronRight } from "lucide-react";
import Link from "next/link";

import { DocsToc } from "@/components/docs-toc";
import { docsNav, flatNav } from "@/lib/docs-nav";

export function DocsPage({
  href,
  title,
  description,
  badge,
  children,
}: {
  href: string;
  title: string;
  description: string;
  badge?: React.ReactNode;
  children: React.ReactNode;
}) {
  const index = flatNav.findIndex((item) => item.href === href);
  const prev = index > 0 ? flatNav[index - 1] : null;
  const next = index >= 0 && index < flatNav.length - 1 ? flatNav[index + 1] : null;

  return (
    <div className="flex w-full">
      <article className="mx-auto w-full max-w-[640px] min-w-0 px-4 py-12 md:px-0">
        <header className="mb-8 flex flex-col gap-2">
          <DocsBreadcrumb href={href} title={title} />
          <div className="flex items-start justify-between gap-4">
            <div className="flex items-center gap-3">
              <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
              {badge}
            </div>
            <div className="flex flex-none items-center gap-2 pt-1">
              {prev && <PagerButton href={prev.href} label={`Previous: ${prev.title}`} icon={<ArrowLeft className="size-4" />} />}
              {next && <PagerButton href={next.href} label={`Next: ${next.title}`} icon={<ArrowRight className="size-4" />} />}
            </div>
          </div>
          <p className="text-base text-muted-foreground">{description}</p>
        </header>
        <div className="flex flex-col gap-6">{children}</div>
        <footer className="mt-16 flex items-center justify-between border-t pt-6 text-sm">
          {prev ? (
            <Link href={prev.href} className="flex items-center gap-2 text-muted-foreground hover:text-foreground">
              <ArrowLeft className="size-4" /> {prev.title}
            </Link>
          ) : (
            <span />
          )}
          {next && (
            <Link href={next.href} className="flex items-center gap-2 text-muted-foreground hover:text-foreground">
              {next.title} <ArrowRight className="size-4" />
            </Link>
          )}
        </footer>
      </article>
      <aside className="sticky top-16 hidden h-[calc(100vh-4rem)] w-[272px] flex-none overflow-y-auto px-6 pt-8 xl:block">
        <DocsToc />
      </aside>
    </div>
  );
}

type Crumb = { title: string; href?: string };

const DOCS_ROOT = "/docs";

/** Name of the docs page routed at `path`, from the sidebar nav; undefined when none exists. */
function navTitle(path: string) {
  // A section whose first item is its index ("/docs/forms" is the "Overview" of "Forms") lends
  // the section's name, so the crumb reads "Forms" rather than "Overview".
  const section = docsNav.find((s) => s.items[0]?.href === path);
  if (section && path !== DOCS_ROOT) return section.title;
  return flatNav.find((item) => item.href === path)?.title;
}

// Each path segment between "/docs" and the page becomes a crumb, so "/docs/ai-elements/chat"
// reads "Docs > AI Elements > Chat". A crumb links only when a docs page exists at its path.
function crumbsFor(href: string, title: string): Crumb[] {
  const crumbs: Crumb[] = [{ title: "Docs", href: href === DOCS_ROOT ? undefined : DOCS_ROOT }];
  const segments = href.startsWith(`${DOCS_ROOT}/`) ? href.slice(DOCS_ROOT.length + 1).split("/") : [];
  segments.slice(0, -1).forEach((segment, i) => {
    const path = `${DOCS_ROOT}/${segments.slice(0, i + 1).join("/")}`;
    const name = navTitle(path);
    crumbs.push({ title: name ?? segment.replace(/-/g, " "), href: name ? path : undefined });
  });
  crumbs.push({ title });
  return crumbs;
}

function DocsBreadcrumb({ href, title }: { href: string; title: string }) {
  const crumbs = crumbsFor(href, title);
  return (
    <nav aria-label="Breadcrumb">
      <ol className="flex flex-wrap items-center gap-1.5 text-sm text-muted-foreground">
        {crumbs.map((crumb, i) => {
          const last = i === crumbs.length - 1;
          return (
            <li key={`${i}-${crumb.title}`} className="flex items-center gap-1.5">
              {last ? (
                <span aria-current="page" className="text-foreground">
                  {crumb.title}
                </span>
              ) : crumb.href ? (
                <Link href={crumb.href} className="transition-colors hover:text-foreground">
                  {crumb.title}
                </Link>
              ) : (
                <span className="capitalize">{crumb.title}</span>
              )}
              {!last && <ChevronRight aria-hidden className="size-3.5" />}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}

function PagerButton({ href, label, icon }: { href: string; label: string; icon: React.ReactNode }) {
  return (
    <Link
      href={href}
      aria-label={label}
      title={label}
      className="inline-flex size-7 items-center justify-center rounded-md bg-secondary text-secondary-foreground transition-colors hover:bg-secondary/80"
    >
      {icon}
    </Link>
  );
}

function slug(children: React.ReactNode) {
  const text = typeof children === "string" ? children : Array.isArray(children) ? children.join("") : "";
  return text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

export function H2({ children }: { children: React.ReactNode }) {
  return (
    <h2 id={slug(children) || undefined} className="mt-6 scroll-mt-24 text-[1.17rem] font-semibold tracking-tight">
      {children}
    </h2>
  );
}

export function H3({ children }: { children: React.ReactNode }) {
  return (
    <h3 id={slug(children) || undefined} className="mt-4 scroll-mt-24 text-base font-semibold tracking-tight">
      {children}
    </h3>
  );
}

export function P({ children }: { children: React.ReactNode }) {
  return <p className="leading-7 text-foreground/90">{children}</p>;
}

export function Code({ children }: { children: React.ReactNode }) {
  return <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-[0.85em]">{children}</code>;
}

export function Steps({ children }: { children: React.ReactNode }) {
  return <ol className="ml-3 flex flex-col gap-8 border-l pl-8 [counter-reset:step]">{children}</ol>;
}

export function Step({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <li className="relative flex flex-col gap-3 [counter-increment:step] before:absolute before:-left-[45px] before:flex before:size-7 before:items-center before:justify-center before:rounded-full before:border before:bg-background before:font-mono before:text-xs before:content-[counter(step)]">
      <h3 className="font-semibold">{title}</h3>
      {children}
    </li>
  );
}
