import Link from "next/link";

/**
 * The component pages cover desktop and web together: the same GPUI code draws the same
 * component on macOS, Windows, Linux and in the browser (WebGPU or WebGL2). iOS has its own
 * touch-first set, and Android will too, so they link out to their own pages.
 */
const mobile = [
  { label: "iOS", href: "/docs/ios", soon: false },
  { label: "Android", href: "/docs/android", soon: true },
] as const;

export function PlatformTabs() {
  return (
    <div aria-label="Platform" className="flex items-center gap-6">
      <span
        aria-current="page"
        title="macOS, Windows, Linux, and the web via WebAssembly. Same GPUI code, same component."
        className="border-b-2 border-foreground pt-1 pb-0.5 text-base font-medium text-foreground"
      >
        Desktop &amp; Web
      </span>
      {mobile.map((p) => (
        <Link
          key={p.href}
          href={p.href}
          title={p.soon ? "Coming soon" : undefined}
          className="inline-flex items-start gap-1 border-b-2 border-transparent pt-1 pb-0.5 text-base font-medium text-muted-foreground transition-colors hover:text-foreground"
        >
          {p.label}
          {p.soon && <span className="text-[10px] leading-4 font-normal tracking-wide uppercase">Soon</span>}
        </Link>
      ))}
    </div>
  );
}
