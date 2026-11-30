"use client";

import { useTheme } from "next-themes";
import { useEffect, useRef, useState } from "react";

import { Demo, demos } from "@/components/previews/demos";

/**
 * The real registry component, compiled from Rust to WebAssembly by apps/previews and drawn
 * by GPUI in an iframe. It loads when it scrolls into view and follows the site theme.
 * Browsers without WebGPU or WebGL2 get the HTML replica when one exists.
 */
export function GpuiPreview({ name }: { name: string }) {
  const { resolvedTheme } = useTheme();
  const box = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const [visible, setVisible] = useState(false);
  // Which iframe URL has drawn its first frame; a theme change loads a new URL.
  const [readySrc, setReadySrc] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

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
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  const theme = resolvedTheme === "dark" ? "dark" : "light";
  const src = `/previews/index.html?c=${encodeURIComponent(name)}&theme=${theme}`;

  const ready = readySrc === src;
  const fallback = failed && name in demos;

  return (
    <div ref={box} className="relative h-[360px] w-full bg-background">
      {visible && !fallback && (
        <iframe
          ref={frame}
          key={src}
          src={src}
          title={`${name} preview`}
          className="absolute inset-0 h-full w-full border-0"
        />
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
