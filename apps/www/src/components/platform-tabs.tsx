import { cn } from "@/lib/utils";

/** GPUI targets every platform below; only the web build is published so far. */
export const platforms = [
  { id: "desktop", label: "Desktop", note: "macOS, Linux, Windows. Coming soon." },
  { id: "ios", label: "iOS", note: "Coming soon." },
  { id: "android", label: "Android", note: "Coming soon. GPUI has no Android backend yet." },
  { id: "web", label: "Web", note: "WebAssembly with WebGPU or WebGL2." },
] as const;

export type Platform = (typeof platforms)[number]["id"];

export function PlatformTabs({ active = "web" }: { active?: Platform }) {
  return (
    <div role="tablist" aria-label="Platform" className="inline-flex w-fit items-center gap-1 rounded-lg bg-muted p-[3px]">
      {platforms.map((p) => {
        const isActive = p.id === active;
        const available = p.id === "web";
        return (
          <span
            key={p.id}
            role="tab"
            aria-selected={isActive}
            aria-disabled={!available}
            title={p.note}
            className={cn(
              "inline-flex h-7 items-center gap-1.5 rounded-md px-2.5 text-sm font-medium",
              isActive ? "bg-background text-foreground shadow-sm" : "text-muted-foreground",
              !available && "cursor-not-allowed opacity-60",
            )}
          >
            {p.label}
            {!available && <span className="text-[10px] font-normal uppercase tracking-wide">Soon</span>}
          </span>
        );
      })}
    </div>
  );
}
