import { type Hsl, palettes, type Shade } from "@/lib/palettes";
import { shadcnThemes, type ShadcnVars } from "@/lib/shadcn-themes";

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
  { value: "small", label: "Small", px: 7.2 },
  { value: "default", label: "Default", px: 10 },
  { value: "medium", label: "Medium", px: 14 },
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
  base: "neutral",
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
/** An HSL color with an optional alpha, as the preview's theme message takes it. */
export type Hsla = [h: number, s: number, l: number, a?: number];
export type Tokens = Record<TokenName, Hsla>;

const WHITE: Hsl = [0, 0, 100];

const round = (n: number, digits = 2) => Math.round(n * 10 ** digits) / 10 ** digits;

/** sRGB channels (0 to 1) to HSL in degrees and percentages. */
function rgbToHsl(r: number, g: number, b: number): Hsl {
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return [0, 0, round(l * 100)];
  const s = d / (1 - Math.abs(2 * l - 1));
  let h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h *= 60;
  if (h < 0) h += 360;
  return [round(h), round(s * 100), round(l * 100)];
}

/** `#rrggbb` to HSL. */
function hexToHsl(hex: number): Hsl {
  return rgbToHsl(((hex >> 16) & 255) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255);
}

/** shadcn's `oklch(L C H [/ A%])` to HSL, through linear sRGB, clipped to the sRGB gamut. */
export function oklchToHsla(value: string): Hsla {
  const m = value.match(/oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+)(%?))?\s*\)/);
  if (!m) throw new Error(`not an oklch() color: ${value}`);
  const [L, C, H] = [Number(m[1]), Number(m[2]), (Number(m[3]) * Math.PI) / 180];
  const a = C * Math.cos(H);
  const b = C * Math.sin(H);
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const [l3, m3, s3] = [l_ ** 3, m_ ** 3, s_ ** 3];
  const linear = [
    4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3,
    -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3,
    -0.0041960863 * l3 - 0.7034186147 * m3 + 1.707614701 * s3,
  ];
  const gamma = (c: number) =>
    Math.min(1, Math.max(0, c <= 0.0031308 ? 12.92 * c : 1.055 * Math.abs(c) ** (1 / 2.4) - 0.055));
  const hsl = rgbToHsl(gamma(linear[0]), gamma(linear[1]), gamma(linear[2]));
  if (m[4] === undefined) return hsl;
  const alpha = Number(m[4]) / (m[5] ? 100 : 1);
  return [...hsl, round(alpha, 3)];
}

/**
 * registry/theme.rs's own tokens: shadcn's neutral theme as its docs (base-nova) draw it. The
 * Neutral base sends exactly these, so the default /create preview is the shipped theme.
 */
const THEME_RS: Record<"light" | "dark", Record<TokenName, number | [number, number]>> = {
  light: {
    background: 0xffffff, foreground: 0x000000, card: 0xffffff, card_foreground: 0x000000,
    muted: 0xf5f5f5, muted_foreground: 0x737373, primary: 0x000000, primary_foreground: 0xfafafa,
    secondary: 0xf5f5f5, secondary_foreground: 0x171717, accent: 0xf5f5f5, accent_foreground: 0x171717,
    destructive: 0xe7000b, destructive_foreground: 0xfafafa, border: 0xe5e5e5, input: 0xe5e5e5,
    ring: 0xa1a1a1,
  },
  dark: {
    background: 0x0a0a0a, foreground: 0xfafafa, card: 0x171717, card_foreground: 0xfafafa,
    muted: 0x262626, muted_foreground: 0xa1a1a1, primary: 0xe5e5e5, primary_foreground: 0x171717,
    secondary: 0x262626, secondary_foreground: 0xfafafa, accent: 0x404040, accent_foreground: 0xfafafa,
    destructive: 0xff6467, destructive_foreground: 0xfafafa,
    // White at 10% and 15%.
    border: [0xffffff, 0.1], input: [0xffffff, 0.15],
    ring: 0x737373,
  },
};

const fromThemeRs = (dark: boolean): Tokens =>
  Object.fromEntries(
    tokenNames.map((name) => {
      const value = THEME_RS[dark ? "dark" : "light"][name];
      const color: Hsla = typeof value === "number" ? hexToHsl(value) : [...hexToHsl(value[0]), value[1]];
      return [name, color];
    }),
  ) as unknown as Tokens;

/** shadcn's CSS variable for each theme.rs token. It has no destructive-foreground. */
const cssName = (name: TokenName) => name.replace(/_/g, "-");

/**
 * A light or dark token set, as ui.shadcn.com/create builds it: every token from the base color's
 * theme, then the primary and secondary pairs from the accent theme when one is picked.
 */
export function tokens(config: CreateConfig, dark: boolean): Tokens {
  const mode = dark ? "dark" : "light";
  const base = shadcnThemes[config.base];
  if (!base) return legacyTokens(config, dark);
  const t: Tokens =
    config.base === "neutral"
      ? fromThemeRs(dark)
      : (Object.fromEntries(
          tokenNames.map((name) => [
            name,
            name === "destructive_foreground" ? oklchToHsla("oklch(0.985 0 0)") : oklchToHsla(base[mode][cssName(name)]),
          ]),
        ) as unknown as Tokens);
  const accent: ShadcnVars | undefined = config.theme === "base" ? undefined : shadcnThemes[config.theme]?.[mode];
  for (const [css, value] of Object.entries(accent ?? {})) {
    const name = css.replace(/-/g, "_") as TokenName;
    if (tokenNames.includes(name)) t[name] = oklchToHsla(value);
  }
  return t;
}

/**
 * Gray and Slate aren't among shadcn's base colors anymore; they map Tailwind shades the way
 * shadcn's older themes did.
 */
function legacyTokens(config: CreateConfig, dark: boolean): Tokens {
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
    border: [...b("50"), 0.1],
    input: [...b("50"), 0.15],
    ring: accent ? accent["500"] : b("500"),
  };
}

/**
 * chart.rs's built-in palette, `chart_colors()`: Tailwind blue 300, 500, 600, 700 and 800, the same
 * in both modes. Kept so "Default" can be sent back after another pick.
 */
const CHART_RS = [0x8ec5ff, 0x2b7fff, 0x155dfc, 0x1447e6, 0x193cb8].map(hexToHsl);
const DEFAULT_CHART: Record<"light" | "dark", Hsl[]> = { light: CHART_RS, dark: CHART_RS };

/** Five chart colors: chart.rs's defaults, or five shades of one hue as shadcn/ui's color themes use. */
export function chart(config: CreateConfig, dark: boolean): Hsl[] {
  if (config.chart === "default") return DEFAULT_CHART[dark ? "dark" : "light"];
  const p = palettes[config.chart === "base" ? config.base : config.chart];
  return (["300", "500", "600", "700", "800"] as const).map((shade) => p[shade]);
}

export const radiusPx = (config: CreateConfig) => radii.find((r) => r.value === config.radius)?.px ?? 10;
export const font = (config: CreateConfig) => fonts.find((f) => f.value === config.font) ?? fonts[0];

/** A swatch color for an option, in CSS. */
export const swatch = (name: string, shade: Shade = "500") => {
  const p = palettes[name];
  if (!p) return "transparent";
  const [h, s, l] = p[shade];
  return `hsl(${h} ${s}% ${l}%)`;
};

const fmt = (n: number) => (Number.isInteger(n) ? `${n}.0` : `${n}`);
const c = ([h, s, l, a]: Hsla) => `c(${fmt(h)}, ${fmt(s)}, ${fmt(l)})` + (a === undefined ? "" : `.opacity(${fmt(a)})`);

/**
 * The configuration as a theme.rs to drop into `src/theme.rs`: registry/theme.rs with these
 * colors and radius. Keep the template in step with that file.
 */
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

use gpui::{hsla, px, App, FocusHandle, Global, Hsla, InteractiveElement, Pixels, WeakFocusHandle, Window};

#[derive(Clone, Debug)]
pub struct Theme {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub radius: Pixels,
}

impl Global for Theme {}

/// HSL helper that takes degrees and percentages, like CSS.
fn c(h: f32, s: f32, l: f32) -> Hsla {
    hsla(h / 360.0, s / 100.0, l / 100.0, 1.0)
}

/// A \`#rrggbb\` color.
fn hex(rgb: u32) -> Hsla {
    gpui::rgb(rgb).into()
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

    /// shadcn's corner scale, all derived from \`radius\` (its \`--radius\`, 10px by default), so
    /// changing the one value rounds every component in proportion.
    /// \`rounded-sm\`: 6px by default.
    pub fn radius_sm(&self) -> Pixels {
        self.radius * 0.6
    }

    /// \`rounded-md\`: 8px by default.
    pub fn radius_md(&self) -> Pixels {
        self.radius * 0.8
    }

    /// \`rounded-lg\`, the radius itself: 10px by default.
    pub fn radius_lg(&self) -> Pixels {
        self.radius
    }

    /// \`rounded-xl\`: 14px by default.
    pub fn radius_xl(&self) -> Pixels {
        self.radius * 1.4
    }

    /// \`rounded-2xl\`: 18px by default.
    pub fn radius_2xl(&self) -> Pixels {
        self.radius * 1.8
    }

    /// \`rounded-3xl\`: 22px by default.
    pub fn radius_3xl(&self) -> Pixels {
        self.radius * 2.2
    }

    /// \`rounded-4xl\`: 26px by default.
    pub fn radius_4xl(&self) -> Pixels {
        self.radius * 2.6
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

/// Set by a host that grows the view's frame to the whole page while an overlay is up, like the
/// docs site's previews. Overlays that anchor to a trigger, such as a hover card, wait for the
/// frame to grow before placing themselves. Apps leave it unset.
#[derive(Default)]
pub struct OverlayHost;

impl Global for OverlayHost {}

/// Called by overlay components each frame they are showing.
pub fn mark_overlay(cx: &mut App) {
    cx.default_global::<OverlayCount>().0 += 1;
}

/// The control code focused with [\`focus_visibly\`]. Its focus ring shows even though the pointer
/// was used last, until the next pointer press.
#[derive(Default)]
struct VisibleFocus(Option<WeakFocusHandle>);

impl Global for VisibleFocus {}

/// Focuses \`handle\` and shows its focus ring, as a browser does when a script moves focus after
/// keyboard use. A form's \`set_focus\` uses it, so focus moved to an error is easy to find.
pub fn focus_visibly(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(handle, cx);
    cx.set_global(VisibleFocus(Some(handle.downgrade())));
}

/// Whether a control draws its focus ring, like CSS \`:focus-visible\`: it has focus, and the
/// keyboard was used last or code moved focus there with [\`focus_visibly\`].
pub fn focus_visible(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window) && (window.last_input_was_keyboard() || focused_visibly(handle, cx))
}

fn focused_visibly(handle: &FocusHandle, cx: &App) -> bool {
    cx.try_global::<VisibleFocus>()
        .and_then(|focus| focus.0.as_ref()?.upgrade())
        .is_some_and(|focused| &focused == handle)
}

/// Ends a ring from [\`focus_visibly\`] on the next pointer press, inside the control or out, as
/// \`:focus-visible\` ends. Focusable controls add it to the element that tracks their focus.
pub trait FocusRing: InteractiveElement {
    fn end_visible_focus_on_press(self, handle: &FocusHandle, cx: &App) -> Self {
        if !focused_visibly(handle, cx) {
            return self;
        }
        let end = |window: &mut Window, cx: &mut App| {
            cx.set_global(VisibleFocus(None));
            window.refresh();
        };
        self.capture_any_mouse_down(move |_, window, cx| end(window, cx))
            .on_mouse_down_out(move |_, window, cx| end(window, cx))
    }
}

impl<E: InteractiveElement> FocusRing for E {}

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
