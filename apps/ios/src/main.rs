//! hyuskui on iOS: a gallery of every registry demo, run with GPUI's native iOS backend.
//! The iOS set (registry/ios) comes first and fills the screen; the desktop and web set follows.

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

use std::borrow::Cow;

use gpui::{AnyElement, AnyView, App, Context, Render, Subscription, Window, WindowOptions, div, prelude::*, px};
use theme::{ActiveTheme, Theme};
use ui::deep_links::Router;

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
    /// Launched straight into a demo for a screenshot: no way back to the list.
    chromeless: bool,
    _links: Subscription,
}

/// The gallery's links: `hyuskui://demo/ios/paywall` and `https://ui.hyuskui.com/demo/ios/paywall`
/// open that demo, and the NFC demo's tag link opens it. Only names in DEMOS get through.
fn links() -> Router<&'static str> {
    let known = |name: String| DEMOS.iter().copied().find(|demo| *demo == name);
    Router::new()
        .scheme("hyuskui")
        .domain("ui.hyuskui.com")
        .route("/demo/:set/:name", move |p| {
            known(format!("{}/{}", p.get("set")?, p.get("name")?))
        })
        .route("/demo/:name", move |p| known(p.get("name")?.to_string()))
        // What the NFC demo writes to a tag: https://ui.hyuskui.com/nfc/42.
        .route("/nfc/:id", |_| Some("ios/nfc"))
}

impl Gallery {
    fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });
        #[cfg(target_os = "ios")]
        gpui_platform_ios::ios::set_status_bar_style(if dark {
            gpui_platform_ios::StatusBarContentStyle::Light
        } else {
            gpui_platform_ios::StatusBarContentStyle::Dark
        });
        cx.notify();
    }

    fn open(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(view) = demo(name, cx) {
            self.open = Some((name.to_string(), view));
            cx.notify();
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let safe = window.insets().safe_area;
        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family("Geist")
            .text_size(px(14.));

        // The iOS set fills the screen edge to edge and handles the safe areas itself.
        if let Some((name, view)) = &self.open
            && name.starts_with("ios/")
        {
            return root
                .child(view.clone())
                .when(!self.chromeless, |this| {
                    this.child(
                        div()
                            .id("gallery")
                            .absolute()
                            .left(px(12.))
                            .bottom(safe.bottom + px(64.))
                            .px_3()
                            .py_1p5()
                            .rounded_full()
                            .bg(theme.foreground.opacity(0.75))
                            .text_color(theme.background)
                            .text_size(px(13.))
                            .child("‹ Gallery")
                            .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                    )
                })
                .into_any_element();
        }

        let pill = |id: &'static str, label: &'static str| {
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
            .map(|(name, _)| name.clone())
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
                pill("back", "‹ Back")
                    .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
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
                pill("theme", if self.dark { "Light" } else { "Dark" })
                    .on_click(cx.listener(|this, _, _, cx| this.set_dark(!this.dark, cx))),
            );

        let body = match &self.open {
            Some((_, view)) => div().id("demo").flex_1().overflow_y_scroll().p_4().child(view.clone()),
            None => {
                let mut list = div().id("list").flex_1().overflow_y_scroll();
                for (label, ios) in [("iOS", true), ("Desktop & Web", false)] {
                    list = list.child(
                        div()
                            .px_4()
                            .pt_5()
                            .pb_1()
                            .text_size(px(13.))
                            .text_color(theme.muted_foreground)
                            .child(label.to_uppercase()),
                    );
                    for (ix, name) in DEMOS
                        .iter()
                        .enumerate()
                        // The Android set has its own gallery, apps/android.
                        .filter(|(_, name)| !name.starts_with("android/") && name.starts_with("ios/") == ios)
                    {
                        let name: &'static str = name;
                        list = list.child(
                            div()
                                .id(ix)
                                .px_4()
                                .py_3()
                                .border_b_1()
                                .border_color(theme.border)
                                .text_size(px(16.))
                                .child(name)
                                .on_click(cx.listener(move |this, _, _, cx| this.open(name, cx))),
                        );
                    }
                }
                list
            }
        };

        root.pt(safe.top)
            .pb(safe.bottom)
            .pl(safe.left)
            .pr(safe.right)
            .child(header)
            .child(body)
            .into_any_element()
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

fn main() {
    #[cfg(feature = "hot-reload")]
    if log::set_logger(&PrintLog).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    let app = gpui_platform::application();
    // hyuskui:// links and Universal Links, at launch and while running.
    ui::deep_links::listen(&app);
    // Notification taps, the one that launches the app included.
    #[cfg(target_os = "ios")]
    ios::push::listen(&app);
    app.run(|cx: &mut App| {
        load_fonts(cx);
        cx.set_global(Theme::light());
        // The gallery sells through the demo store; a real app installs StoreKit, Play Billing or Stripe.
        // HYUSKUI_STORE=appstore sends the paywall to StoreKit instead, as a real app would.
        #[cfg(target_os = "ios")]
        if std::env::var("HYUSKUI_STORE").as_deref() == Ok("appstore") {
            ui::payments::init(ios::storekit::AppStore::new(), cx);
        } else {
            ui::payments::init(ui::payments::DemoStore::new(), cx);
        }
        #[cfg(not(target_os = "ios"))]
        ui::payments::init(ui::payments::DemoStore::new(), cx);
        // Secrets go to the real Keychain on iOS, as in an app.
        #[cfg(target_os = "ios")]
        ui::secure_storage::init(ios::keychain::Keychain::new(), cx);
        #[cfg(not(target_os = "ios"))]
        ui::secure_storage::init(ui::secure_storage::DemoVault::new(), cx);
        // Haptics, the share sheet, the review prompt and NFC, as a real app installs them.
        #[cfg(target_os = "ios")]
        {
            ui::haptics::init(ios::haptics::Taptic, cx);
            ui::nfc::init(ios::nfc::CoreNfc, cx);
            ui::share::init(ios::share::ActivitySheet, cx);
            ui::review::init(ios::review::StoreReview, cx);
        }
        // Notifications through APNs and UNUserNotificationCenter. A tapped notification with a
        // `url`, such as hyuskui://demo/ios/push, opens it like any deep link.
        #[cfg(target_os = "ios")]
        ui::push::init(ios::push::ApplePush::new(), cx);
        #[cfg(not(target_os = "ios"))]
        ui::push::init(ui::push::DemoPush::new(), cx);
        ui::push::open_links(cx).detach();
        #[cfg(target_os = "ios")]
        gpui_platform_ios::ios::set_status_bar_style(gpui_platform_ios::StatusBarContentStyle::Dark);
        // HYUSKUI_DEMO opens one demo at launch, for screenshots; HYUSKUI_DARK starts dark.
        let start = std::env::var("HYUSKUI_DEMO").ok().filter(|s| !s.is_empty());
        let dark = std::env::var("HYUSKUI_DARK").is_ok_and(|s| !s.is_empty());
        cx.open_window(WindowOptions::default(), move |_, cx| {
            cx.new(|cx: &mut Context<Gallery>| {
                // A link opens its demo, cold or warm; anything else is left alone.
                let router = links();
                let gallery = cx.entity().downgrade();
                let links = ui::deep_links::on_open_url(cx, move |url, cx: &mut App| match router.resolve(url) {
                    Ok(name) => {
                        let _ = gallery.update(cx, |gallery, cx| {
                            gallery.chromeless = false;
                            gallery.open(name, cx);
                        });
                    }
                    Err(rejected) => eprintln!("deep link not opened: {rejected:?}"),
                });
                let mut gallery = Gallery {
                    open: None,
                    dark: false,
                    chromeless: start.is_some(),
                    _links: links,
                };
                if dark {
                    gallery.set_dark(true, cx);
                }
                if let Some(name) = start {
                    gallery.open(&name, cx);
                }
                gallery
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
