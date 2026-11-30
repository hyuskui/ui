"use client";

/**
 * HTML/Tailwind replicas of the GPUI components in /registry.
 * Sizes, radii and colors mirror registry/ui/*.rs so the browser preview
 * matches what the native widget draws.
 */
import { useLayoutEffect, useRef, useState } from "react";

import { cn } from "@/lib/utils";

type ButtonVariant = "default" | "secondary" | "outline" | "ghost" | "destructive";
type ButtonSize = "sm" | "md" | "lg";

export function HButton({
  children,
  variant = "default",
  size = "md",
  disabled,
  onClick,
}: {
  children: React.ReactNode;
  variant?: ButtonVariant;
  size?: ButtonSize;
  disabled?: boolean;
  onClick?: () => void;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "inline-flex items-center justify-center gap-2 rounded-lg text-sm font-medium whitespace-nowrap transition-colors disabled:cursor-not-allowed disabled:opacity-50",
        size === "sm" && "h-8 px-3",
        size === "md" && "h-9 px-4",
        size === "lg" && "h-10 px-6",
        variant === "default" && "bg-primary text-primary-foreground hover:bg-primary/90",
        variant === "secondary" && "bg-secondary text-secondary-foreground hover:bg-secondary/80",
        variant === "outline" && "border border-input bg-background hover:bg-accent",
        variant === "ghost" && "hover:bg-accent",
        variant === "destructive" && "bg-destructive text-white hover:bg-destructive/90",
      )}
    >
      {children}
    </button>
  );
}

export function HBadge({
  children,
  variant = "default",
}: {
  children: React.ReactNode;
  variant?: "default" | "secondary" | "outline" | "destructive";
}) {
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-md border border-transparent px-2 py-0.5 text-xs font-semibold",
        variant === "default" && "bg-primary text-primary-foreground",
        variant === "secondary" && "bg-secondary text-secondary-foreground",
        variant === "outline" && "border-border",
        variant === "destructive" && "bg-destructive text-white",
      )}
    >
      {children}
    </span>
  );
}

export function HCard({
  title,
  description,
  children,
  footer,
  className,
}: {
  title?: string;
  description?: string;
  children?: React.ReactNode;
  footer?: React.ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("flex flex-col gap-6 rounded-xl border bg-card py-6 shadow-sm", className)}>
      {(title || description) && (
        <div className="flex flex-col gap-1.5 px-6">
          {title && <div className="font-semibold leading-none">{title}</div>}
          {description && <div className="text-sm text-muted-foreground">{description}</div>}
        </div>
      )}
      {children && <div className="px-6">{children}</div>}
      {footer && <div className="flex items-center px-6">{footer}</div>}
    </div>
  );
}

export function HAlert({
  title,
  description,
  variant = "default",
}: {
  title: string;
  description?: string;
  variant?: "default" | "destructive";
}) {
  return (
    <div className="flex w-full flex-col gap-0.5 rounded-lg border bg-card px-4 py-3 text-sm">
      <div className={cn("font-medium", variant === "destructive" && "text-destructive")}>{title}</div>
      {description && (
        <div className={variant === "destructive" ? "text-destructive/90" : "text-muted-foreground"}>
          {description}
        </div>
      )}
    </div>
  );
}

export function HCheckbox({
  checked,
  onChange,
  label,
  disabled,
}: {
  checked: boolean;
  onChange?: (next: boolean) => void;
  label?: string;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      disabled={disabled}
      onClick={() => onChange?.(!checked)}
      className="flex items-center gap-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
    >
      <span
        className={cn(
          "flex size-4 items-center justify-center rounded border text-[10px] leading-none",
          checked ? "border-primary bg-primary text-primary-foreground" : "border-input",
        )}
      >
        {checked && "✓"}
      </span>
      {label}
    </button>
  );
}

export function HSwitch({
  on,
  onChange,
  label,
  disabled,
}: {
  on: boolean;
  onChange?: (next: boolean) => void;
  label?: string;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      disabled={disabled}
      onClick={() => onChange?.(!on)}
      className="flex items-center gap-2 text-sm disabled:cursor-not-allowed disabled:opacity-50"
    >
      <span
        className={cn(
          "flex h-[18px] w-8 items-center rounded-full px-0.5 transition-colors",
          on ? "justify-end bg-primary" : "bg-input",
        )}
      >
        <span className={cn("size-3.5 rounded-full shadow-sm", on ? "bg-primary-foreground" : "bg-background")} />
      </span>
      {label}
    </button>
  );
}

export function HTabs({
  tabs,
  selected,
  onSelect,
}: {
  tabs: string[];
  selected: number;
  onSelect: (ix: number) => void;
}) {
  // Mirrors registry/ui/tabs.rs: the active pill slides over 200ms with an ease-out-quint curve.
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const [pill, setPill] = useState<{ left: number; width: number } | null>(null);

  useLayoutEffect(() => {
    const measure = () => {
      const el = refs.current[selected];
      if (el) setPill({ left: el.offsetLeft, width: el.offsetWidth });
    };
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, [selected, tabs]);

  return (
    <div role="tablist" className="relative inline-flex h-9 items-center gap-0.5 rounded-lg bg-muted p-[3px]">
      {pill && (
        <span
          aria-hidden
          className="absolute top-[3px] bottom-[3px] rounded-md bg-background shadow-sm transition-[left,width] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none"
          style={{ left: pill.left, width: pill.width }}
        />
      )}
      {tabs.map((tab, ix) => (
        <button
          key={tab}
          ref={(el) => {
            refs.current[ix] = el;
          }}
          type="button"
          role="tab"
          aria-selected={ix === selected}
          onClick={() => onSelect(ix)}
          className={cn(
            "relative z-10 flex h-full items-center rounded-md px-3 text-sm font-medium transition-colors",
            ix === selected ? "text-foreground" : "text-muted-foreground hover:text-foreground",
            ix === selected && !pill && "bg-background shadow-sm",
          )}
        >
          {tab}
        </button>
      ))}
    </div>
  );
}

export function HAvatar({ initials, src, size = 32 }: { initials: string; src?: string; size?: number }) {
  return (
    <span
      className="flex flex-none items-center justify-center overflow-hidden rounded-full bg-muted text-sm font-medium text-muted-foreground"
      style={{ width: size, height: size }}
    >
      {src ? (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={src} alt={initials} className="size-full object-cover" />
      ) : (
        initials
      )}
    </span>
  );
}

export function HSeparator({ vertical }: { vertical?: boolean }) {
  return <div className={cn("flex-none bg-border", vertical ? "h-full w-px" : "h-px w-full")} />;
}

export function HKbd({ children }: { children: React.ReactNode }) {
  return (
    <kbd className="inline-flex h-5 items-center rounded border bg-muted px-1.5 font-sans text-xs font-medium text-muted-foreground">
      {children}
    </kbd>
  );
}
