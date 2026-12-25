// The app, shared by both platforms. `cargo hyuskui add` declares the components it copies here,
// so src/app.rs can use them on iOS and Android alike.
//
// On Android this library is also the .so (libmyapp.so) that android/'s HyuskuiActivity loads;
// gpui-mobile drives GPUI on it, since GPUI has no Android backend of its own yet. src/main.rs is
// the iOS entry point.
//
// src/dev.rs compiles this file into the hot reload build with include!, so it can't hold inner
// attributes (#![...]) or //! comments. Put those in the module that needs them.

pub mod app;

/// The iOS entry point: src/main.rs calls it, and so does src/dev.rs under hot reload.
#[cfg(target_os = "ios")]
pub fn launch() {
    use gpui::{App, WindowOptions, prelude::*};

    gpui_platform::application().run(|cx: &mut App| {
        app::init(cx);
        gpui_platform_ios::ios::set_status_bar_style(gpui_platform_ios::StatusBarContentStyle::Dark);
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(app::Home::new))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// The Android entry point and the calls HyuskuiActivity makes into Rust.
#[cfg(target_os = "android")]
mod host {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    use futures::StreamExt;
    use futures::channel::mpsc::{UnboundedSender, unbounded};
    use gpui::{App, Context, Window, WindowOptions, prelude::*};
    use gpui_mobile::android::jni;

    use crate::app;

    /// Called by android-activity on its own thread once the library loads. Returns when the
    /// activity is destroyed.
    #[unsafe(no_mangle)]
    fn android_main(activity: android_activity::AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default()
                .with_max_level(log::LevelFilter::Info)
                .with_tag("myapp"),
        );
        jni::install_panic_hook();
        jni::init_platform(&activity);
        let Some(platform) = jni::shared_platform() else {
            log::error!("gpui-mobile did not create a platform");
            return;
        };
        gpui::Application::with_platform(platform.into_rc()).run(|cx: &mut App| {
            app::init(cx);
            set_system_bars();
            cx.open_window(WindowOptions::default(), |window, cx| {
                count_next_present(window);
                cx.new(|cx: &mut Context<app::Home>| {
                    serve_redraws(window, cx);
                    app::Home::new(cx)
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    }

    /// Dark status and navigation bar icons, for the light background.
    fn set_system_bars() {
        let icons = gpui_mobile::StatusBarContentStyle::Dark;
        gpui_mobile::set_system_chrome_with_navigation_bar_style(
            &gpui_mobile::SystemChromeStyle {
                status_bar_style: icons,
                ..Default::default()
            },
            icons,
        );
    }

    // HyuskuiActivity keeps the splash screen up until GPUI's first frame is on screen, so launch
    // never shows a black window. These count the frames it waits for.

    /// Frames GPUI has presented since launch.
    static PRESENTS: AtomicU64 = AtomicU64::new(0);

    /// Wakes the task serve_redraws runs when Android asks for a redraw.
    static REDRAWS: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

    /// Counts the next frame GPUI presents. A next-frame callback runs before that frame draws, so
    /// it schedules a second one, which runs once the frame is presented.
    fn count_next_present(window: &Window) {
        window.on_next_frame(|window, _| {
            window.on_next_frame(|_, _| {
                PRESENTS.fetch_add(1, Ordering::Release);
            })
        });
    }

    /// Repaints the window whenever HyuskuiActivity passes on Android's request for a redraw.
    /// gpui-mobile ignores that request, and a frame presented behind the splash screen can be
    /// dropped: GPUI then sees nothing to repaint and the window stays black.
    fn serve_redraws<T: 'static>(window: &Window, cx: &mut Context<T>) {
        let (sender, mut requests) = unbounded();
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

    // The JNI names follow HyuskuiActivity's Java package, dev.hyuskui.app, which stays the same
    // whatever your applicationId is.

    /// HyuskuiActivity.nativePresents.
    #[unsafe(no_mangle)]
    extern "C" fn Java_dev_hyuskui_app_HyuskuiActivity_nativePresents(
        _env: *mut std::ffi::c_void,
        _class: *mut std::ffi::c_void,
    ) -> i64 {
        PRESENTS.load(Ordering::Acquire) as i64
    }

    /// HyuskuiActivity.nativeRequestRedraw: asks GPUI for a fresh frame and returns the present
    /// count to wait past.
    #[unsafe(no_mangle)]
    extern "C" fn Java_dev_hyuskui_app_HyuskuiActivity_nativeRequestRedraw(
        _env: *mut std::ffi::c_void,
        _class: *mut std::ffi::c_void,
    ) -> i64 {
        let presents = PRESENTS.load(Ordering::Acquire) as i64;
        if let Some(sender) = REDRAWS.lock().unwrap().as_ref() {
            let _ = sender.unbounded_send(());
        }
        presents
    }
}
