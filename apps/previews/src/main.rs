#![cfg_attr(target_family = "wasm", no_main)]

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

use std::borrow::Cow;

use gpui::{AnyElement, AnyView, App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};

use theme::{ActiveTheme, Theme};

const SANS: &str = "Geist";

/// Wraps a stateless demo function in a view so every preview is an `AnyView`.
struct Stateless(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Stateless {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn stateless(cx: &mut App, render: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> AnyView {
    cx.new(|_| Stateless(Box::new(render))).into()
}

struct Preview {
    demo: Option<AnyView>,
    name: String,
}

impl Render for Preview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(SANS)
            .text_size(px(14.0))
            .child(match &self.demo {
                Some(view) => view.clone().into_any_element(),
                None => div()
                    .text_color(theme.muted_foreground)
                    .child(format!("No preview named \"{}\". Available: {}", self.name, DEMOS.join(", ")))
                    .into_any_element(),
            })
    }
}

fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Geist-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/GeistMono-Regular.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log_error(&format!("failed to load fonts: {error:#}"));
    }
}

/// `?c=button&theme=dark` on the web; `previews button dark` natively.
fn params() -> (String, bool) {
    #[cfg(target_family = "wasm")]
    {
        let search = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
        let query = web_sys::UrlSearchParams::new_with_str(&search).ok();
        let get = |key: &str| query.as_ref().and_then(|q| q.get(key));
        (get("c").unwrap_or_else(|| "button".into()), get("theme").as_deref() == Some("dark"))
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let mut args = std::env::args().skip(1);
        (args.next().unwrap_or_else(|| "button".into()), args.next().as_deref() == Some("dark"))
    }
}

fn run(app: gpui::Application) {
    app.run(|cx: &mut App| {
        load_fonts(cx);
        let (name, dark) = params();
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });

        let bounds = Bounds::centered(None, size(px(720.), px(360.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let demo = demo(&name, cx);
                cx.new(|_| Preview { demo, name })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

#[cfg(target_family = "wasm")]
fn log_error(message: &str) {
    web_sys::console::error_1(&message.into());
}

#[cfg(not(target_family = "wasm"))]
fn log_error(message: &str) {
    eprintln!("{message}");
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run(gpui_platform::application());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run(gpui_platform::single_threaded_web());
}
