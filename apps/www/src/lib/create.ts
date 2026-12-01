import { type Hsl, palettes, type Shade } from "@/lib/palettes";

/** One configuration on /create. Every field is a key into the option lists below. */
export type CreateConfig = {
  base: string;
  theme: string;
  chart: string;
  radius: string;
  font: string;
};

/** The gray a theme is built on. Same names as ui.shadcn.com/create. */
export const baseColors = ["neutral", "stone", "zinc", "mauve", "olive", "mist", "taupe", "gray", "slate"];
/** Accent hues for the primary color and charts. `base` means "the base color", shown as its name. */
export const accentColors = [
  "amber", "blue", "cyan", "emerald", "fuchsia", "green", "indigo", "lime", "orange",
  "pink", "purple", "red", "rose", "sky", "teal", "violet", "yellow",
];
export const chartColors = ["default", "base", ...accentColors];

export const radii = [
  { value: "none", label: "None", px: 0 },
  { value: "small", label: "Small", px: 4 },
  { value: "default", label: "Default", px: 8 },
  { value: "medium", label: "Medium", px: 12 },
  { value: "large", label: "Large", px: 16 },
];

/** Geist ships inside the preview; the rest are fetched from /fonts when picked. */
export const fonts = [
  { value: "geist", label: "Geist", family: "Geist", files: [] as string[] },
  { value: "inter", label: "Inter", family: "Inter", files: ["Inter-400", "Inter-500", "Inter-600"] },
  { value: "figtree", label: "Figtree", family: "Figtree", files: ["Figtree-400", "Figtree-500", "Figtree-600"] },
  { value: "dm-sans", label: "DM Sans", family: "DM Sans", files: ["DMSans-400", "DMSans-500", "DMSans-600"] },
  { value: "outfit", label: "Outfit", family: "Outfit", files: ["Outfit-400", "Outfit-500", "Outfit-600"] },
  { value: "geist-mono", label: "Geist Mono", family: "Geist Mono", files: [] as string[] },
  {
    value: "jetbrains-mono",
    label: "JetBrains Mono",
    family: "JetBrains Mono",
    files: ["JetBrainsMono-400", "JetBrainsMono-500", "JetBrainsMono-600"],
  },
];

export const defaultConfig: CreateConfig = {
  base: "zinc",
  theme: "base",
  chart: "default",
  radius: "default",
  font: "geist",
};

export const title = (name: string) => name.charAt(0).toUpperCase() + name.slice(1);

/** The theme.rs token names, in the order the struct declares them. */
export const tokenNames = [
  "background", "foreground", "card", "card_foreground", "muted", "muted_foreground",
  "primary", "primary_foreground", "secondary", "secondary_foreground", "accent", "accent_foreground",
  "destructive", "destructive_foreground", "border", "input", "ring",
] as const;
export type TokenName = (typeof tokenNames)[number];
export type Tokens = Record<TokenName, Hsl>;

const WHITE: Hsl = [0, 0, 100];

/**
 * A light or dark token set, mapped from Tailwind shades the way shadcn/ui's themes are: grays from the
 * base color, the primary (and focus ring) from the accent when one is picked.
 */
export function tokens(config: CreateConfig, dark: boolean): Tokens {
  const b = (shade: Shade) => palettes[config.base][shade];
  const accent = config.theme === "base" ? null : palettes[config.theme];
  const red = palettes.red;
  if (!dark) {
    return {
      background: WHITE,
      foreground: b("950"),
      card: WHITE,
      card_foreground: b("950"),
      muted: b("100"),
      muted_foreground: b("500"),
      primary: accent ? accent["600"] : b("900"),
      primary_foreground: accent ? accent["50"] : b("50"),
      secondary: b("100"),
      secondary_foreground: b("900"),
      accent: b("100"),
      accent_foreground: b("900"),
      destructive: red["600"],
      destructive_foreground: red["50"],
      border: b("200"),
      input: b("200"),
      ring: accent ? accent["400"] : b("400"),
    };
  }
  return {
    background: b("950"),
    foreground: b("50"),
    card: b("900"),
    card_foreground: b("50"),
    muted: b("800"),
    muted_foreground: b("400"),
    primary: accent ? accent["500"] : b("200"),
    primary_foreground: accent ? accent["50"] : b("900"),
    secondary: b("800"),
    secondary_foreground: b("50"),
    accent: b("800"),
    accent_foreground: b("50"),
    destructive: red["500"],
    destructive_foreground: b("50"),
    border: b("800"),
    input: b("800"),
    ring: accent ? accent["500"] : b("500"),
  };
}

/** chart.rs's built-in palette, so "Default" can be sent back after another pick. */
const DEFAULT_CHART: Record<"light" | "dark", Hsl[]> = {
  light: [[12, 76, 61], [173, 58, 39], [197, 37, 24], [43, 74, 66], [27, 87, 67]],
  dark: [[220, 70, 50], [160, 60, 45], [30, 80, 55], [280, 65, 60], [340, 75, 55]],
};

/** Five chart colors: chart.rs's defaults, or five shades of one hue as shadcn/ui's color themes use. */
export function chart(config: CreateConfig, dark: boolean): Hsl[] {
  if (config.chart === "default") return DEFAULT_CHART[dark ? "dark" : "light"];
  const p = palettes[config.chart === "base" ? config.base : config.chart];
  return (["300", "500", "600", "700", "800"] as const).map((shade) => p[shade]);
}

export const radiusPx = (config: CreateConfig) => radii.find((r) => r.value === config.radius)?.px ?? 8;
export const font = (config: CreateConfig) => fonts.find((f) => f.value === config.font) ?? fonts[0];

/** A swatch color for an option, in CSS. */
export const swatch = (name: string, shade: Shade = "500") => {
  const p = palettes[name];
  if (!p) return "transparent";
  const [h, s, l] = p[shade];
  return `hsl(${h} ${s}% ${l}%)`;
};

const fmt = (n: number) => (Number.isInteger(n) ? `${n}.0` : `${n}`);
const c = ([h, s, l]: Hsl) => `c(${fmt(h)}, ${fmt(s)}, ${fmt(l)})`;

/** The configuration as a theme.rs to drop into `src/theme.rs`. */
export function themeRs(config: CreateConfig): string {
  const radius = radiusPx(config);
  const body = (dark: boolean) => {
    const t = tokens(config, dark);
    return tokenNames.map((name) => `            ${name}: ${c(t[name])},`).join("\n") + `\n            radius: px(${fmt(radius)}),`;
  };
  const describe = [
    `base ${title(config.base)}`,
    `theme ${config.theme === "base" ? title(config.base) : title(config.theme)}`,
    `radius ${radius}px`,
  ].join(", ");
  return `//! Design tokens shared by every hyuskui component.
//!
//! Made on ui.hyuskui.com/create (${describe}). Edit freely: the file is yours.

// Not every app uses every token.
#![allow(dead_code)]

use gpui::{hsla, App, Global, Hsla, Pixels, px};

#[derive(Clone, Debug)]
pub struct Theme {
${tokenNames.map((name) => `    pub ${name}: Hsla,`).join("\n")}
    pub radius: Pixels,
}

impl Global for Theme {}

/// HSL helper that takes degrees and percentages, like CSS.
fn c(h: f32, s: f32, l: f32) -> Hsla {
    hsla(h / 360.0, s / 100.0, l / 100.0, 1.0)
}

impl Theme {
    pub fn light() -> Self {
        Self {
${body(false)}
        }
    }

    pub fn dark() -> Self {
        Self {
${body(true)}
        }
    }
}

/// \`cx.theme()\` from anywhere you hold an \`&App\`.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// How many full-window layers (modals, sheets, drawers, toasts) drew this frame. Apps can
/// ignore it. A host that shows a GPUI view in a smaller frame, like the docs site's previews,
/// reads it to grow the frame to the whole page while an overlay is up.
#[derive(Default)]
pub struct OverlayCount(pub usize);

impl Global for OverlayCount {}

/// Called by overlay components each frame they are showing.
pub fn mark_overlay(cx: &mut App) {
    cx.default_global::<OverlayCount>().0 += 1;
}

/// Call once at startup, before opening a window.
pub fn init(cx: &mut App) {
    cx.set_global(Theme::light());
}
`;
}

/** What to add to main.rs for the parts theme.rs doesn't hold: the font and the chart colors. */
export function mainRs(config: CreateConfig): string | null {
  const lines: string[] = [];
  const f = font(config);
  if (f.value !== "geist") {
    lines.push(
      `// Load ${f.label} (assets/fonts/${f.files[0] ?? f.family}.ttf and its weights) with`,
      `// cx.text_system().add_fonts(...), then set it on your root element:`,
      `div().font_family("${f.family}")`,
    );
  }
  if (config.chart !== "default") {
    const hsl = (dark: boolean) =>
      chart(config, dark)
        .map(([h, s, l]) => `hsla(${fmt(h)} / 360.0, ${fmt(s)} / 100.0, ${fmt(l)} / 100.0, 1.0)`)
        .join(",\n    ");
    if (lines.length) lines.push("");
    lines.push(
      `// Chart colors (crate::ui::chart::ChartColors). Set the dark set when you switch to Theme::dark().`,
      `cx.set_global(ChartColors([\n    ${hsl(false)},\n]));`,
      `// Dark:\n// cx.set_global(ChartColors([\n//     ${hsl(true).replaceAll("\n    ", "\n//     ")},\n// ]));`,
    );
  }
  return lines.length ? lines.join("\n") : null;
}

/** The URL form of a configuration: only what differs from the default. */
export function toSearch(config: CreateConfig) {
  const params = new URLSearchParams();
  for (const key of Object.keys(config) as (keyof CreateConfig)[]) {
    if (config[key] !== defaultConfig[key]) params.set(key, config[key]);
  }
  const query = params.toString();
  return query ? `?${query}` : "";
}

export function fromSearch(search: URLSearchParams): CreateConfig {
  const pick = (key: keyof CreateConfig, allowed: string[]) => {
    const value = search.get(key);
    return value && allowed.includes(value) ? value : defaultConfig[key];
  };
  return {
    base: pick("base", baseColors),
    theme: pick("theme", ["base", ...accentColors]),
    chart: pick("chart", chartColors),
    radius: pick("radius", radii.map((r) => r.value)),
    font: pick("font", fonts.map((f) => f.value)),
  };
}

export function shuffle(): CreateConfig {
  const any = <T,>(list: T[]) => list[Math.floor(Math.random() * list.length)];
  return {
    base: any(baseColors),
    theme: any(["base", ...accentColors]),
    chart: any(chartColors),
    radius: any(radii).value,
    font: any(fonts).value,
  };
}
