"use client";

import { ChartArea, RotateCcw } from "lucide-react";
import { useState } from "react";

import { GpuiPreview } from "@/components/gpui-preview";
import { cn } from "@/lib/utils";

/**
 * A charts gallery card: the toolbar (chart type, Re-run, then the actions passed in) over the
 * live GPUI chart. Re-run sits in the toolbar rather than over the chart's card, and reloads
 * the preview so the chart draws itself in again.
 */
export function ChartCard({
  name,
  label,
  height,
  actions,
  className,
}: {
  name: string;
  label: string;
  height: number;
  actions: React.ReactNode;
  className?: string;
}) {
  const [run, setRun] = useState(0);
  return (
    <div className={cn("flex min-w-0 flex-col gap-2", className)}>
      <div className="flex h-8 items-center gap-2 px-6 text-sm text-muted-foreground">
        <ChartArea className="size-4" />
        <span className="truncate">{label}</span>
        <div className="ml-auto flex items-center gap-1">
          <button
            type="button"
            aria-label="Re-run animation"
            title="Re-run animation"
            onClick={() => setRun((n) => n + 1)}
            className="inline-flex size-7 items-center justify-center rounded-md active:scale-90 transition-[color,background-color,scale] duration-150 hover:bg-accent hover:text-foreground"
          >
            <RotateCcw
            className="size-3.5 transition-transform duration-500 ease-out"
            style={{ transform: `rotate(${-360 * run}deg)` }}
          />
          </button>
          {actions}
        </div>
      </div>
      <GpuiPreview name={name} height={height} pageScroll run={run} />
    </div>
  );
}
