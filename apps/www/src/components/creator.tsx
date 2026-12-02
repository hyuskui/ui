"use client";

import { Check, Copy, Download, Link2, RotateCcw, Shuffle, X } from "lucide-react";
import { useSearchParams } from "next/navigation";
import { useTheme } from "next-themes";
import { type Ref, useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  accentColors,
  baseColors,
  chart,
  chartColors,
  type CreateConfig,
  defaultConfig,
  font,
  fonts,
  fromSearch,
  mainRs,
  radii,
  radiusPx,
  shuffle,
  swatch,
  themeRs,
  title,
  toSearch,
  tokens,
} from "@/lib/create";
import { cn } from "@/lib/utils";

type Option = { value: string; label: string; swatch?: string; hint?: string };
type Control = { key: keyof CreateConfig; label: string; options: Option[]; group: number };

/**
 * ui.hyuskui.com/create, after ui.shadcn.com/create: pick colors, radius and font on the left; the GPUI
 * dashboard on the right is re-themed live over postMessage; Get Code hands back the theme.rs.
 */
export function Creator() {
  const { resolvedTheme } = useTheme();
  const dark = resolvedTheme === "dark";
  // Start from the URL, so a shared link opens on its theme. Needs a <Suspense> around <Creator>.
  const search = useSearchParams();
  const [config, setConfig] = useState<CreateConfig>(() => fromSearch(new URLSearchParams(search.toString())));
  const [open, setOpen] = useState<keyof CreateConfig | null>(null);
  const [showCode, setShowCode] = useState(false);
  const [ready, setReady] = useState(false);
  const [linkCopied, setLinkCopied] = useState(false);
  const frame = useRef<HTMLIFrameElement>(null);
  // Font bytes already handed to the current frame, and every font fetched so far.
  const sentFonts = useRef(new Set<string>());
  const fontCache = useRef(new Map<string, Promise<ArrayBuffer[]>>());
  // Keep the URL in step with every change.
  useEffect(() => {
    window.history.replaceState(null, "", `${window.location.pathname}${toSearch(config)}`);
  }, [config]);

  useEffect(() => {
    const onMessage = (event: MessageEvent) => {
      if (event.source !== frame.current?.contentWindow) return;
      // "listening", not "ready": the canvas can appear before the preview handles messages,
      // and a theme sent then would be dropped.
      if (event.data?.hyuskuiPreview === "listening") {
        sentFonts.current.clear();
        setReady(true);
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  const send = useCallback(async () => {
    const target = frame.current?.contentWindow;
    if (!target || !ready) return;
    const picked = font(config);
    let fontFiles: ArrayBuffer[] = [];
    if (picked.files.length && !sentFonts.current.has(picked.value)) {
      let load = fontCache.current.get(picked.value);
      if (!load) {
        load = Promise.all(picked.files.map((file) => fetch(`/fonts/${file}.ttf`).then((r) => r.arrayBuffer())));
        fontCache.current.set(picked.value, load);
      }
      // Copies, since posting transfers nothing but the cache must stay usable for the next frame.
      fontFiles = (await load).map((buffer) => buffer.slice(0));
      sentFonts.current.add(picked.value);
    }
    const t = tokens(config, dark);
    target.postMessage(
      {
        hyuskuiTheme: {
          colors: t,
          radius: radiusPx(config),
          chart: chart(config, dark),
          font: picked.family,
          fonts: fontFiles.map((buffer) => new Uint8Array(buffer)),
        },
      },
      "*",
    );
  }, [config, dark, ready]);

  useEffect(() => {
    void send();
  }, [send]);

  // Close an open picker on Escape or a click outside it. A click on the GPUI preview lands in
  // its iframe, where this page never sees the mousedown; the page loses focus to the iframe
  // instead, so blur closes it too.
  useEffect(() => {
    if (!open) return;
    const close = () => setOpen(null);
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && close();
    const onDown = (event: MouseEvent) => {
      if (!(event.target as HTMLElement).closest("[data-picker]")) close();
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onDown);
    window.addEventListener("blur", close);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("blur", close);
    };
  }, [open]);

  const controls = useMemo<Control[]>(
    () => [
      {
        key: "base",
        label: "Base Color",
        group: 0,
        options: baseColors.map((name) => ({ value: name, label: title(name), swatch: swatch(name) })),
      },
      {
        key: "theme",
        label: "Theme",
        group: 0,
        options: [
          { value: "base", label: title(config.base), swatch: swatch(config.base, "900"), hint: "Base color" },
          ...accentColors.map((name) => ({ value: name, label: title(name), swatch: swatch(name) })),
        ],
      },
      {
        key: "chart",
        label: "Chart Color",
        group: 0,
        options: [
          { value: "default", label: "Default", swatch: "conic-gradient(#8ec5ff 0 20%, #2b7fff 0 40%, #155dfc 0 60%, #1447e6 0 80%, #193cb8 0)" },
          { value: "base", label: title(config.base), swatch: swatch(config.base), hint: "Base color" },
          ...chartColors.slice(2).map((name) => ({ value: name, label: title(name), swatch: swatch(name) })),
        ],
      },
      {
        key: "radius",
        label: "Radius",
        group: 1,
        options: radii.map((r) => ({ value: r.value, label: r.label, hint: `${r.px}px` })),
      },
      {
        key: "font",
        label: "Font",
        group: 1,
        options: fonts.map((f) => ({ value: f.value, label: f.label })),
      },
    ],
    [config.base],
  );

  const set = (key: keyof CreateConfig, value: string) => setConfig((c) => ({ ...c, [key]: value }));

  return (
    <div className="flex h-[calc(100svh-4rem)] min-h-[640px] gap-4 p-4 md:p-6">
      <aside className="dark relative flex w-56 flex-none flex-col gap-3 rounded-2xl bg-neutral-900 p-2 text-neutral-100 shadow-xl max-md:hidden">
        <div className="flex h-10 items-center justify-between rounded-lg px-3 text-sm font-medium">
          Create
          <span className="text-xs font-normal text-neutral-400">hyuskui</span>
        </div>
        {[0, 1].map((group) => (
          <div key={group} className="flex flex-col gap-1.5 border-t border-white/10 pt-3">
            {controls
              .filter((control) => control.group === group)
              .map((control) => (
                <Picker
                  key={control.key}
                  control={control}
                  value={config[control.key]}
                  open={open === control.key}
                  onToggle={() => setOpen((o) => (o === control.key ? null : control.key))}
                  onPick={(value) => set(control.key, value)}
                  fontFamily={control.key === "font" ? font(config).family : undefined}
                />
              ))}
          </div>
        ))}
        <div className="mt-auto flex flex-col gap-1.5 border-t border-white/10 pt-3">
          <PanelButton
            onClick={async () => {
              await navigator.clipboard.writeText(window.location.href);
              setLinkCopied(true);
              setTimeout(() => setLinkCopied(false), 1500);
            }}
          >
            {linkCopied ? <Check className="size-3.5" /> : <Link2 className="size-3.5" />}
            {linkCopied ? "Link copied" : "Copy Link"}
          </PanelButton>
          <div className="grid grid-cols-2 gap-1.5">
            <PanelButton onClick={() => setConfig(shuffle())}>
              <Shuffle className="size-3.5" />
              Shuffle
            </PanelButton>
            <PanelButton onClick={() => setConfig(defaultConfig)}>
              <RotateCcw className="size-3.5" />
              Reset
            </PanelButton>
          </div>
          <button
            type="button"
            onClick={() => setShowCode(true)}
            className="h-9 rounded-lg bg-neutral-100 text-sm font-medium text-neutral-900 transition-[background-color,scale] duration-150 hover:bg-white active:scale-[0.98]"
          >
            Get Code
          </button>
        </div>
      </aside>

      <section className="relative min-w-0 flex-1 overflow-hidden rounded-2xl border bg-muted/40">
        {resolvedTheme && <PreviewFrame ref={frame} initialDark={dark} dark={dark} ready={ready} />}
        {!ready && (
          <div className="pointer-events-none absolute inset-0 flex items-center justify-center text-sm text-muted-foreground">
            Loading GPUI…
          </div>
        )}
        <button
          type="button"
          onClick={() => setShowCode(true)}
          className="absolute right-3 bottom-3 h-9 rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground shadow-lg md:hidden"
        >
          Get Code
        </button>
      </section>

      {showCode && <CodeDialog config={config} onClose={() => setShowCode(false)} />}
    </div>
  );
}

function Picker({
  control,
  value,
  open,
  onToggle,
  onPick,
  fontFamily,
}: {
  control: Control;
  value: string;
  open: boolean;
  onToggle: () => void;
  onPick: (value: string) => void;
  fontFamily?: string;
}) {
  const current = control.options.find((option) => option.value === value) ?? control.options[0];
  return (
    <div className="relative" data-picker>
      <button
        type="button"
        onClick={onToggle}
        aria-expanded={open}
        className={cn(
          "flex w-full items-center gap-2 rounded-lg border border-white/10 px-3 py-2 text-left transition-colors hover:bg-white/5",
          open && "bg-white/10",
        )}
      >
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="text-[11px] text-neutral-400">{control.label}</span>
          <span className="truncate text-sm font-medium" style={fontFamily ? { fontFamily } : undefined}>
            {current.label}
          </span>
        </span>
        {current.swatch ? (
          <span className="size-4 flex-none rounded-full ring-1 ring-white/20" style={{ background: current.swatch }} />
        ) : control.key === "font" ? (
          <span className="text-sm text-neutral-300" style={{ fontFamily }}>Aa</span>
        ) : (
          <RadiusGlyph px={radii.find((r) => r.value === value)?.px ?? 8} />
        )}
      </button>
      {open && (
        <div
          role="listbox"
          className="absolute top-0 left-full z-30 ml-2 max-h-[min(420px,70vh)] w-52 overflow-y-auto rounded-xl border border-white/10 bg-neutral-900/95 p-1 text-neutral-100 shadow-2xl backdrop-blur transition-[opacity,scale] duration-150 ease-out starting:scale-95 starting:opacity-0"
        >
          {control.options.map((option) => (
            <button
              key={option.value}
              type="button"
              role="option"
              aria-selected={option.value === value}
              onClick={() => onPick(option.value)}
              className="flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-sm transition-colors hover:bg-white/10"
            >
              {option.swatch && <span className="size-3.5 flex-none rounded-full ring-1 ring-white/20" style={{ background: option.swatch }} />}
              <span className="truncate" style={control.key === "font" ? { fontFamily: fonts.find((f) => f.value === option.value)?.family } : undefined}>
                {option.label}
              </span>
              {option.hint && <span className="text-xs text-neutral-500">{option.hint}</span>}
              {option.value === value && <Check className="ml-auto size-3.5 flex-none" />}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

/** A corner drawn with the radius it stands for. */
function RadiusGlyph({ px }: { px: number }) {
  return (
    <span
      className="size-4 flex-none border-t-2 border-l-2 border-neutral-300"
      style={{ borderTopLeftRadius: Math.min(px, 12) }}
    />
  );
}

function PanelButton({ onClick, children }: { onClick: () => void; children: React.ReactNode }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="inline-flex h-9 items-center justify-center gap-1.5 rounded-lg border border-white/10 text-sm transition-[background-color,scale] duration-150 hover:bg-white/5 active:scale-[0.98]"
    >
      {children}
    </button>
  );
}

function CodeDialog({ config, onClose }: { config: CreateConfig; onClose: () => void }) {
  const [tab, setTab] = useState<"new" | "existing">("new");
  const theme = useMemo(() => themeRs(config), [config]);
  const main = useMemo(() => mainRs(config), [config]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const download = () => {
    const url = URL.createObjectURL(new Blob([theme], { type: "text/plain" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = "theme.rs";
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4" role="dialog" aria-modal="true" aria-label="Get code">
      <div className="absolute inset-0 bg-black/50 backdrop-blur-[2px] transition-opacity duration-150 starting:opacity-0" onClick={onClose} />
      <div className="relative flex max-h-[85vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border bg-background shadow-2xl transition-[opacity,scale] duration-150 ease-out starting:scale-95 starting:opacity-0">
        <div className="flex items-center gap-1 border-b p-2">
          {(
            [
              ["new", "New Project"],
              ["existing", "Existing Project"],
            ] as const
          ).map(([value, label]) => (
            <button
              key={value}
              type="button"
              onClick={() => setTab(value)}
              className={cn(
                "h-8 rounded-md px-3 text-sm font-medium transition-colors",
                tab === value ? "bg-muted text-foreground" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {label}
            </button>
          ))}
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="ml-auto inline-flex size-8 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
          >
            <X className="size-4" />
          </button>
        </div>
        <div className="flex flex-col gap-4 overflow-y-auto p-5">
          {tab === "new" ? (
            <>
              <Step n={1} title="Create the app and add hyuskui">
                <Snippet code={"cargo new my-app && cd my-app\ncargo hyuskui init"} />
              </Step>
              <Step n={2} title="Replace src/theme.rs with yours">
                <ThemeFile theme={theme} onDownload={download} />
              </Step>
            </>
          ) : (
            <Step n={1} title="Replace src/theme.rs">
              <p className="text-sm text-muted-foreground">
                Every component reads its colors and radius from <code className="font-mono text-foreground">crate::theme</code>,
                so swapping the file re-themes the whole app.
              </p>
              <ThemeFile theme={theme} onDownload={download} />
            </Step>
          )}
          {main && (
            <Step n={tab === "new" ? 3 : 2} title="Font and chart colors">
              <p className="text-sm text-muted-foreground">These live outside theme.rs. Set them at startup:</p>
              <Snippet code={main} />
            </Step>
          )}
        </div>
      </div>
    </div>
  );
}

function Step({ n, title, children }: { n: number; title: string; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h3 className="flex items-center gap-2 text-sm font-medium">
        <span className="inline-flex size-5 items-center justify-center rounded-full border text-xs">{n}</span>
        {title}
      </h3>
      {children}
    </section>
  );
}

function Snippet({ code }: { code: string }) {
  return (
    <div className="relative rounded-lg border bg-code">
      <CopyInline value={code} className="absolute top-2 right-2" />
      <pre className="overflow-x-auto p-4 pr-12 font-mono text-[13px] leading-relaxed">{code}</pre>
    </div>
  );
}

function ThemeFile({ theme, onDownload }: { theme: string; onDownload: () => void }) {
  return (
    <figure className="overflow-hidden rounded-lg border bg-code">
      <figcaption className="flex h-10 items-center gap-1 border-b pr-2 pl-4 font-mono text-xs text-muted-foreground">
        src/theme.rs
        <button
          type="button"
          onClick={onDownload}
          aria-label="Download theme.rs"
          className="ml-auto inline-flex size-7 items-center justify-center rounded-md transition-colors hover:bg-accent hover:text-foreground"
        >
          <Download className="size-3.5" />
        </button>
        <CopyInline value={theme} />
      </figcaption>
      <pre className="max-h-[360px] overflow-auto p-4 font-mono text-[13px] leading-relaxed">{theme}</pre>
    </figure>
  );
}

function CopyInline({ value, className }: { value: string; className?: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <button
      type="button"
      aria-label="Copy"
      onClick={async () => {
        await navigator.clipboard.writeText(value);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
      }}
      className={cn(
        "inline-flex size-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground",
        className,
      )}
    >
      {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
    </button>
  );
}

/**
 * The GPUI preview. Its URL is fixed on mount, from the theme at that moment: later theme changes
 * travel by postMessage, since reloading the frame would restart GPUI.
 */
function PreviewFrame({ ref, initialDark, dark, ready }: { ref: Ref<HTMLIFrameElement>; initialDark: boolean; dark: boolean; ready: boolean }) {
  const [src] = useState(() => `/previews/index.html?c=create/dashboard&theme=${initialDark ? "dark" : "light"}`);
  return (
    <iframe
      ref={ref}
      src={src}
      title="Theme preview"
      style={{ colorScheme: dark ? "dark" : "light" }}
      className={cn("absolute inset-0 h-full w-full border-0 transition-opacity duration-300", ready ? "opacity-100" : "opacity-0")}
    />
  );
}
