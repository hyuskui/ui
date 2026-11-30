"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

import { docsNav } from "@/lib/docs-nav";
import { cn } from "@/lib/utils";

export function DocsSidebar() {
  const pathname = usePathname();
  return (
    <nav className="flex flex-col gap-4">
      {docsNav.map((section) => (
        <div key={section.title} className="flex flex-col">
          <p className="flex h-8 items-center px-2 text-xs font-medium text-muted-foreground">{section.title}</p>
          <ul className="flex flex-col gap-0.5">
            {section.items.map((item) => {
              const active = pathname === item.href;
              return (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "inline-flex h-[30px] w-fit items-center rounded-lg px-2 text-[0.8rem] font-medium text-foreground transition-colors hover:bg-accent",
                      active && "bg-accent",
                    )}
                  >
                    {item.title}
                    {item.soon && <span className="ml-1.5 text-[10px] font-normal tracking-wide text-muted-foreground uppercase">Soon</span>}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </nav>
  );
}
