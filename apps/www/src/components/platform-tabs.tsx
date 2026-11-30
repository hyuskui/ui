import Link from "next/link";

/**
 * The component pages cover desktop and web together: the same GPUI code draws the same
 * component on macOS, Windows, Linux and in the browser (WebGPU or WebGL2). iOS and Android
 * get their own native components, so they link out to their own pages.
 */
const mobile = [
  { label: "iOS", href: "/docs/ios" },
  { label: "Android", href: "/docs/android" },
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
          className="border-b-2 border-transparent pt-1 pb-0.5 text-base font-medium text-muted-foreground transition-colors hover:text-foreground"
        >
          {p.label}
        </Link>
      ))}
    </div>
  );
}
