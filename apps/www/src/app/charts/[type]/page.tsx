import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { charts } from "@/__registry__/charts";
import { ChartDisplay } from "@/components/chart-display";
import { chartTypes } from "@/lib/charts";
import { pageMetadata } from "@/lib/metadata";
import { cn } from "@/lib/utils";

/** Tabs that have at least one example. */
const available = chartTypes.filter((type) => charts.some((chart) => chart.type === type.slug));

/** Grid cells are a fixed height, so iframes never have to report their size. */
const CARD_HEIGHT = 520;
const WIDE_HEIGHT = 500;
/** Market blocks are taller than a chart card: an 18-level ladder, or a header over the plot. */
const TALL_HEIGHT: Record<string, number> = { orderbook: 560, portfolio: 560 };

export function generateStaticParams() {
  return available.map((type) => ({ type: type.slug }));
}

export async function generateMetadata({ params }: PageProps<"/charts/[type]">): Promise<Metadata> {
  const { type } = await params;
  const chartType = available.find((t) => t.slug === type);
  return chartType
    ? pageMetadata({
        title: chartType.title,
        description: `${chartType.title} for GPUI, drawn natively. Copy and paste into your apps.`,
        path: `/charts/${type}`,
      })
    : {};
}

export default async function ChartsPage({ params }: PageProps<"/charts/[type]">) {
  const { type } = await params;
  const chartType = available.find((t) => t.slug === type);
  if (!chartType) notFound();
  const examples = charts.filter((chart) => chart.type === type);

  return (
    <main>
      <section className="mx-auto flex max-w-3xl flex-col items-center gap-4 px-4 pt-16 pb-12 text-center md:pt-24">
        <h1 className="text-4xl font-semibold tracking-tight text-balance md:text-5xl">Beautiful Charts &amp; Graphs</h1>
        <p className="max-w-xl text-base text-balance text-foreground md:text-lg">
          A collection of ready-to-use chart components drawn natively in GPUI. From basic charts to rich data
          displays, copy and paste into your apps.
        </p>
        <div className="flex items-center gap-2 pt-2">
          <a
            href="#charts"
            className="inline-flex h-8 items-center rounded-full bg-primary px-3 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90"
          >
            Browse Charts
          </a>
          <Link
            href="/docs/components/chart"
            className="inline-flex h-8 items-center rounded-full bg-secondary px-3 text-sm font-medium text-secondary-foreground transition-colors hover:bg-accent"
          >
            Documentation
          </Link>
        </div>
      </section>

      <section id="charts" className="mx-auto max-w-[1400px] scroll-mt-16 px-4 pb-24 md:px-8">
        <nav className="flex gap-6 overflow-x-auto px-6 pb-6 text-sm md:text-base" aria-label="Chart types">
          {available.map((t) => (
            <Link
              key={t.slug}
              href={`/charts/${t.slug}#charts`}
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

        <div className="grid gap-10 md:grid-cols-2 md:gap-6 lg:grid-cols-3 xl:gap-10">
          {examples.map((example) => {
            // An interactive chart spans the row, as on shadcn's page.
            const wide = example.name.endsWith("_interactive");
            return (
              <ChartDisplay
                key={example.name}
                example={example}
                label={chartType.label}
                height={TALL_HEIGHT[type] ?? (wide ? WIDE_HEIGHT : CARD_HEIGHT)}
                className={wide ? "md:col-span-2 lg:col-span-3" : undefined}
              />
            );
          })}
        </div>
      </section>
    </main>
  );
}
