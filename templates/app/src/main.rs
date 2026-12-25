//! iOS: the app's executable. run-ios.sh puts it in a .app with ios/Info.plist.

#[cfg(target_os = "ios")]
fn main() {
    use gpui::{App, WindowOptions, prelude::*};
    use myapp::app;

    gpui_platform::application().run(|cx: &mut App| {
        app::init(cx);
        gpui_platform_ios::ios::set_status_bar_style(gpui_platform_ios::StatusBarContentStyle::Dark);
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(app::Home::new))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}

// Android runs src/lib.rs instead; this keeps `cargo build` working for every target.
#[cfg(not(target_os = "ios"))]
fn main() {}
