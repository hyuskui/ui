"use client";

import { useState } from "react";

import { cn } from "@/lib/utils";

/** Command / Manual tabs, as on ui.shadcn.com component pages. */
export function InstallTabs({ command, manual }: { command: React.ReactNode; manual: React.ReactNode }) {
  const [tab, setTab] = useState<"command" | "manual">("command");
  return (
    <div className="flex flex-col gap-4">
      <div role="tablist" className="flex gap-6 border-b">
        {(["command", "manual"] as const).map((t) => (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={tab === t}
            onClick={() => setTab(t)}
            className={cn(
              "-mb-px border-b-2 pt-1 pb-3 text-base font-medium capitalize transition-colors",
              tab === t ? "border-foreground text-foreground" : "border-transparent text-muted-foreground hover:text-foreground",
            )}
          >
            {t}
          </button>
        ))}
      </div>
      <div className={tab === "command" ? "flex flex-col gap-4" : "hidden"}>{command}</div>
      <div className={tab === "manual" ? "flex flex-col gap-4" : "hidden"}>{manual}</div>
    </div>
  );
}
