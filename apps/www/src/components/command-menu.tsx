"use client";

import { ArrowRight, Blocks, ChartArea, CornerDownLeft, FileText, Laptop, Moon, Search, Shapes, Sparkles, Sun, Wallet } from "lucide-react";
import { useRouter } from "next/navigation";
import { useTheme } from "next-themes";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { cn } from "@/lib/utils";

export type CommandItem = { title: string; href: string; keywords?: string };
export type CommandGroup = { heading: string; icon: "page" | "component" | "block" | "chart" | "ai" | "crypto"; items: CommandItem[] };

const icons = { page: FileText, component: Shapes, block: Blocks, chart: ChartArea, ai: Sparkles, crypto: Wallet };

type Entry =
  | { kind: "link"; group: string; icon: CommandGroup["icon"]; title: string; href: string; keywords: string }
  | { kind: "theme"; group: string; title: string; theme: "light" | "dark" | "system" };

/**
 * How well `query` matches `text`: higher is better, 0 is no match. Prefix beats word prefix
 * beats substring; titles (`fuzzy`) also match letters in order, like "dlg" for Dialog.
 */
function score(text: string, query: string, fuzzy = true) {
  const t = text.toLowerCase();
  if (t.startsWith(query)) return 3;
  if (t.split(/\s+/).some((word) => word.startsWith(query))) return 2.5;
  if (t.includes(query)) return 2;
  if (!fuzzy) return 0;
  let at = 0;
  for (const ch of query) {
    at = t.indexOf(ch, at);
    if (at < 0) return 0;
    at++;
  }
  return 1;
}

/**
 * The header's "Search documentation..." button and the command palette it opens, like
 * ui.shadcn.com's: ⌘K or / opens it, typing filters every page, component, block and chart,
 * arrow keys move, Enter goes.
 */
export function CommandMenu({ groups }: { groups: CommandGroup[] }) {
  const router = useRouter();
  const { setTheme } = useTheme();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const list = useRef<HTMLDivElement>(null);

  const entries = useMemo<Entry[]>(
    () => [
      ...groups.flatMap((group) =>
        group.items.map(
          (item): Entry => ({
            kind: "link",
            group: group.heading,
            icon: group.icon,
            title: item.title,
            href: item.href,
            keywords: item.keywords ?? "",
          }),
        ),
      ),
      { kind: "theme", group: "Theme", title: "Light", theme: "light" },
      { kind: "theme", group: "Theme", title: "Dark", theme: "dark" },
      { kind: "theme", group: "Theme", title: "System", theme: "system" },
    ],
    [groups],
  );

  // Without a query everything shows in its groups; with one, the best matches lead each group.
  const results = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return entries;
    return entries
      .map((entry, ix) => {
        const best = Math.max(
          score(entry.title, q),
          score(entry.group, q, false) * 0.5,
          entry.kind === "link" ? score(entry.keywords, q, false) * 0.8 : 0,
        );
        return { entry, ix, best };
      })
      .filter((r) => r.best > 0)
      .sort((a, b) => b.best - a.best || a.ix - b.ix)
      .map((r) => r.entry);
  }, [entries, query]);

  // Groups in their first-appearance order, so a strong match pulls its group up.
  const grouped = useMemo(() => {
    const order: string[] = [];
    const byGroup = new Map<string, Entry[]>();
    for (const entry of results) {
      if (!byGroup.has(entry.group)) {
        byGroup.set(entry.group, []);
        order.push(entry.group);
      }
      byGroup.get(entry.group)!.push(entry);
    }
    return order.map((heading) => ({ heading, entries: byGroup.get(heading)! }));
  }, [results]);
  const flat = useMemo(() => grouped.flatMap((g) => g.entries), [grouped]);

  const close = useCallback(() => {
    setOpen(false);
    setQuery("");
    setActive(0);
  }, []);

  const run = useCallback(
    (entry: Entry) => {
      close();
      if (entry.kind === "link") router.push(entry.href);
      else setTheme(entry.theme);
    },
    [close, router, setTheme],
  );

  // ⌘K / Ctrl+K toggles; "/" opens unless you're typing somewhere.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const typing = target?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target?.tagName ?? "");
      if ((event.key === "k" && (event.metaKey || event.ctrlKey)) || (event.key === "/" && !typing)) {
        event.preventDefault();
        setOpen((was) => !was);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Lock the page behind the open palette.
  useEffect(() => {
    if (!open) return;
    const root = document.documentElement;
    const previous = root.style.overflow;
    root.style.overflow = "hidden";
    return () => {
      root.style.overflow = previous;
    };
  }, [open]);

  // Keep the highlighted row in view while arrowing through a long list.
  useEffect(() => {
    list.current?.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: "nearest" });
  }, [active]);

  const onInputKey = (event: React.KeyboardEvent) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive((i) => Math.min(i + 1, flat.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive((i) => Math.max(i - 1, 0));
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (flat[active]) run(flat[active]);
    } else if (event.key === "Escape") {
      event.preventDefault();
      close();
    }
  };

  let index = -1;
  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="relative inline-flex h-8 w-full items-center gap-2 rounded-md bg-muted/50 pr-12 pl-2.5 text-sm text-muted-foreground shadow-none transition-colors hover:bg-muted md:w-40 lg:w-56 dark:bg-card"
      >
        <span className="hidden lg:inline-flex">Search documentation...</span>
        <span className="inline-flex lg:hidden">Search...</span>
        <span className="absolute top-1/2 right-1.5 hidden -translate-y-1/2 items-center gap-1 sm:flex">
          <kbd className="pointer-events-none inline-flex h-5 items-center rounded border bg-background px-1 font-sans text-[11px] font-medium text-muted-foreground">
            ⌘
          </kbd>
          <kbd className="pointer-events-none inline-flex h-5 items-center rounded border bg-background px-1 font-sans text-[11px] font-medium text-muted-foreground">
            K
          </kbd>
        </span>
      </button>

      {open && (
        <div className="fixed inset-0 z-50 flex items-start justify-center px-4 pt-[15vh]" role="dialog" aria-modal="true" aria-label="Search">
          <div className="absolute inset-0 bg-black/50 backdrop-blur-[2px] transition-opacity duration-150 starting:opacity-0" onClick={close} />
          <div className="relative flex max-h-[min(480px,70vh)] w-full max-w-lg flex-col overflow-hidden rounded-xl border bg-background text-foreground shadow-2xl transition-[opacity,scale] duration-150 ease-out starting:scale-95 starting:opacity-0">
            <div className="flex items-center gap-2 border-b px-3">
              <Search className="size-4 shrink-0 text-muted-foreground" />
              <input
                autoFocus
                value={query}
                onChange={(event) => {
                  setQuery(event.target.value);
                  setActive(0);
                }}
                onKeyDown={onInputKey}
                placeholder="Search documentation..."
                aria-label="Search documentation"
                className="h-12 w-full bg-transparent text-sm outline-none placeholder:text-muted-foreground"
              />
            </div>
            <div ref={list} className="flex-1 overflow-y-auto p-1" role="listbox">
              {flat.length === 0 && <div className="py-10 text-center text-sm text-muted-foreground">No results found.</div>}
              {grouped.map((group) => (
                <div key={group.heading} className="pb-1">
                  <div className="px-2 pt-2 pb-1 text-xs font-medium text-muted-foreground">{group.heading}</div>
                  {group.entries.map((entry) => {
                    index++;
                    const i = index;
                    const Icon =
                      entry.kind === "link"
                        ? icons[entry.icon]
                        : entry.theme === "light"
                          ? Sun
                          : entry.theme === "dark"
                            ? Moon
                            : Laptop;
                    return (
                      <div
                        key={`${entry.group}-${entry.title}-${entry.kind === "link" ? entry.href : entry.theme}`}
                        data-index={i}
                        role="option"
                        aria-selected={i === active}
                        onMouseMove={() => i !== active && setActive(i)}
                        onClick={() => run(entry)}
                        className={cn(
                          "flex h-9 cursor-pointer items-center gap-2 rounded-md px-2 text-sm",
                          i === active && "bg-accent",
                        )}
                      >
                        <Icon className="size-4 shrink-0 text-muted-foreground" />
                        <span className="truncate">{entry.title}</span>
                        {i === active && <ArrowRight className="ml-auto size-3.5 shrink-0 text-muted-foreground" />}
                      </div>
                    );
                  })}
                </div>
              ))}
            </div>
            <div className="flex h-10 items-center gap-4 border-t bg-muted/30 px-3 text-xs text-muted-foreground">
              <span className="inline-flex items-center gap-1.5">
                <kbd className="inline-flex size-5 items-center justify-center rounded border bg-background">
                  <CornerDownLeft className="size-3" />
                </kbd>
                {flat[active]?.kind === "theme" ? "Set Theme" : "Go to Page"}
              </span>
              <span className="inline-flex items-center gap-1.5">
                <kbd className="inline-flex h-5 items-center rounded border bg-background px-1 font-sans">esc</kbd>
                Close
              </span>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
