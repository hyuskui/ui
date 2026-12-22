"use client";

import { useTheme } from "next-themes";
import { useEffect, useRef, useState } from "react";

/** The Android emulator's Medium Phone (1080×2400 at 420dpi), in dp. */
const SCREEN = { width: 412, height: 915 };
const SCALE = 0.62;
const BEZEL = 10;

/**
 * An Android component, live: the registry demo compiled to WebAssembly and drawn by GPUI in a
 * phone-sized frame. The preview lays out around the same 24dp status bar and 24dp gesture bar as
 * the phone, and this frame draws them on top.
 */
export function AndroidPreview({ name }: { name: string }) {
  const { resolvedTheme } = useTheme();
  const box = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(false);
  const theme = resolvedTheme === "dark" ? "dark" : "light";

  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const io = new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting) {
        setVisible(true);
        io.disconnect();
      }
    });
    io.observe(el);
    return () => io.disconnect();
  }, []);

  return (
    <PhoneFrame ref={box} chrome>
      {visible && (
        <iframe
          key={theme}
          src={`/previews/index.html?c=${encodeURIComponent(name)}&theme=${theme}`}
          title={`${name} preview`}
          className="absolute inset-0 border-0"
          style={{ width: SCREEN.width, height: SCREEN.height }}
        />
      )}
    </PhoneFrame>
  );
}

/** An emulator screenshot of the same demo, light or dark with the site. */
export function AndroidScreenshot({ slug, alt }: { slug: string; alt: string }) {
  return (
    <PhoneFrame>
      {/* eslint-disable-next-line @next/next/no-img-element -- static screenshots, already sized */}
      <img src={`/android/${slug}.png`} alt={alt} className="absolute inset-0 size-full dark:hidden" />
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img src={`/android/${slug}-dark.png`} alt={alt} className="absolute inset-0 hidden size-full dark:block" />
    </PhoneFrame>
  );
}

function PhoneFrame({
  children,
  chrome,
  ref,
}: {
  children: React.ReactNode;
  /** Draw the status bar, camera and gesture bar; screenshots already have their own. Colored with
   *  the site's dark class rather than the theme hook, so the server render already matches. */
  chrome?: boolean;
  ref?: React.Ref<HTMLDivElement>;
}) {
  return (
    <div
      ref={ref}
      className="relative flex-none rounded-[40px] bg-neutral-900 shadow-xl ring-1 ring-black/10 dark:ring-white/15"
      style={{
        width: SCREEN.width * SCALE + BEZEL * 2,
        height: SCREEN.height * SCALE + BEZEL * 2,
        padding: BEZEL,
      }}
    >
      <div
        className="relative overflow-hidden rounded-[30px] bg-background"
        style={{ width: SCREEN.width * SCALE, height: SCREEN.height * SCALE }}
      >
        <div
          className="absolute top-0 left-0 origin-top-left"
          style={{ width: SCREEN.width, height: SCREEN.height, transform: `scale(${SCALE})` }}
        >
          {children}
          {chrome && (
            <div aria-hidden className="pointer-events-none absolute inset-0 text-black dark:text-white">
              <div className="absolute top-0 right-0 left-0 flex h-[24px] items-center justify-between px-[16px] text-[13px] font-medium">
                <span>9:30</span>
                <span className="flex items-center gap-[4px]">
                  <svg width="14" height="14" viewBox="0 0 14 14" fill="currentColor">
                    <path d="M14 1v13H1z" />
                  </svg>
                  <svg width="8" height="14" viewBox="0 0 8 14" fill="currentColor">
                    <rect x="0" y="1" width="8" height="13" rx="1.5" />
                  </svg>
                </span>
              </div>
              <div className="absolute top-[6px] left-1/2 size-[12px] -translate-x-1/2 rounded-full bg-black" />
              <div className="absolute bottom-[10px] left-1/2 h-[4px] w-[108px] -translate-x-1/2 rounded-full bg-current opacity-70" />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
