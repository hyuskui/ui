//! The app itself, the same on iOS and Android. src/main.rs (iOS) and src/lib.rs (Android) call
//! init, then open a window with Home in it.

use gpui::{App, Context, FontWeight, Hsla, Render, Window, div, prelude::*, px, rgb};

/// Runs once at launch on both platforms, before the window opens. After `cargo hyuskui add`,
/// set up the theme the components read here: `crate::theme::init(cx);`
pub fn init(_cx: &mut App) {}

/// Shown behind the first frame too: keep it in step with android/app/src/main/res/values/colors.xml.
pub const BACKGROUND: u32 = 0xffffff;
const FOREGROUND: u32 = 0x0a0a0a;
const MUTED: u32 = 0x737373;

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
        let label = match self.count {
            0 => "Tap the button".to_string(),
            1 => "Tapped once".to_string(),
            n => format!("Tapped {n} times"),
        };

        div()
            .size_full()
            .pt(safe.top)
            .pb(safe.bottom)
            .pl(safe.left)
            .pr(safe.right)
            .bg(rgb(BACKGROUND))
            .text_color(rgb(FOREGROUND))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                div()
                    .text_size(px(28.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Hello from hyuskui"),
            )
            .child(div().text_size(px(16.)).text_color(rgb(MUTED)).child(label))
            .child(
                div()
                    .id("count")
                    .mt_4()
                    .px_6()
                    .py_3()
                    .rounded(px(12.))
                    .bg(rgb(FOREGROUND))
                    .text_color(rgb(BACKGROUND))
                    .text_size(px(17.))
                    .font_weight(FontWeight::MEDIUM)
                    .active(|this| this.bg(Hsla::from(rgb(FOREGROUND)).opacity(0.8)))
                    .child("Count")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
