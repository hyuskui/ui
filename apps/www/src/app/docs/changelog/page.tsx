import { Rss } from "lucide-react";
import type { Metadata } from "next";

import { DocsPage } from "@/components/docs-page";
import { changelog, entryHeading } from "@/lib/changelog";
import { pageMetadata } from "@/lib/metadata";

const description = "Latest updates and announcements.";

export const metadata: Metadata = {
  ...pageMetadata({ title: "Changelog", description, path: "/docs/changelog" }),
  alternates: { types: { "application/rss+xml": "/rss.xml" } },
};

function slug(text: string) {
  return text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

export default function ChangelogPage() {
  return (
    <DocsPage
      href="/docs/changelog"
      title="Changelog"
      description={description}
      badge={
        <a
          href="/rss.xml"
          className="inline-flex h-7 items-center gap-1.5 rounded-md border px-2.5 text-sm font-medium transition-colors hover:bg-accent"
        >
          <Rss className="size-3.5" />
          RSS
        </a>
      }
    >
      {changelog.map((entry) => {
        const heading = entryHeading(entry);
        return (
          <section key={heading} className="flex flex-col gap-6 border-b pb-12 last:border-0">
            <h2 id={slug(heading)} className="scroll-mt-24 text-xl font-semibold tracking-tight">
              <a href={`#${slug(heading)}`}>{heading}</a>
            </h2>
            {entry.body}
          </section>
        );
      })}
    </DocsPage>
  );
}
