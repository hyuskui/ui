//! Design tokens shared by every hyuskui component.
//!
//! Install once with `cargo hyuskui init`, then edit freely: the file is yours.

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

/// The control code focused with [`focus_visibly`]. Its focus ring shows even though the pointer
/// was used last, until the next pointer press.
#[derive(Default)]
struct VisibleFocus(Option<WeakFocusHandle>);

impl Global for VisibleFocus {}

/// Focuses `handle` and shows its focus ring, as a browser does when a script moves focus after
/// keyboard use. A form's `set_focus` uses it, so focus moved to an error is easy to find.
pub fn focus_visibly(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(handle, cx);
    cx.set_global(VisibleFocus(Some(handle.downgrade())));
}

/// Whether a control draws its focus ring, like CSS `:focus-visible`: it has focus, and the
/// keyboard was used last or code moved focus there with [`focus_visibly`].
pub fn focus_visible(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window) && (window.last_input_was_keyboard() || focused_visibly(handle, cx))
}

fn focused_visibly(handle: &FocusHandle, cx: &App) -> bool {
    cx.try_global::<VisibleFocus>()
        .and_then(|focus| focus.0.as_ref()?.upgrade())
        .is_some_and(|focused| &focused == handle)
}

/// Ends a ring from [`focus_visibly`] on the next pointer press, inside the control or out, as
/// `:focus-visible` ends. Focusable controls add it to the element that tracks their focus.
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
