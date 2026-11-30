import { cn } from "@/lib/utils";

/** The hyuskui mark: an eight-point star. Source in /brand. */
export const STAR_PATH = "M627 148 L700 432 L702 563 L815 563 L1086 637 L787 717 L890 882 L719 781 L627 1105 L536 781 L361 882 L463 719 L166 637 L452 555 L354 388 L535 497 Z";

export function Logo({ className }: { className?: string }) {
  return (
    <svg viewBox="136 136 982 982" aria-hidden="true" className={cn("size-6", className)}>
      <path d={STAR_PATH} fill="currentColor" />
    </svg>
  );
}
