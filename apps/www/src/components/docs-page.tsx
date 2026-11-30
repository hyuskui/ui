import { ArrowLeft, ArrowRight } from "lucide-react";
import Link from "next/link";

import { flatNav } from "@/lib/docs-nav";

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
    <article className="mx-auto w-full max-w-3xl min-w-0 py-10">
      <header className="mb-10 flex flex-col gap-3">
        <div className="flex items-center gap-3">
          <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
          {badge}
        </div>
        <p className="text-lg text-muted-foreground">{description}</p>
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
  );
}

export function H2({ children }: { children: React.ReactNode }) {
  return <h2 className="mt-6 border-b pb-2 text-xl font-semibold tracking-tight">{children}</h2>;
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
