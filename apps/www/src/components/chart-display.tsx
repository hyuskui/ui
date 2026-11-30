import { ChartArea } from "lucide-react";

import { CodeBlock } from "@/components/code-block";
import { CopyButton } from "@/components/copy-button";
import { GpuiPreview } from "@/components/gpui-preview";
import { ViewCode } from "@/components/view-code";
import type { ChartExample } from "@/lib/charts";
import { cn } from "@/lib/utils";

/**
 * One gallery card, as on ui.shadcn.com/charts: a toolbar with the chart type, Copy and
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
    <div className={cn("flex min-w-0 flex-col gap-2", className)}>
      <div className="flex h-8 items-center gap-2 px-6 text-sm text-muted-foreground">
        <ChartArea className="size-4" />
        <span className="truncate">{label}</span>
        <div className="ml-auto flex items-center gap-1">
          <CopyButton value={example.code} />
          <span className="h-4 w-px bg-border" />
          <ViewCode title={example.title}>
            <CodeBlock code={example.code} className="rounded-none border-0" />
          </ViewCode>
        </div>
      </div>
      <GpuiPreview name={`charts/${example.name}`} height={height} pageScroll />
    </div>
  );
}
