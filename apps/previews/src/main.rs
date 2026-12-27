#![cfg_attr(target_family = "wasm", no_main)]

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

#[cfg(test)]
mod deep_links_tests;
#[cfg(test)]
mod device_api_tests;
#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod payments_tests;
#[cfg(test)]
mod push_tests;
#[cfg(test)]
mod secure_storage_tests;

use std::{borrow::Cow, cell::Cell, rc::Rc};

use gpui::{
    AnyElement, AnyView, App, Bounds, Context, FocusHandle, KeyDownEvent, MouseButton, Pixels, Point, Render, Size,
    Window, WindowBackgroundAppearance, WindowBounds, WindowOptions, canvas, div, prelude::*, px, size,
};

use theme::{ActiveTheme, OverlayCount, Theme, ToastArea};

const SANS: &str = "Geist";
/// Space around the demo inside its frame. Blocks are whole pages and fill their frame edge to
/// edge, as on shadcn's /blocks.
const STAGE_PADDING: f32 = 24.0;

fn stage_padding(name: &str) -> f32 {
    // Measured on ui.shadcn.com: blocks, the /charts gallery and the chart page's main demo fill
    // their frame; the chart page's step examples sit 40px in, as wide demos do there.
    // The chat fills its frame too. With padding it measured the padded frame and asked for
    // 80px more each frame, so it grew without end.
    // The phone sets fill the docs site's phone frame edge to edge, like an app fills the screen.
    if name.starts_with("blocks/")
        || name.starts_with("charts/")
        || name.starts_with("ios/")
        || name.starts_with("android/")
        || name == "chart"
        || name == "ai/chat"
    {
        0.0
    } else if name.starts_with("chart/") {
        40.0
    } else {
        STAGE_PADDING
    }
}

/// The preview's text font. The /create page swaps it at runtime.
struct PreviewFont(gpui::SharedString);

impl gpui::Global for PreviewFont {}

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
    /// How far the stage just moved, waiting to be replayed. GPUI keeps the last pointer position
    /// in window coordinates, so when the frame grows (or shrinks back) and the demo is redrawn
    /// elsewhere in it, the pointer would hit-test at a stale spot until the mouse moves: a
    /// hover-opened overlay thinks the pointer left and closes. Once the window has resized (GPUI's
    /// `bounds_changed` resets the pointer to the platform's stale position), the pointer is
    /// replayed shifted by this. A real move first makes it unnecessary, so it is dropped then.
    pointer_shift: Rc<Cell<Option<PendingShift>>>,
    /// The mouse button held, from the last real pointer events, so the replay doesn't end a drag.
    pressed: Rc<Cell<Option<MouseButton>>>,
    /// What the page was last told is up: nothing, a modal overlay, or only toasts.
    overlay_reported: Rc<Cell<Layer>>,
    /// Where the toasts are while only toasts are up, so a pointer anywhere else can go back to
    /// the page.
    toasts: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The frame height the page was last told the demo needs.
    height_reported: Rc<Cell<f32>>,
    /// Focused before anything else, so key events reach the root's Tab handler even before
    /// the user has focused a control. It isn't a tab stop itself.
    focus: FocusHandle,
}

/// What covers the page. A modal blocks it; toasts float in its corner and leave the rest of
/// the page working.
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    None,
    Modal,
    Toasts,
}

/// A pointer replay waiting for the window to resize.
#[derive(Clone, Copy)]
struct PendingShift {
    shift: Point<Pixels>,
    /// The viewport when the shift was first seen; the replay waits for it to change.
    size: Option<Size<Pixels>>,
    /// Frames waited, in case the window had already resized before the shift was seen.
    frames: u8,
}

/// How many frames a replay waits for the resize before going ahead anyway.
const SHIFT_WAIT_FRAMES: u8 = 10;

impl Preview {
    fn new(demo: Option<AnyView>, name: String, cx: &mut Context<Self>) -> Self {
        host::listen(cx);
        Self {
            demo,
            name,
            stage: None,
            pointer_shift: Rc::new(Cell::new(None)),
            pressed: Rc::new(Cell::new(None)),
            overlay_reported: Rc::new(Cell::new(Layer::None)),
            toasts: Rc::new(Cell::new(None)),
            height_reported: Rc::new(Cell::new(0.0)),
            focus: cx.focus_handle(),
        }
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(mut pending) = self.pointer_shift.get() {
            let viewport = window.viewport_size();
            let size = *pending.size.get_or_insert(viewport);
            if viewport != size || pending.frames >= SHIFT_WAIT_FRAMES {
                self.pointer_shift.set(None);
                let (shift, pressed) = (pending.shift, self.pressed.get());
                window.on_next_frame(move |window, cx| {
                    let event = gpui::MouseMoveEvent {
                        position: window.mouse_position() + shift,
                        pressed_button: pressed,
                        modifiers: window.modifiers(),
                    };
                    window.dispatch_event(gpui::PlatformInput::MouseMove(event), cx);
                });
            } else {
                pending.frames += 1;
                self.pointer_shift.set(Some(pending));
                window.request_animation_frame();
            }
        }
        // Real pointer events: they track the held button, and a real move makes a pending
        // replay unnecessary.
        let (pending, pressed) = (self.pointer_shift.clone(), self.pressed.clone());
        let (toasts, stage) = (self.toasts.clone(), self.stage);
        let pointer_events = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (moves_pending, moves_pressed) = (pending.clone(), pressed.clone());
                let (move_toasts, wheel_toasts) = (toasts.clone(), toasts.clone());
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, _| {
                    if phase != gpui::DispatchPhase::Capture {
                        return;
                    }
                    // While toasts float over the page, a pointer over neither the demo nor the
                    // toasts belongs to the page, unless a drag is under way.
                    if let (Some(area), Some(stage)) = (move_toasts.get(), stage)
                        && event.pressed_button.is_none()
                        && !area.contains(&event.position)
                        && !stage.contains(&event.position)
                    {
                        host::report_passthrough(0.0);
                    }
                    moves_pressed.set(event.pressed_button);
                    // Only a move after the resize carries the new coordinates; one before it
                    // is still in the old frame's, so the replay stays pending.
                    let resized = moves_pending
                        .get()
                        .is_some_and(|pending| pending.size.is_some_and(|size| size != window.viewport_size()));
                    if resized {
                        moves_pending.set(None);
                    }
                });
                // A wheel turned over the page with no move first: hand the page the pointer and
                // the scroll, which it would otherwise lose.
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, _, _| {
                    if phase != gpui::DispatchPhase::Capture {
                        return;
                    }
                    if let (Some(area), Some(stage)) = (wheel_toasts.get(), stage)
                        && !stage.contains(&event.position)
                    {
                        // GPUI's delta is the content's motion, the opposite of the page's scroll.
                        let scroll = -f32::from(event.delta.pixel_delta(px(20.0)).y);
                        // Toasts sit in the page's corner and don't scroll themselves, so a wheel
                        // over them scrolls the page, as it does over sonner's. Over the demo,
                        // index.html passes the wheel on unless the demo scrolls inside itself.
                        if area.contains(&event.position) {
                            host::report_scroll(scroll);
                        } else {
                            host::report_passthrough(scroll);
                        }
                    }
                });
                let downs = pressed.clone();
                window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, _| {
                    if phase == gpui::DispatchPhase::Capture {
                        downs.set(Some(event.button));
                    }
                });
                let ups = pressed.clone();
                window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, _, _| {
                    if phase == gpui::DispatchPhase::Capture {
                        ups.set(None);
                    }
                });
            },
        )
        .absolute()
        .size_0();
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
        let padding = stage_padding(&self.name);
        let stage_box = div()
            .flex()
            .items_center()
            .justify_center()
            .p(px(padding))
            .bg(theme.background);
        let reported = self.overlay_reported.clone();
        let toasts = self.toasts.clone();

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
            .font_family(
                cx.try_global::<PreviewFont>()
                    .map(|font| font.0.clone())
                    .unwrap_or_else(|| SANS.into()),
            )
            .text_size(px(14.0))
            .child(pointer_events)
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
                // Like shadcn's previews, the frame grows when the demo outgrows it, e.g. after
                // adding attachments, and shrinks back to the page's height when it fits again.
                None => {
                    let reported = self.height_reported.clone();
                    this.child(
                        stage_box
                            .size_full()
                            .child(content)
                            .on_children_prepainted(move |children, _, _| {
                                let Some(child) = children.first() else { return };
                                let needed = (f32::from(child.size.height) + 2.0 * padding).ceil();
                                if needed != reported.get() {
                                    reported.set(needed);
                                    host::report_height(needed);
                                }
                            }),
                    )
                }
            })
            // Runs after every overlay in the frame has rendered and counted itself.
            .child(
                canvas(
                    |_, _, _| {},
                    move |_, _, _, cx| {
                        let open = cx.try_global::<OverlayCount>().is_some_and(|count| count.0 > 0);
                        cx.set_global(OverlayCount(0));
                        let area = cx.try_global::<ToastArea>().and_then(|area| area.0);
                        cx.set_global(ToastArea(None));
                        let layer = match (open, area) {
                            (true, _) => Layer::Modal,
                            (false, Some(_)) => Layer::Toasts,
                            (false, None) => Layer::None,
                        };
                        if layer != reported.get() {
                            reported.set(layer);
                            host::report_overlay(layer != Layer::None, layer == Layer::Toasts);
                        }
                        let area = area.filter(|_| layer == Layer::Toasts);
                        if area != toasts.get() {
                            toasts.set(area);
                            if let Some(area) = area {
                                host::report_toasts(area);
                            }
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
        // The Android set draws in Roboto, as Android does.
        Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Medium.ttf")),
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
        // The gallery sells through the demo store; a real app installs StoreKit, Play Billing or Stripe.
        ui::payments::init(ui::payments::DemoStore::new(), cx);
        // An iPhone with Face ID for the iOS set, a phone with a fingerprint sensor for Android's.
        let sensor = if name.starts_with("android/") {
            ui::secure_storage::Biometry::Fingerprint
        } else {
            ui::secure_storage::Biometry::FaceId
        };
        ui::secure_storage::init(ui::secure_storage::DemoVault::with(sensor), cx);
        // Notification demos answer from the demo backend: no APNs or FCM on the web.
        ui::push::init(ui::push::DemoPush::new(), cx);
        // NFC demos find a pretend tag: a browser has no NFC.
        ui::nfc::init(ui::nfc::DemoNfc::new(), cx);
        if name.starts_with("ios/") {
            // The docs site draws an iPhone 15 Pro's status bar and home indicator over the frame.
            cx.set_global(ios::kit::SafeAreaOverride(gpui::Edges {
                top: px(59.),
                bottom: px(34.),
                left: px(0.),
                right: px(0.),
            }));
        }
        if name.starts_with("android/") {
            // The docs site draws an Android phone's 24dp status bar and gesture bar over the frame.
            cx.set_global(touch::SafeAreaOverride(gpui::Edges {
                top: px(24.),
                bottom: px(24.),
                left: px(0.),
                right: px(0.),
            }));
        }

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
        .detach_and_log_err(cx);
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

    enum Message {
        Stage(Option<Bounds<gpui::Pixels>>),
        Theme(ThemeMessage),
    }

    /// `{ hyuskuiTheme: { colors: { background: [h, s, l, a], ... }, radius, chart: [[h, s, l], ...],
    /// font, fonts: [Uint8Array, ...] } }` from the /create page. Missing keys keep their value.
    struct ThemeMessage {
        colors: Vec<(String, gpui::Hsla)>,
        radius: Option<f32>,
        chart: Option<[gpui::Hsla; 5]>,
        font: Option<String>,
        fonts: Vec<Vec<u8>>,
    }

    fn hsla(value: &JsValue) -> Option<gpui::Hsla> {
        let parts: Vec<f32> = js_sys::Array::from(value)
            .iter()
            .filter_map(|v| v.as_f64())
            .map(|v| v as f32)
            .collect();
        match parts.as_slice() {
            [h, s, l] => Some(gpui::hsla(h / 360.0, s / 100.0, l / 100.0, 1.0)),
            [h, s, l, a] => Some(gpui::hsla(h / 360.0, s / 100.0, l / 100.0, *a)),
            _ => None,
        }
    }

    fn theme_message(data: &JsValue) -> ThemeMessage {
        let get = |key: &str| {
            js_sys::Reflect::get(data, &key.into())
                .ok()
                .filter(|v| !v.is_undefined() && !v.is_null())
        };
        let colors = get("colors")
            .map(|colors| {
                js_sys::Object::entries(&colors.into())
                    .iter()
                    .filter_map(|entry| {
                        let entry = js_sys::Array::from(&entry);
                        Some((entry.get(0).as_string()?, hsla(&entry.get(1))?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let chart = get("chart").and_then(|chart| {
            let colors: Vec<gpui::Hsla> = js_sys::Array::from(&chart).iter().filter_map(|c| hsla(&c)).collect();
            colors.try_into().ok()
        });
        let fonts = get("fonts")
            .map(|fonts| {
                js_sys::Array::from(&fonts)
                    .iter()
                    .map(|f| js_sys::Uint8Array::new(&f).to_vec())
                    .collect()
            })
            .unwrap_or_default();
        ThemeMessage {
            colors,
            radius: get("radius").and_then(|v| v.as_f64()).map(|v| v as f32),
            chart,
            font: get("font").and_then(|v| v.as_string()),
            fonts,
        }
    }

    fn apply(message: ThemeMessage, cx: &mut gpui::App) {
        use std::borrow::Cow;

        if !message.fonts.is_empty() {
            let fonts = message.fonts.into_iter().map(Cow::Owned).collect();
            if let Err(error) = cx.text_system().add_fonts(fonts) {
                super::log_error(&format!("failed to load fonts: {error:#}"));
            }
        }
        let mut theme = cx.global::<super::Theme>().clone();
        for (name, color) in message.colors {
            let slot = match name.as_str() {
                "background" => &mut theme.background,
                "foreground" => &mut theme.foreground,
                "card" => &mut theme.card,
                "card_foreground" => &mut theme.card_foreground,
                "muted" => &mut theme.muted,
                "muted_foreground" => &mut theme.muted_foreground,
                "primary" => &mut theme.primary,
                "primary_foreground" => &mut theme.primary_foreground,
                "secondary" => &mut theme.secondary,
                "secondary_foreground" => &mut theme.secondary_foreground,
                "accent" => &mut theme.accent,
                "accent_foreground" => &mut theme.accent_foreground,
                "destructive" => &mut theme.destructive,
                "destructive_foreground" => &mut theme.destructive_foreground,
                "border" => &mut theme.border,
                "input" => &mut theme.input,
                "ring" => &mut theme.ring,
                _ => continue,
            };
            *slot = color;
        }
        if let Some(radius) = message.radius {
            theme.radius = px(radius);
        }
        cx.set_global(theme);
        if let Some(chart) = message.chart {
            cx.set_global(crate::ui::chart::ChartColors(chart));
        }
        if let Some(font) = message.font {
            cx.set_global(super::PreviewFont(font.into()));
        }
        cx.refresh_windows();
    }

    /// Messages from the page: `{ hyuskuiHost: { expanded, float, x, y, w, h } }` says where the demo box
    /// sits while the frame covers the page (or `expanded: false` once it's back in place), and
    /// `{ hyuskuiTheme: ... }` re-themes the preview.
    pub fn listen(cx: &mut Context<Preview>) {
        // Only a preview inside a page's frame has a host that grows it for overlays; a
        // preview opened on its own is already the whole page.
        if let Some(window) = web_sys::window() {
            let framed = window
                .parent()
                .ok()
                .flatten()
                .is_some_and(|parent| !js_sys::Object::is(&parent, &window));
            if framed {
                cx.set_global(crate::theme::OverlayHost);
            }
        }
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            if let Ok(theme) = js_sys::Reflect::get(&event.data(), &"hyuskuiTheme".into()) {
                if theme.is_object() {
                    tx.unbounded_send(Message::Theme(theme_message(&theme))).ok();
                    return;
                }
            }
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
            tx.unbounded_send(Message::Stage(stage)).ok();
        });
        if let Some(window) = web_sys::window() {
            window
                .add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref())
                .ok();
        }
        on_message.forget();
        // The page's "ready" comes from the canvas appearing, which can be before this listener
        // exists; a host that sends theme messages waits for this instead.
        if let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) {
            let message = js_sys::Object::new();
            js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &"listening".into()).ok();
            parent.post_message(&message, "*").ok();
        }

        cx.spawn(async move |this, cx| {
            while let Some(message) = rx.next().await {
                if this
                    .update(cx, |preview, cx| match message {
                        Message::Stage(stage) => {
                            let origin =
                                |stage: Option<Bounds<gpui::Pixels>>| stage.map_or(point(px(0.), px(0.)), |b| b.origin);
                            let shift = origin(stage) - origin(preview.stage);
                            if shift != point(px(0.), px(0.)) {
                                let pending = preview.pointer_shift.get().map_or(
                                    super::PendingShift {
                                        shift,
                                        size: None,
                                        frames: 0,
                                    },
                                    |pending| super::PendingShift {
                                        shift: pending.shift + shift,
                                        ..pending
                                    },
                                );
                                preview.pointer_shift.set(Some(pending));
                            }
                            preview.stage = stage;
                            cx.notify();
                        }
                        Message::Theme(theme) => apply(theme, cx),
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    /// Tells the page how tall the frame must be to show the whole demo:
    /// `{ hyuskuiPreview: "height", height }`.
    pub fn report_height(height: f32) {
        let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) else {
            return;
        };
        let message = js_sys::Object::new();
        js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &"height".into()).ok();
        js_sys::Reflect::set(&message, &"height".into(), &height.into()).ok();
        parent.post_message(&message, "*").ok();
    }

    /// Tells the page an overlay opened or closed: `{ hyuskuiPreview: "overlay", open, float }`.
    /// `float` means only toasts are up: the frame covers the page but hands it the pointer
    /// outside the demo and the toasts, and the page keeps scrolling.
    pub fn report_overlay(open: bool, float: bool) {
        let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) else {
            return;
        };
        let message = js_sys::Object::new();
        js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &"overlay".into()).ok();
        js_sys::Reflect::set(&message, &"open".into(), &open.into()).ok();
        js_sys::Reflect::set(&message, &"float".into(), &float.into()).ok();
        parent.post_message(&message, "*").ok();
    }

    /// Where the floating toasts are, in the frame's coordinates:
    /// `{ hyuskuiPreview: "toasts", x, y, w, h }`.
    pub fn report_toasts(area: gpui::Bounds<gpui::Pixels>) {
        let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) else {
            return;
        };
        let message = js_sys::Object::new();
        js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &"toasts".into()).ok();
        for (key, value) in [
            ("x", area.origin.x),
            ("y", area.origin.y),
            ("w", area.size.width),
            ("h", area.size.height),
        ] {
            js_sys::Reflect::set(&message, &key.into(), &f32::from(value).into()).ok();
        }
        parent.post_message(&message, "*").ok();
    }

    /// Tells the page the pointer is over neither the demo nor the floating toasts, so the page
    /// should take it, and scroll by `scroll` pixels if a wheel turned there:
    /// `{ hyuskuiPreview: "passthrough", scroll }`.
    pub fn report_passthrough(scroll: f32) {
        post_scroll("passthrough", scroll);
    }

    /// Asks the page to scroll by `scroll` pixels while the frame keeps the pointer, for a wheel
    /// over the floating toasts: `{ hyuskuiPreview: "scroll", scroll }`.
    pub fn report_scroll(scroll: f32) {
        post_scroll("scroll", scroll);
    }

    fn post_scroll(state: &str, scroll: f32) {
        let Some(parent) = web_sys::window().and_then(|w| w.parent().ok().flatten()) else {
            return;
        };
        let message = js_sys::Object::new();
        js_sys::Reflect::set(&message, &"hyuskuiPreview".into(), &state.into()).ok();
        js_sys::Reflect::set(&message, &"scroll".into(), &scroll.into()).ok();
        parent.post_message(&message, "*").ok();
    }
}

#[cfg(not(target_family = "wasm"))]
mod host {
    pub fn listen(_: &mut gpui::Context<super::Preview>) {}
    pub fn report_overlay(_: bool, _: bool) {}
    pub fn report_toasts(_: gpui::Bounds<gpui::Pixels>) {}
    pub fn report_passthrough(_: f32) {}
    pub fn report_scroll(_: f32) {}
    pub fn report_height(_: f32) {}
}

#[cfg(target_family = "wasm")]
fn log_error(message: &str) {
    web_sys::console::error_1(&message.into());
}

#[cfg(not(target_family = "wasm"))]
fn log_error(message: &str) {
    eprintln!("{message}");
}

/// Prints GPUI's log, where hot reloading reports its connection and each patch it applied or
/// couldn't apply.
#[cfg(feature = "hot-reload")]
struct PrintLog;

#[cfg(feature = "hot-reload")]
impl log::Log for PrintLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn || metadata.target().starts_with("gpui::hot_reload")
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            println!("{}", record.args());
        }
    }

    fn flush(&self) {}
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    #[cfg(feature = "hot-reload")]
    if log::set_logger(&PrintLog).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    run(gpui_platform::application());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    let app = gpui_platform::single_threaded_web();
    // Without an HTTP client, `img()` with a URL never loads, so avatars fell back to initials.
    let http = gpui_platform_web::FetchHttpClient::new(app.foreground_executor().to_send());
    run(app.with_http_client(std::sync::Arc::new(http)));
}
