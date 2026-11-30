import { ChartCard } from "@/components/chart-card";
import { CodeBlock } from "@/components/code-block";
import { CopyButton } from "@/components/copy-button";
import { ViewCode } from "@/components/view-code";
import type { ChartExample } from "@/lib/charts";

/**
 * One gallery card, as on ui.shadcn.com/charts: a toolbar with the chart type, Re-run, Copy and
 * View Code, over the live GPUI example. The card itself is drawn by GPUI in the preview.
 */
export function ChartDisplay({
  example,
  label,
  height,
  className,
}: {
  example: ChartExample;
  label: string;
  height: number;
  className?: string;
}) {
  return (
    <ChartCard
      name={`charts/${example.name}`}
      label={label}
      height={height}
      className={className}
      actions={
        <>
          <CopyButton value={example.code} />
          <span className="h-4 w-px bg-border" />
          <ViewCode title={example.title}>
            <CodeBlock code={example.code} className="rounded-none border-0" />
          </ViewCode>
        </>
      }
    />
  );
}
