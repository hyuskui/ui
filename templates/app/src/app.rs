//! The app itself, the same on iOS and Android. src/main.rs (iOS) and src/lib.rs (Android) call
//! init, then open a window with Home in it.

use std::borrow::Cow;

use gpui::{App, Context, FontWeight, Hsla, Render, Window, div, prelude::*, px, rgb};

/// Runs once at launch on both platforms, before the window opens. After `cargo hyuskui add`,
/// set up the theme the components read here: `crate::theme::init(cx);`
pub fn init(cx: &mut App) {
    load_fonts(cx);
}

/// The hyuskui components set their type in Geist and Geist Mono (SIL Open Font License,
/// assets/fonts/Geist-OFL.txt). GPUI draws only the fonts it can find or is given, and on Android
/// it finds no weights but regular, so the app brings its own.
fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/GeistMono-Regular.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log::error!("couldn't load the fonts: {error:#}");
    }
}

const FONT: &str = "Geist";
const MONO: &str = "Geist Mono";

/// The name under the icon; `cargo hyuskui new --display-name` sets it.
const APP_NAME: &str = "My App";

/// Shown behind the first frame too: keep it in step with android/app/src/main/res/values/colors.xml.
pub const BACKGROUND: u32 = 0xffffff;
const FOREGROUND: u32 = 0x0a0a0a;
const MUTED: u32 = 0x737373;
const SURFACE: u32 = 0xf5f5f5;
const BORDER: u32 = 0xe5e5e5;

// The next steps name this platform's own components and store.
#[cfg(target_os = "android")]
const ADD: &str = "cargo hyuskui add android/list";
#[cfg(not(target_os = "android"))]
const ADD: &str = "cargo hyuskui add ios/list";
#[cfg(target_os = "android")]
const SHIP: &str = "Ship to Google Play";
#[cfg(not(target_os = "android"))]
const SHIP: &str = "Ship to TestFlight";
#[cfg(target_os = "android")]
const SHIP_COMMAND: &str = "cargo hyuskui deploy android submit";
#[cfg(not(target_os = "android"))]
const SHIP_COMMAND: &str = "cargo hyuskui deploy ios submit";

pub struct Home {
    count: u32,
}

impl Home {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { count: 0 }
    }
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The window spans the whole screen; keep content clear of the notch, status bar and
        // home indicator or navigation bar.
        let safe = window.insets().safe_area;
        let caption = match self.count {
            0 => "Tap to count".to_string(),
            1 => "1 tap".to_string(),
            n => format!("{n} taps"),
        };

        div()
            .size_full()
            .pt(safe.top)
            .pb(safe.bottom)
            .pl(safe.left)
            .pr(safe.right)
            .bg(rgb(BACKGROUND))
            .text_color(rgb(FOREGROUND))
            .font_family(FONT)
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .px(px(24.))
                    .pt(px(20.))
                    .pb(px(16.))
                    .child(header())
                    .child(counter(self.count, caption, cx))
                    .child(next_steps()),
            )
    }
}

fn header() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(34.))
                .line_height(px(41.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(APP_NAME),
        )
        .child(
            div()
                .text_size(px(17.))
                .line_height(px(24.))
                .text_color(rgb(MUTED))
                .child("Edit src/app.rs and save. The app rebuilds on every device it runs on."),
        )
}

fn counter(count: u32, caption: String, cx: &mut Context<Home>) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(28.))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(96.))
                        .line_height(px(104.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(count.to_string()),
                )
                .child(div().text_size(px(17.)).text_color(rgb(MUTED)).child(caption)),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    button("count", "Count", true).on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
                )
                // Reset appears once there is something to reset, and keeps its place.
                .child(
                    button("reset", "Reset", false)
                        .when(count == 0, |this| this.invisible())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.count = 0;
                            cx.notify();
                        })),
                ),
        )
}

fn button(id: &'static str, label: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    let (bg, fg) = if primary {
        (FOREGROUND, BACKGROUND)
    } else {
        (SURFACE, FOREGROUND)
    };
    div()
        .id(id)
        .h(px(52.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(14.))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(17.))
        .font_weight(FontWeight::SEMIBOLD)
        .active(move |this| this.bg(Hsla::from(rgb(bg)).blend(Hsla::from(rgb(fg)).opacity(0.12))))
        .child(label)
}

fn next_steps() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(rgb(BORDER))
        .child(step("Add a component", ADD))
        .child(step(SHIP, SHIP_COMMAND))
}

fn step(title: &'static str, command: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .py(px(14.))
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(div().text_size(px(15.)).font_weight(FontWeight::MEDIUM).child(title))
        .child(
            div()
                .font_family(MONO)
                .text_size(px(13.))
                .text_color(rgb(MUTED))
                .child(command),
        )
}
