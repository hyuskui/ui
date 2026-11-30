"use client";

import { useState } from "react";

import { cn } from "@/lib/utils";

/**
 * One card: the live preview on top, the example source underneath, collapsed behind a
 * "View Code" button (the layout of ui.shadcn.com component pages).
 */
export function ComponentPreview({ preview, code }: { preview: React.ReactNode; code: React.ReactNode }) {
  const [expanded, setExpanded] = useState(false);
  return (
    <div className="overflow-hidden rounded-xl border">
      {preview}
      <div className="relative border-t">
        <div className={cn("overflow-hidden", !expanded && "max-h-[110px]")}>{code}</div>
        {!expanded && (
          <div className="absolute inset-0 flex items-center justify-center bg-gradient-to-b from-transparent via-background/70 to-background">
            <button
              type="button"
              onClick={() => setExpanded(true)}
              className="h-8 rounded-md border bg-background px-3 text-sm font-medium shadow-sm transition-colors hover:bg-accent"
            >
              View Code
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
