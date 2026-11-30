import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { blocks } from "@/__registry__/blocks";
import { BlockCodeView } from "@/components/block-code-view";
import { BlockDisplay } from "@/components/block-display";
import { highlight } from "@/lib/highlight";
import { blockFiles } from "@/lib/block-files";
import { blockTypes } from "@/lib/blocks";
import { pageMetadata } from "@/lib/metadata";
import { cn } from "@/lib/utils";

/** Matches the preview frame, so Preview and Code swap without the page jumping. */
const PREVIEW_HEIGHT = 800;

/** The blocks on a tab: Featured collects blocks marked `@featured`; the others go by type. */
function blocksFor(slug: string) {
  return slug === "featured" ? blocks.filter((block) => block.featured) : blocks.filter((block) => block.type === slug);
}

/** Tabs that have at least one block. */
const available = blockTypes.filter((type) => blocksFor(type.slug).length > 0);

export function generateStaticParams() {
  return available.map((type) => ({ type: type.slug }));
}

export async function generateMetadata({ params }: PageProps<"/blocks/[type]">): Promise<Metadata> {
  const { type } = await params;
  const blockType = available.find((t) => t.slug === type);
  return blockType
    ? pageMetadata({
        title: blockType.slug === "featured" ? "Blocks" : `${blockType.title} Blocks`,
        description: "Clean, modern building blocks for GPUI apps. Copy and paste into your apps.",
        path: `/blocks/${type}`,
      })
    : {};
}

export default async function BlocksPage({ params }: PageProps<"/blocks/[type]">) {
  const { type } = await params;
  const blockType = available.find((t) => t.slug === type);
  if (!blockType) notFound();
  const shown = await Promise.all(
    blocksFor(type).map(async (block) => ({
      block,
      files: await Promise.all(
        blockFiles(block).map(async (file) => ({ ...file, html: await highlight(file.code.trimEnd(), "rust") })),
      ),
    })),
  );

  return (
    <main>
      <section className="mx-auto flex max-w-3xl flex-col items-center gap-4 px-4 pt-16 pb-12 text-center md:pt-24">
        <h1 className="text-4xl font-semibold tracking-tight text-balance md:text-5xl">Building Blocks for GPUI</h1>
        <p className="max-w-xl text-base text-balance text-foreground md:text-lg">
          Clean, modern building blocks. Copy and paste into your apps. Drawn natively by GPUI. Open Source. Free
          forever.
        </p>
        <div className="flex items-center gap-2 pt-2">
          <a
            href="#blocks"
            className="inline-flex h-8 items-center rounded-full bg-primary px-3 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
          >
            Browse Blocks
          </a>
          <Link
            href="/docs/components"
            className="inline-flex h-8 items-center rounded-full bg-secondary px-3 text-sm font-medium text-secondary-foreground transition-colors hover:bg-accent"
          >
            View Components
          </Link>
        </div>
      </section>

      <section id="blocks" className="mx-auto max-w-[1400px] scroll-mt-16 px-4 pb-24 md:px-8">
        <nav className="flex gap-6 overflow-x-auto px-2 pb-8 text-sm md:text-base" aria-label="Block types">
          {available.map((t) => (
            <Link
              key={t.slug}
              href={`/blocks/${t.slug}#blocks`}
              aria-current={t.slug === type ? "page" : undefined}
              className={cn(
                "shrink-0 font-medium transition-colors hover:text-foreground",
                t.slug === type ? "text-foreground" : "text-muted-foreground",
              )}
            >
              {t.title}
            </Link>
          ))}
        </nav>

        <div className="flex flex-col gap-16">
          {shown.map(({ block, files }) => (
            <BlockDisplay key={block.name} block={block} code={<BlockCodeView files={files} height={PREVIEW_HEIGHT} />} />
          ))}
        </div>
        {type === "featured" && (
          <div className="flex justify-center pt-16">
            <Link
              href="/blocks/sidebar#blocks"
              className="inline-flex h-8 items-center rounded-md border px-3 text-sm font-medium shadow-xs transition-colors hover:bg-accent"
            >
              Browse more blocks
            </Link>
          </div>
        )}
      </section>
    </main>
  );
}
