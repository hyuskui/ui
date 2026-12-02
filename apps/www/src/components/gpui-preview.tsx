"use client";

import { RotateCcw } from "lucide-react";
import { useTheme } from "next-themes";
import { useEffect, useRef, useState } from "react";

import { Demo, demos } from "@/components/previews/demos";

/**
 * The real registry component, compiled from Rust to WebAssembly by apps/previews and drawn
 * by GPUI in an iframe. It loads when it scrolls into view and follows the site theme.
 * Browsers without WebGPU or WebGL2 get the HTML replica when one exists.
 */
export function GpuiPreview({
  name,
  height = 360,
  pageScroll = false,
  run: outerRun,
}: {
  name: string;
  height?: number;
  /** Let the mouse wheel scroll the page over this preview, for pages made of many previews. */
  pageScroll?: boolean;
  /**
   * Re-run count from a button the host draws itself, such as the charts gallery's toolbar.
   * When given, the preview hides its own corner button.
   */
  run?: number;
}) {
  const { resolvedTheme } = useTheme();
  const box = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const [visible, setVisible] = useState(false);
  // Which iframe URL has drawn its first frame; a theme change loads a new URL.
  const [readySrc, setReadySrc] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  // While a modal, sheet, drawer or menu is up, the frame covers the whole page like
  // shadcn's overlays do; the preview keeps drawing the demo where its box was. While only
  // toasts are up ("float"), it covers the page too so they sit in the page's corner, but the
  // page keeps scrolling and takes the pointer everywhere except over the demo and the toasts.
  const [expanded, setExpanded] = useState<false | "modal" | "float">(false);
  // Floating, whether the frame takes the pointer right now.
  const [grabbing, setGrabbing] = useState(true);
  // Where the floating toasts are, in page viewport coordinates.
  const toasts = useRef<DOMRect | null>(null);
  // Floating, how much of the frame's top the sticky site header covers.
  const [clipTop, setClipTop] = useState(0);
  // Bumped by the re-run button: a new frame URL restarts the demo from its initial state.
  const [ownRun, setRun] = useState(0);
  // The height the demo reports it needs; the box grows past `height` to fit it, like
  // shadcn's previews, and returns to `height` when the demo fits again.
  const [needed, setNeeded] = useState(0);
  const run = outerRun ?? ownRun;

  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const io = new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting) {
        setVisible(true);
        io.disconnect();
      }
    }, { rootMargin: "200px" });
    io.observe(el);
    return () => io.disconnect();
  }, []);

  useEffect(() => {
    const onMessage = (event: MessageEvent) => {
      if (event.source !== frame.current?.contentWindow) return;
      const state = event.data?.hyuskuiPreview;
      if (state === "ready") setReadySrc(frame.current?.getAttribute("src") ?? null);
      if (state === "unsupported" || state === "error") setFailed(true);
      if (state === "height" && typeof event.data.height === "number") setNeeded(event.data.height);
      if (state === "overlay") {
        const open = Boolean(event.data.open);
        const float = open && Boolean(event.data.float);
        const rect = box.current?.getBoundingClientRect();
        frame.current?.contentWindow?.postMessage(
          { hyuskuiHost: { expanded: open, float, x: rect?.left ?? 0, y: rect?.top ?? 0, w: rect?.width ?? 0, h: rect?.height ?? 0 } },
          "*",
        );
        if (!open) toasts.current = null;
        setGrabbing(true);
        setExpanded(open ? (event.data.float ? "float" : "modal") : false);
      }
      if (state === "toasts") {
        const { x, y, w, h } = event.data;
        toasts.current = new DOMRect(x, y, w, h);
      }
      // A wheel over the floating toasts: the page scrolls, the frame keeps the pointer.
      if (state === "scroll" && typeof event.data.scroll === "number") window.scrollBy(0, event.data.scroll);
      if (state === "passthrough") {
        setGrabbing(false);
        if (typeof event.data.scroll === "number" && event.data.scroll !== 0) window.scrollBy(0, event.data.scroll);
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  // Lock page scrolling while a modal covers the page, so the demo stays over its box.
  useEffect(() => {
    if (expanded !== "modal") return;
    const root = document.documentElement;
    const previous = root.style.overflow;
    root.style.overflow = "hidden";
    return () => {
      root.style.overflow = previous;
    };
  }, [expanded]);

  // Floating: the page scrolls, so tell the demo where its box went, and hand the pointer back
  // to the frame when it comes over the demo or the toasts.
  useEffect(() => {
    // clipTop only applies while floating, so a stale value needs no reset.
    if (expanded !== "float") return;
    const place = () => {
      // The frame sits above the sticky site header; clip it there so a demo scrolled up under
      // the header goes behind it, as its box does.
      setClipTop(Math.max(0, document.querySelector("[data-site-header]")?.getBoundingClientRect().bottom ?? 0));
      const rect = box.current?.getBoundingClientRect();
      if (!rect) return;
      frame.current?.contentWindow?.postMessage(
        { hyuskuiHost: { expanded: true, float: true, x: rect.left, y: rect.top, w: rect.width, h: rect.height } },
        "*",
      );
    };
    const inside = (rect: DOMRect | null | undefined, x: number, y: number) =>
      !!rect && x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom;
    const onMove = (event: PointerEvent) => {
      if (inside(box.current?.getBoundingClientRect(), event.clientX, event.clientY) || inside(toasts.current, event.clientX, event.clientY)) {
        setGrabbing(true);
      }
    };
    place();
    window.addEventListener("scroll", place, { passive: true, capture: true });
    window.addEventListener("resize", place);
    document.addEventListener("pointermove", onMove);
    return () => {
      window.removeEventListener("scroll", place, { capture: true });
      window.removeEventListener("resize", place);
      document.removeEventListener("pointermove", onMove);
    };
  }, [expanded]);

  const theme = resolvedTheme === "dark" ? "dark" : "light";
  const src = `/previews/index.html?c=${encodeURIComponent(name)}&theme=${theme}${pageScroll ? "&wheel=page" : ""}${run ? `&run=${run}` : ""}`;

  const ready = readySrc === src;
  const fallback = failed && name in demos;

  return (
    <div ref={box} className="relative w-full bg-background" style={{ height: Math.max(height, needed) }}>
      {visible && !fallback && (
        <iframe
          ref={frame}
          key={src}
          src={src}
          title={`${name} preview`}
          // A matching color-scheme keeps the browser from painting the frame opaque.
          style={{
            colorScheme: theme,
            pointerEvents: expanded === "float" && !grabbing ? "none" : undefined,
            clipPath: expanded === "float" && clipTop > 0 ? `inset(${clipTop}px 0 0 0)` : undefined,
          }}
          className={
            expanded
              ? "fixed inset-0 z-[100] h-screen w-screen border-0"
              : "absolute inset-0 h-full w-full border-0"
          }
        />
      )}
      {visible && !fallback && !expanded && outerRun === undefined && (
        <button
          type="button"
          aria-label="Re-run preview"
          title="Re-run preview"
          onClick={() => setRun((n) => n + 1)}
          className="absolute top-2 right-2 z-10 inline-flex size-7 items-center justify-center rounded-md active:scale-90 transition-[color,background-color,scale] duration-150 text-muted-foreground hover:bg-accent hover:text-foreground"
        >
          <RotateCcw
            className="size-3.5 transition-transform duration-500 ease-out"
            style={{ transform: `rotate(${-360 * ownRun}deg)` }}
          />
        </button>
      )}
      {fallback && (
        <div className="flex h-full items-center justify-center p-10">
          <Demo name={name} />
        </div>
      )}
      {!ready && !fallback && (
        <div className="pointer-events-none absolute inset-0 flex items-center justify-center text-sm text-muted-foreground">
          {failed ? "This browser can't run the GPUI preview (it needs WebGPU or WebGL2)." : "Loading GPUI…"}
        </div>
      )}
    </div>
  );
}
