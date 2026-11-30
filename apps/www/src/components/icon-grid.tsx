"use client";

import { Check, Search } from "lucide-react";
import { useState } from "react";

/** Every icon in `src/icons.rs`, filterable by name. Clicking one copies its constant's name. */
export function IconGrid({ icons }: { icons: { name: string; kind: "lucide" | "brand"; svg: string }[] }) {
  const [query, setQuery] = useState("");
  const [copied, setCopied] = useState<string | null>(null);
  const q = query.trim().toUpperCase().replace(/[\s-]+/g, "_");
  const shown = q ? icons.filter((icon) => icon.name.includes(q)) : icons;

  const copy = async (name: string) => {
    await navigator.clipboard.writeText(name);
    setCopied(name);
    setTimeout(() => setCopied((current) => (current === name ? null : current)), 1200);
  };

  return (
    <div className="flex flex-col gap-4">
      <label className="flex h-9 items-center gap-2 rounded-md border px-3 text-sm focus-within:ring-2 focus-within:ring-ring/50">
        <Search className="size-4 text-muted-foreground" />
        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder={`Search ${icons.length} icons...`}
          className="w-full bg-transparent outline-none placeholder:text-muted-foreground"
        />
      </label>
      <div className="grid grid-cols-3 gap-2 sm:grid-cols-4 md:grid-cols-5">
        {shown.map((icon) => (
          <button
            key={icon.name}
            type="button"
            title={`Copy ${icon.name}`}
            onClick={() => copy(icon.name)}
            className="group flex h-24 flex-col items-center justify-center gap-2.5 rounded-lg border px-1 text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
          >
            {copied === icon.name ? (
              <Check className="size-5 text-foreground" />
            ) : (
              <span className="size-5 [&>svg]:size-5" dangerouslySetInnerHTML={{ __html: icon.svg }} />
            )}
            <span className="w-full truncate px-1 font-mono text-[10px]">{copied === icon.name ? "Copied" : icon.name}</span>
          </button>
        ))}
      </div>
      {shown.length === 0 && <p className="py-8 text-center text-sm text-muted-foreground">No icons match.</p>}
    </div>
  );
}
