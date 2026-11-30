//! Design tokens shared by every hyuskui component.
//!
//! Install once with `cargo hyuskui init`, then edit freely: the file is yours.

// Not every app uses every token.
#![allow(dead_code)]

use gpui::{hsla, App, Global, Hsla, Pixels, px};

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

impl Theme {
    pub fn light() -> Self {
        Self {
            background: c(0.0, 0.0, 100.0),
            foreground: c(240.0, 10.0, 4.0),
            card: c(0.0, 0.0, 100.0),
            card_foreground: c(240.0, 10.0, 4.0),
            muted: c(240.0, 5.0, 96.0),
            muted_foreground: c(240.0, 4.0, 46.0),
            primary: c(240.0, 6.0, 10.0),
            primary_foreground: c(0.0, 0.0, 98.0),
            secondary: c(240.0, 5.0, 96.0),
            secondary_foreground: c(240.0, 6.0, 10.0),
            accent: c(240.0, 5.0, 96.0),
            accent_foreground: c(240.0, 6.0, 10.0),
            destructive: c(0.0, 72.0, 51.0),
            destructive_foreground: c(0.0, 0.0, 98.0),
            border: c(240.0, 6.0, 90.0),
            input: c(240.0, 6.0, 90.0),
            ring: c(18.0, 88.0, 54.0),
            radius: px(8.0),
        }
    }

    pub fn dark() -> Self {
        Self {
            background: c(240.0, 10.0, 4.0),
            foreground: c(0.0, 0.0, 98.0),
            card: c(240.0, 8.0, 6.0),
            card_foreground: c(0.0, 0.0, 98.0),
            muted: c(240.0, 4.0, 16.0),
            muted_foreground: c(240.0, 5.0, 65.0),
            primary: c(0.0, 0.0, 98.0),
            primary_foreground: c(240.0, 6.0, 10.0),
            secondary: c(240.0, 4.0, 16.0),
            secondary_foreground: c(0.0, 0.0, 98.0),
            accent: c(240.0, 4.0, 16.0),
            accent_foreground: c(0.0, 0.0, 98.0),
            destructive: c(0.0, 63.0, 50.0),
            destructive_foreground: c(0.0, 0.0, 98.0),
            border: c(240.0, 4.0, 16.0),
            input: c(240.0, 4.0, 16.0),
            ring: c(18.0, 88.0, 54.0),
            radius: px(8.0),
        }
    }
}

/// `cx.theme()` from anywhere you hold an `&App`.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// Call once at startup, before opening a window.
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

pub fn init(cx: &mut App) {
    cx.set_global(Theme::light());
}
