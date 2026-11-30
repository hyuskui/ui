"use client";

import { useEffect, useState } from "react";

import { cn } from "@/lib/utils";

type Heading = { id: string; text: string; level: number };

/** "On This Page": built from the article's h2/h3 ids after render, highlighting the one in view. */
export function DocsToc() {
  const [headings, setHeadings] = useState<Heading[]>([]);
  const [active, setActive] = useState<string | null>(null);

  useEffect(() => {
    const els = [...document.querySelectorAll<HTMLElement>("article h2[id], article h3[id]")];
    const found = els.map((el) => ({ id: el.id, text: el.textContent ?? "", level: el.tagName === "H3" ? 3 : 2 }));
    // Headings exist only in the DOM, so reading them has to happen after mount.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setHeadings(found);
    const io = new IntersectionObserver(
      (entries) => {
        const visible = entries.filter((e) => e.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible[0]) setActive(visible[0].target.id);
      },
      { rootMargin: "-80px 0px -70% 0px" },
    );
    els.forEach((el) => io.observe(el));
    return () => io.disconnect();
  }, []);

  if (headings.length === 0) return null;
  return (
    <nav aria-label="On this page" className="flex flex-col gap-2">
      <p className="flex h-6 items-center text-xs font-medium text-muted-foreground">On This Page</p>
      <ul className="flex flex-col gap-2">
        {headings.map((h) => (
          <li key={h.id} className={h.level === 3 ? "pl-3" : undefined}>
            <a
              href={`#${h.id}`}
              className={cn(
                "text-[0.8rem] text-muted-foreground no-underline transition-colors hover:text-foreground",
                active === h.id && "text-foreground",
              )}
            >
              {h.text}
            </a>
          </li>
        ))}
      </ul>
    </nav>
  );
}
