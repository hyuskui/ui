import type { Metadata } from "next";
import Link from "next/link";

import { DocsPage } from "@/components/docs-page";
import { docsNav } from "@/lib/docs-nav";
import { pageMetadata } from "@/lib/metadata";

const description = "Every component in hyuskui. Add any of them with cargo hyuskui add.";

export const metadata: Metadata = pageMetadata({ title: "Components", description, path: "/docs/components" });

export default function ComponentsPage() {
  const components = docsNav.find((section) => section.title === "Components")?.items ?? [];

  return (
    <DocsPage href="/docs/components" title="Components" description={description}>
      <div className="grid grid-cols-2 gap-x-8 gap-y-1 sm:grid-cols-3">
        {components.map((item) => (
          <Link
            key={item.href}
            href={item.href}
            className="py-2 text-sm font-medium underline-offset-4 transition-colors hover:underline"
          >
            {item.title}
          </Link>
        ))}
      </div>
    </DocsPage>
  );
}
