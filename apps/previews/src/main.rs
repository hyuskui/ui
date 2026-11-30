#![cfg_attr(target_family = "wasm", no_main)]

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

#[cfg(test)]
mod form_tests;

use std::{borrow::Cow, cell::Cell, rc::Rc};

use gpui::{
    AnyElement, AnyView, App, Bounds, Context, FocusHandle, KeyDownEvent, Pixels, Render, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, canvas, div, prelude::*, px, size,
};

use theme::{ActiveTheme, OverlayCount, Theme};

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
    /// Set by the docs page while this preview's frame covers the whole page for an overlay:
    /// the demo stays drawn where its box was, and the rest of the canvas is transparent.
    stage: Option<Bounds<Pixels>>,
    /// Whether the page was last told an overlay is up.
    overlay_reported: Rc<Cell<bool>>,
    /// Focused before anything else, so key events reach the root's Tab handler even before
    /// the user has focused a control. It isn't a tab stop itself.
    focus: FocusHandle,
}

impl Preview {
    fn new(demo: Option<AnyView>, name: String, cx: &mut Context<Self>) -> Self {
        host::listen(cx);
        Self {
            demo,
            name,
            stage: None,
            overlay_reported: Rc::new(Cell::new(false)),
            focus: cx.focus_handle(),
        }
    }
}

impl Render for Preview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let content = match &self.demo {
            Some(view) => view.clone().into_any_element(),
            None => div()
                .text_color(theme.muted_foreground)
                .child(format!(
                    "No preview named \"{}\". Available: {}",
                    self.name,
                    DEMOS.join(", ")
                ))
                .into_any_element(),
        };
        let stage_box = div()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .bg(theme.background);
        let reported = self.overlay_reported.clone();

        div()
            .track_focus(&self.focus)
            // GPUI leaves Tab to the app, like a keymap entry. Stopping propagation also keeps
            // the browser from moving its own focus out of the canvas.
            .on_key_down(|event: &KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.key != "tab" || keystroke.modifiers.control || keystroke.modifiers.alt {
                    return;
                }
                if keystroke.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            })
            .size_full()
            .relative()
            .text_color(theme.foreground)
            .font_family(SANS)
            .text_size(px(14.0))
            .map(|this| match self.stage {
                Some(stage) => this.child(
                    stage_box
                        .absolute()
                        .left(stage.origin.x)
                        .top(stage.origin.y)
                        .w(stage.size.width)
                        .h(stage.size.height)
                        .child(content),
                ),
                None => this.child(stage_box.size_full().child(content)),
            })
            // Runs after every overlay in the frame has rendered and counted itself.
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, _, cx| {
                        let open = cx.try_global::<OverlayCount>().is_some_and(|count| count.0 > 0);
                        cx.set_global(OverlayCount(0));
                        if open != reported.get() {
                            reported.set(open);
                            host::report_overlay(open);
                        }
                    },
                )
                .absolute()
                .size_0(),
            )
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
        let search = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let query = web_sys::UrlSearchParams::new_with_str(&search).ok();
        let get = |key: &str| query.as_ref().and_then(|q| q.get(key));
        (
            get("c").unwrap_or_else(|| "button".into()),
            get("theme").as_deref() == Some("dark"),
        )
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let mut args = std::env::args().skip(1);
        (
            args.next().unwrap_or_else(|| "button".into()),
            args.next().as_deref() == Some("dark"),
        )
    }
}

fn run(app: gpui::Application) {
    app.run(|cx: &mut App| {
        load_fonts(cx);
        let (name, dark) = params();
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });

        let bounds = Bounds::centered(None, size(px(720.), px(360.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                // Transparent so the docs page shows around the demo while an overlay covers it.
                window.set_background_appearance(WindowBackgroundAppearance::Transparent);
                let demo = demo(&name, cx);
                let preview = cx.new(|cx| Preview::new(demo, name, cx));
                let focus = preview.read(cx).focus.clone();
                window.focus(&focus, cx);
                preview
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

/// Talks to the docs page that embeds this preview in an iframe.
#[cfg(target_family = "wasm")]
mod host {
    use futures::StreamExt;
    use gpui::{Bounds, Context, point, px, size};
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    use super::Preview;

    fn number(data: &JsValue, key: &str) -> f32 {
        js_sys::Reflect::get(data, &key.into())
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32
    }

    /// `{ hyuskuiHost: { expanded, x, y, w, h } }` from the page: where the demo box sits
    /// while the frame covers the page, or `expanded: false` once it's back in place.
    pub fn listen(cx: &mut Context<Preview>) {
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            let Ok(host) = js_sys::Reflect::get(&event.data(), &"hyuskuiHost".into()) else {
                return;
            };
            if !host.is_object() {
                return;
            }
            let expanded = js_sys::Reflect::get(&host, &"expanded".into())
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let stage = expanded.then(|| Bounds {
                origin: point(px(number(&host, "x")), px(number(&host, "y"))),
                size: size(px(number(&host, "w")), px(number(&host, "h"))),
            });
            tx.unbounded_send(stage).ok();
        });
        if let Some(window) = web_sys::window() {
            window
                .add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref())
                .ok();
        }
        on_message.forget();

        cx.spawn(async move |this, cx| {
            while let Some(stage) = rx.next().await {
                if this
                    .update(cx, |preview, cx| {
                        preview.stage = stage;
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// Tells the page an overlay opened or closed: `{ hyuskuiPreview: "overlay", open }`.
    pub fn report_overlay(open: bool) {
        let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) else {
            return;
        };
        let message = js_sys::Object::new();
        js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &"overlay".into()).ok();
        js_sys::Reflect::set(&message, &"open".into(), &open.into()).ok();
        parent.post_message(&message, "*").ok();
    }
}

#[cfg(not(target_family = "wasm"))]
mod host {
    pub fn listen(_: &mut gpui::Context<super::Preview>) {}
    pub fn report_overlay(_: bool) {}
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
