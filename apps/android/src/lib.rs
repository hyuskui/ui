// hyuskui on Android: a gallery of every registry demo, run through gpui-mobile, since GPUI has no
// Android backend of its own yet. The Android set (registry/android) comes first and fills the
// screen; the iOS and the desktop and web sets follow.
//
// Plain comments, not `//!`: src/dev.rs includes this file, and an included file can't have inner
// doc comments.

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

use std::borrow::Cow;

use gpui::{
    AnyElement, AnyView, App, Context, FocusHandle, KeyDownEvent, Render, Subscription, Window, WindowOptions, div,
    prelude::*, px,
};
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
    /// Holds keyboard focus so Back from a demo returns to the list. Sheets and dialogs take focus
    /// while open and hand it back here.
    focus: FocusHandle,
    _links: Subscription,
}

/// The gallery's links: `hyuskui://demo/android/paywall` and
/// `https://ui.hyuskui.com/demo/android/paywall` open that demo. Only names in DEMOS get through.
fn links() -> Router<&'static str> {
    let known = |name: String| DEMOS.iter().copied().find(|demo| *demo == name);
    Router::new()
        .scheme("hyuskui")
        .domain("ui.hyuskui.com")
        .route("/demo/:set/:name", move |p| {
            known(format!("{}/{}", p.get("set")?, p.get("name")?))
        })
        // What the NFC demo writes on a tag: tapping it opens the demo.
        .route("/nfc/:id", move |_| known("android/nfc".to_string()))
        .route("/demo/:name", move |p| known(p.get("name")?.to_string()))
}

impl Gallery {
    fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        cx.set_global(if dark { Theme::dark() } else { Theme::light() });
        set_system_bars(dark);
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
            .id("gallery-root")
            .track_focus(&self.focus)
            // Back (Escape) from a demo goes back to the list; from the list it leaves the app.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && this.open.is_some() && !this.chromeless {
                    cx.stop_propagation();
                    this.close(cx);
                    // The demo may have held focus; the next one's Back must still arrive here.
                    window.focus(&this.focus, cx);
                }
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family("Geist")
            .text_size(px(14.));

        // The phone sets fill the screen edge to edge and handle the safe areas themselves.
        if let Some((name, view)) = &self.open
            && (name.starts_with("android/") || name.starts_with("ios/"))
        {
            return root
                .child(view.clone())
                .when(!self.chromeless, |this| {
                    this.child(
                        div()
                            .id("gallery")
                            .occlude()
                            .absolute()
                            .left(px(12.))
                            // Above a navigation bar and the snackbar that sits on it.
                            .bottom(safe.bottom + px(144.))
                            .px_3()
                            .py_1p5()
                            .rounded_full()
                            .bg(theme.foreground.opacity(0.75))
                            .text_color(theme.background)
                            .text_size(px(13.))
                            .child("‹ Gallery")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close(cx);
                                window.focus(&this.focus, cx);
                            })),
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
                for (label, prefix) in [
                    ("Android", Some("android/")),
                    ("iOS", Some("ios/")),
                    ("Desktop & Web", None),
                ] {
                    list = list.child(
                        div()
                            .px_4()
                            .pt_6()
                            .pb_2()
                            .text_size(px(20.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.foreground)
                            .child(label),
                    );
                    for (ix, name) in DEMOS.iter().enumerate().filter(|(_, name)| match prefix {
                        Some(prefix) => name.starts_with(prefix),
                        None => !name.starts_with("android/") && !name.starts_with("ios/"),
                    }) {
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

/// Light status and navigation bar icons on the dark theme, dark ones on the light theme.
fn set_system_bars(dark: bool) {
    #[cfg(target_os = "android")]
    {
        let icons = if dark {
            gpui_mobile::StatusBarContentStyle::Light
        } else {
            gpui_mobile::StatusBarContentStyle::Dark
        };
        gpui_mobile::set_system_chrome_with_navigation_bar_style(
            &gpui_mobile::SystemChromeStyle {
                status_bar_style: icons,
                ..Default::default()
            },
            icons,
        );
    }
    #[cfg(not(target_os = "android"))]
    let _ = dark;
}

fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Geist-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/GeistMono-Regular.ttf")),
        // The Android set draws in Roboto, as Android does.
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Roboto-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../../previews/assets/fonts/Roboto-Medium.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("failed to load fonts: {error:#}");
    }
}

fn open_gallery(cx: &mut App, start: Option<String>, dark: bool) {
    load_fonts(cx);
    cx.set_global(Theme::light());
    // The gallery sells through the demo store. `adb shell setprop debug.hyuskui.store play` sends
    // the paywall to Google Play Billing instead, as a real app would.
    #[cfg(target_os = "android")]
    if property("debug.hyuskui.store").as_deref() == Some("play") {
        ui::payments::init(android::play_billing::PlayStore::new(), cx);
    } else {
        ui::payments::init(ui::payments::DemoStore::new(), cx);
    }
    #[cfg(not(target_os = "android"))]
    ui::payments::init(ui::payments::DemoStore::new(), cx);
    // Secrets go to the real Android Keystore, as in an app.
    #[cfg(target_os = "android")]
    ui::secure_storage::init(android::keystore::Keystore::new(), cx);
    #[cfg(not(target_os = "android"))]
    ui::secure_storage::init(
        ui::secure_storage::DemoVault::with(ui::secure_storage::Biometry::Fingerprint),
        cx,
    );
    // Haptics, the share sheet and the review prompt, as a real app installs them.
    #[cfg(target_os = "android")]
    {
        ui::haptics::init(android::haptics::Vibrator, cx);
        ui::share::init(android::share::Sharesheet, cx);
        ui::review::init(android::review::PlayReview, cx);
        ui::nfc::init(android::nfc::NfcAdapter, cx);
    }
    set_system_bars(false);
    // hyuskui:// links and App Links, at launch and while running.
    #[cfg(target_os = "android")]
    android::deep_links::listen(cx);
    // Notifications through FCM and the system's NotificationManager. A tapped notification with a
    // `url`, such as hyuskui://demo/android/push, opens it like any deep link.
    #[cfg(target_os = "android")]
    ui::push::init(android::push::AndroidPush::new(), cx);
    #[cfg(not(target_os = "android"))]
    ui::push::init(ui::push::DemoPush::new(), cx);
    ui::push::open_links(cx).detach();
    cx.open_window(WindowOptions::default(), move |window, cx| {
        count_next_present(window);
        cx.new(|cx: &mut Context<Gallery>| {
            #[cfg(target_os = "android")]
            serve_redraws(window, cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            // A link opens its demo, cold or warm; anything else is left alone.
            let router = links();
            let gallery = cx.entity().downgrade();
            let (handle, root_focus) = (window.window_handle(), focus.clone());
            let links = ui::deep_links::on_open_url(cx, move |url, cx: &mut App| match router.resolve(url) {
                Ok(name) => {
                    let _ = gallery.update(cx, |gallery, cx| {
                        gallery.chromeless = false;
                        gallery.open(name, cx);
                    });
                    // The demo it replaced may have held focus; Back must still reach the gallery.
                    let _ = handle.update(cx, |_, window, cx| window.focus(&root_focus, cx));
                }
                Err(rejected) => log::info!("deep link not opened: {rejected:?}"),
            });
            let mut gallery = Gallery {
                open: None,
                dark: false,
                chromeless: start.is_some(),
                focus,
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
}

/// How many frames GPUI has presented since launch, as far as GalleryActivity needs to know: it holds
/// the splash screen until the first, and lets Android show a redrawn window only once a frame
/// presents after its request.
#[cfg(target_os = "android")]
static PRESENTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Counts the next frame GPUI presents. A next-frame callback runs before that frame draws, so it
/// schedules a second one, which runs once the frame is presented.
fn count_next_present(window: &Window) {
    window.on_next_frame(|window, _| {
        window.on_next_frame(|_, _| {
            #[cfg(target_os = "android")]
            PRESENTS.fetch_add(1, std::sync::atomic::Ordering::Release);
        })
    });
}

/// Wakes the task serve_redraws runs when Android asks for a redraw.
#[cfg(target_os = "android")]
static REDRAWS: std::sync::Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = std::sync::Mutex::new(None);

/// Repaints the window whenever GalleryActivity passes on Android's request for a redraw.
/// gpui-mobile ignores that request, and a frame presented before the window is shown, behind the
/// splash screen, can be dropped: GPUI then sees nothing to repaint and the window stays black.
#[cfg(target_os = "android")]
fn serve_redraws<T: 'static>(window: &Window, cx: &mut Context<T>) {
    use futures::StreamExt;
    let (sender, mut requests) = futures::channel::mpsc::unbounded();
    *REDRAWS.lock().unwrap() = Some(sender);
    cx.spawn_in(window, async move |_, cx| {
        while requests.next().await.is_some() {
            let _ = cx.update(|window, _| {
                window.refresh();
                count_next_present(window);
            });
        }
    })
    .detach();
}

/// GalleryActivity.nativePresents.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "C" fn Java_com_hyuskui_gallery_GalleryActivity_nativePresents(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) -> i64 {
    PRESENTS.load(std::sync::atomic::Ordering::Acquire) as i64
}

/// GalleryActivity.nativeRequestRedraw: asks GPUI for a fresh frame and returns the present count
/// to wait past.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "C" fn Java_com_hyuskui_gallery_GalleryActivity_nativeRequestRedraw(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) -> i64 {
    let presents = PRESENTS.load(std::sync::atomic::Ordering::Acquire) as i64;
    if let Some(sender) = REDRAWS.lock().unwrap().as_ref() {
        let _ = sender.unbounded_send(());
    }
    presents
}

/// Called by android-activity on its native thread once the library loads. Returns when the
/// activity is destroyed.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_mobile::android::jni;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("hyuskui"),
    );
    jni::install_panic_hook();

    // run-emulator.sh can open one demo, light or dark, for screenshots.
    let (start, dark) = launch_extras(&app);
    jni::init_platform(&app);
    let Some(platform) = jni::shared_platform() else {
        log::error!("gpui-mobile did not create a platform");
        return;
    };
    gpui::Application::with_platform(platform.into_rc()).run(move |cx: &mut App| open_gallery(cx, start, dark));
}

/// A system property, as `adb shell setprop` sets it.
#[cfg(target_os = "android")]
fn property(name: &str) -> Option<String> {
    unsafe extern "C" {
        fn __system_property_get(name: *const std::ffi::c_char, value: *mut std::ffi::c_char) -> i32;
    }
    let name = std::ffi::CString::new(name).ok()?;
    // PROP_VALUE_MAX
    let mut value = [0 as std::ffi::c_char; 92];
    let len = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
    let value = unsafe { std::ffi::CStr::from_ptr(value.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    (len > 0 && !value.is_empty()).then_some(value)
}

/// The demo to open at launch and the theme, from the `debug.hyuskui.demo` and `debug.hyuskui.dark`
/// system properties that run-emulator.sh sets.
#[cfg(target_os = "android")]
fn launch_extras(_app: &android_activity::AndroidApp) -> (Option<String>, bool) {
    let dark = property("debug.hyuskui.dark").is_some_and(|value| matches!(value.as_str(), "1" | "true"));
    (property("debug.hyuskui.demo"), dark)
}
