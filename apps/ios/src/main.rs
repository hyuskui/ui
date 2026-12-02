//! hyuskui on iOS: a gallery of every registry demo, run with GPUI's native iOS backend.

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

use std::borrow::Cow;

use gpui::{AnyElement, AnyView, App, Context, Render, Window, WindowOptions, div, prelude::*, px};
use theme::{ActiveTheme, Theme};

/// Wraps a stateless demo function in a view, as apps/previews does.
struct Stateless(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Stateless {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn stateless(cx: &mut App, render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> AnyView {
    cx.new(|_| Stateless(Box::new(render))).into()
}

struct Gallery {
    open: Option<(String, AnyView)>,
    dark: bool,
}

impl Gallery {
    fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });
        #[cfg(target_os = "ios")]
        gpui_ios::ios::set_status_bar_style(if dark {
            gpui_ios::StatusBarContentStyle::Light
        } else {
            gpui_ios::StatusBarContentStyle::Dark
        });
        // Demos built under the old theme cache nothing, but re-create the open one to be safe.
        if let Some((name, _)) = self.open.take() {
            if let Some(view) = demo(&name, cx) {
                self.open = Some((name, view));
            }
        }
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let safe = window.insets().safe_area;

        let pill = |id: &'static str, label: String| {
            div()
                .id(id)
                .px_3()
                .py_1p5()
                .rounded(px(8.))
                .border_1()
                .border_color(theme.border)
                .text_size(px(15.))
                .child(label)
        };

        let title = self
            .open
            .as_ref()
            .map(|(n, _)| n.clone())
            .unwrap_or_else(|| "hyuskui".into());
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(theme.border)
            .child(if self.open.is_some() {
                pill("back", "‹ Back".into())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = None;
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                div().w(px(60.)).into_any_element()
            })
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                pill("theme", if self.dark { "Light".into() } else { "Dark".into() })
                    .on_click(cx.listener(|this, _, _, cx| this.set_dark(!this.dark, cx))),
            );

        let body = match &self.open {
            Some((_, view)) => div()
                .id("demo")
                .flex_1()
                .overflow_y_scroll()
                .p_4()
                .child(view.clone())
                .into_any_element(),
            None => div()
                .id("list")
                .flex_1()
                .overflow_y_scroll()
                .children(DEMOS.iter().enumerate().map(|(i, name)| {
                    let name: &'static str = name;
                    div()
                        .id(i)
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(theme.border)
                        .text_size(px(16.))
                        .child(name)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(view) = demo(name, cx) {
                                this.open = Some((name.to_string(), view));
                                cx.notify();
                            }
                        }))
                }))
                .into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family("Geist")
            .text_size(px(14.))
            .pt(safe.top)
            .pb(safe.bottom)
            .pl(safe.left)
            .pr(safe.right)
            .child(header)
            .child(body)
    }
}

fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/GeistMono-Regular.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("failed to load fonts: {error:#}");
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        load_fonts(cx);
        cx.set_global(Theme::light());
        #[cfg(target_os = "ios")]
        gpui_ios::ios::set_status_bar_style(gpui_ios::StatusBarContentStyle::Dark);
        // HYUSKUI_DEMO opens one demo at launch, for screenshots.
        let start = std::env::var("HYUSKUI_DEMO").ok().filter(|s| !s.is_empty());
        let dark = std::env::var("HYUSKUI_DARK").is_ok_and(|s| !s.is_empty());
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|cx| {
                let mut gallery = Gallery {
                    open: None,
                    dark: false,
                };
                if dark {
                    gallery.set_dark(true, cx);
                }
                if let Some(name) = start {
                    if let Some(view) = demo(&name, cx) {
                        gallery.open = Some((name, view));
                    }
                }
                gallery
            })
        })
        .unwrap();
        cx.activate(true);
    });
}
