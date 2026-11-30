"use client";

import { ExternalLink, RotateCcw } from "lucide-react";
import { useTheme } from "next-themes";
import { useState } from "react";

import { CopyButton } from "@/components/copy-button";
import { GpuiPreview } from "@/components/gpui-preview";
import type { Block } from "@/lib/blocks";
import { cn } from "@/lib/utils";

/** shadcn's block previews are a desktop-sized frame; the block fills it like an app window. */
const PREVIEW_HEIGHT = 800;

/**
 * One block on the gallery, as on ui.shadcn.com/blocks: its description and a Preview/Code
 * toggle, then Open in New Tab, Re-run and Copy, over a full-width live GPUI preview.
 */
export function BlockDisplay({ block, code }: { block: Block; code: React.ReactNode }) {
  const [view, setView] = useState<"preview" | "code">("preview");
  const [run, setRun] = useState(0);
  const { resolvedTheme } = useTheme();
  const theme = resolvedTheme === "dark" ? "dark" : "light";

  return (
    <section id={block.id} className="flex scroll-mt-24 flex-col gap-4">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 px-2">
        <a href={`#${block.id}`} className="text-sm font-medium underline-offset-2 hover:underline">
          {block.description}
        </a>
        <div className="flex h-8 items-center rounded-lg bg-muted p-0.5 text-sm">
          {(["preview", "code"] as const).map((v) => (
            <button
              key={v}
              type="button"
              aria-pressed={view === v}
              onClick={() => setView(v)}
              className={cn(
                "h-7 rounded-md px-2.5 font-medium capitalize transition-colors",
                view === v ? "bg-background text-foreground shadow-xs" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {v}
            </button>
          ))}
        </div>
        <span className="hidden h-4 w-px bg-border md:block" />
        <span className="hidden font-mono text-xs text-muted-foreground md:block">{block.id}</span>
        <div className="ml-auto flex items-center gap-1 text-muted-foreground">
          <a
            href={`/previews/index.html?c=${encodeURIComponent(`blocks/${block.name}`)}&theme=${theme}`}
            target="_blank"
            rel="noreferrer"
            aria-label="Open in New Tab"
            title="Open in New Tab"
            className="inline-flex size-7 items-center justify-center rounded-md transition-colors hover:bg-accent hover:text-foreground"
          >
            <ExternalLink className="size-3.5" />
          </a>
          <button
            type="button"
            aria-label="Refresh Preview"
            title="Refresh Preview"
            onClick={() => {
              setView("preview");
              setRun((n) => n + 1);
            }}
            className="inline-flex size-7 items-center justify-center rounded-md transition-[color,background-color,scale] duration-150 hover:bg-accent hover:text-foreground active:scale-90"
          >
            <RotateCcw
              className="size-3.5 transition-transform duration-500 ease-out"
              style={{ transform: `rotate(${-360 * run}deg)` }}
            />
          </button>
          <span className="h-4 w-px bg-border" />
          <span className="pl-1 text-xs">Copy code</span>
          <CopyButton value={block.code} />
        </div>
      </div>
      <div className="overflow-hidden rounded-xl border">
        <div className={view === "preview" ? "block" : "hidden"}>
          <GpuiPreview name={`blocks/${block.name}`} height={PREVIEW_HEIGHT} run={run} />
        </div>
        {view === "code" && <div className="max-h-[800px] overflow-auto">{code}</div>}
      </div>
    </section>
  );
}
