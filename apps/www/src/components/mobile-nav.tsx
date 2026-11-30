"use client";

import { Menu, X } from "lucide-react";
import Link from "next/link";
import { useState } from "react";

import { docsNav } from "@/lib/docs-nav";

export function MobileNav() {
  const [open, setOpen] = useState(false);
  return (
    <div className="md:hidden">
      <button
        type="button"
        aria-label="Open menu"
        onClick={() => setOpen(true)}
        className="-ml-2 inline-flex size-8 items-center justify-center rounded-md hover:bg-accent"
      >
        <Menu className="size-4" />
      </button>
      {open && (
        <div className="fixed inset-0 z-50 overflow-y-auto bg-background p-6">
          <button
            type="button"
            aria-label="Close menu"
            onClick={() => setOpen(false)}
            className="mb-6 inline-flex size-8 items-center justify-center rounded-md hover:bg-accent"
          >
            <X className="size-4" />
          </button>
          {docsNav.map((section) => (
            <div key={section.title} className="mb-6">
              <p className="mb-2 text-sm font-medium">{section.title}</p>
              {section.items.map((item) => (
                <Link
                  key={item.href}
                  href={item.href}
                  onClick={() => setOpen(false)}
                  className="block py-1.5 text-sm text-muted-foreground hover:text-foreground"
                >
                  {item.title}
                </Link>
              ))}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
