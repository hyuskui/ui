"use client";

import { useTheme } from "next-themes";
import { useEffect, useRef, useState } from "react";

/** iPhone 15 Pro, in points. */
const SCREEN = { width: 393, height: 852 };
const SCALE = 0.66;
const BEZEL = 10;

/**
 * An iOS component, live: the registry demo compiled to WebAssembly and drawn by GPUI in an
 * iPhone-sized frame. The preview lays out around the same 59pt status bar and 34pt home
 * indicator as the phone, and this frame draws them on top.
 */
export function IosPreview({ name }: { name: string }) {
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

/** A simulator screenshot of the same demo, light or dark with the site. */
export function IosScreenshot({ slug, alt }: { slug: string; alt: string }) {
  return (
    <PhoneFrame>
      {/* eslint-disable-next-line @next/next/no-img-element -- static screenshots, already sized */}
      <img src={`/ios/${slug}.png`} alt={alt} className="absolute inset-0 size-full dark:hidden" />
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img src={`/ios/${slug}-dark.png`} alt={alt} className="absolute inset-0 hidden size-full dark:block" />
    </PhoneFrame>
  );
}

function PhoneFrame({
  children,
  chrome,
  ref,
}: {
  children: React.ReactNode;
  /** Draw the status bar and home indicator; screenshots already have their own. Colored with
   *  the site's dark class rather than the theme hook, so the server render already matches. */
  chrome?: boolean;
  ref?: React.Ref<HTMLDivElement>;
}) {
  return (
    <div
      ref={ref}
      className="relative flex-none rounded-[52px] bg-neutral-900 shadow-xl ring-1 ring-black/10 dark:ring-white/15"
      style={{
        width: SCREEN.width * SCALE + BEZEL * 2,
        height: SCREEN.height * SCALE + BEZEL * 2,
        padding: BEZEL,
      }}
    >
      <div
        className="relative overflow-hidden rounded-[42px] bg-background"
        style={{ width: SCREEN.width * SCALE, height: SCREEN.height * SCALE }}
      >
        <div
          className="absolute top-0 left-0 origin-top-left"
          style={{ width: SCREEN.width, height: SCREEN.height, transform: `scale(${SCALE})` }}
        >
          {children}
          {chrome && (
            <div aria-hidden className="pointer-events-none absolute inset-0 text-black dark:text-white">
              <div
                className="absolute top-0 right-0 left-0 flex h-[54px] items-center justify-between px-[42px] pt-[6px] text-[17px] font-semibold"
              >
                <span>9:41</span>
                <span className="flex items-center gap-[6px]">
                  <svg width="18" height="12" viewBox="0 0 18 12" fill="currentColor">
                    <rect x="0" y="8" width="3" height="4" rx="1" />
                    <rect x="5" y="5.5" width="3" height="6.5" rx="1" />
                    <rect x="10" y="3" width="3" height="9" rx="1" />
                    <rect x="15" y="0" width="3" height="12" rx="1" />
                  </svg>
                  <svg width="25" height="12" viewBox="0 0 25 12" fill="none">
                    <rect x="0.5" y="0.5" width="21" height="11" rx="3.5" stroke="currentColor" opacity="0.4" />
                    <rect x="2" y="2" width="18" height="8" rx="2" fill="currentColor" />
                    <rect x="23" y="4" width="1.5" height="4" rx="0.75" fill="currentColor" opacity="0.4" />
                  </svg>
                </span>
              </div>
              <div className="absolute top-[11px] left-1/2 h-[37px] w-[125px] -translate-x-1/2 rounded-full bg-black" />
              <div
                className="absolute bottom-[8px] left-1/2 h-[5px] w-[139px] -translate-x-1/2 rounded-full bg-current"
              />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
