"use client";

import { X } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";

/** A "View Code" button that slides the example's source in from the right, like shadcn's. */
export function ViewCode({ title, children }: { title: string; children: ReactNode }) {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && setOpen(false);
    window.addEventListener("keydown", onKey);
    const root = document.documentElement;
    const previous = root.style.overflow;
    root.style.overflow = "hidden";
    return () => {
      window.removeEventListener("keydown", onKey);
      root.style.overflow = previous;
    };
  }, [open]);

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="inline-flex h-7 items-center rounded-md border px-2.5 text-xs font-medium text-foreground shadow-xs transition-colors hover:bg-accent"
      >
        View Code
      </button>
      {open && (
        <div className="fixed inset-0 z-50" role="dialog" aria-modal="true" aria-label={`${title} code`}>
          <button type="button" aria-label="Close" className="absolute inset-0 bg-black/50" onClick={() => setOpen(false)} />
          <div className="absolute inset-y-0 right-0 flex w-full max-w-2xl flex-col border-l bg-background shadow-lg">
            <div className="flex h-14 items-center justify-between border-b px-4">
              <span className="text-sm font-medium">{title}</span>
              <button
                type="button"
                aria-label="Close"
                onClick={() => setOpen(false)}
                className="inline-flex size-8 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground"
              >
                <X className="size-4" />
              </button>
            </div>
            <div className="min-h-0 flex-1 overflow-auto [&_figure>div>div]:max-h-none">{children}</div>
          </div>
        </div>
      )}
    </>
  );
}
