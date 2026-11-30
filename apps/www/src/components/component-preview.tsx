"use client";

import { useState } from "react";

import { cn } from "@/lib/utils";

/** Preview / Code tabs. `preview` and `code` are rendered on the server and passed in. */
export function ComponentPreview({ preview, code }: { preview: React.ReactNode; code: React.ReactNode }) {
  const [tab, setTab] = useState<"preview" | "code">("preview");
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center justify-between">
        <div className="flex gap-4 text-sm">
          {(["preview", "code"] as const).map((t) => (
            <button
              key={t}
              type="button"
              onClick={() => setTab(t)}
              className={cn(
                "border-b-2 pb-1 font-medium capitalize transition-colors",
                tab === t ? "border-ember text-foreground" : "border-transparent text-muted-foreground hover:text-foreground",
              )}
            >
              {t}
            </button>
          ))}
        </div>
        <span className="text-xs text-muted-foreground">Rendered by GPUI, compiled to WebAssembly</span>
      </div>
      <div className={tab === "preview" ? "block" : "hidden"}>
        <div className="overflow-hidden rounded-lg border">
          {preview}
        </div>
      </div>
      <div className={tab === "code" ? "block" : "hidden"}>{code}</div>
    </div>
  );
}
