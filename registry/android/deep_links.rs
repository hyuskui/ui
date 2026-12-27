//! Android's deep links for `crate::ui::deep_links`: custom scheme links, verified App Links and
//! links on NFC tags tapped to the phone reach `on_open_url`, the one that launched the app
//! included. Start it once at startup:
//!
//! ```ignore
//! app.run(|cx| {
//!     crate::android::deep_links::listen(cx);
//!     crate::ui::deep_links::on_open_url(cx, |url, cx| { /* route it */ }).detach();
//! });
//! ```
//!
//! Links arrive at a small Java activity, `dev.hyuskui.links.HyuskuiLinkActivity`, which holds the
//! manifest's link intent filters, keeps the link and brings the app forward. Rust takes the links
//! through JNI on GPUI's thread when Java wakes it, so nothing polls and no Rust runs on a Java
//! thread beyond the wake-up. See /docs/android/deep-links for the manifest and assetlinks.json.
//!
//! For NFC tags with a web link, the same activity needs two filters for that link: a VIEW one (the
//! App Link filter, which Android 16 and later use for tags) and, in its own intent filter, an
//! `android.nfc.action.NDEF_DISCOVERED` one with the DEFAULT category, for older versions. See
//! `android::nfc` for writing such tags.
#![cfg(target_os = "android")]

use std::ffi::c_void;
use std::sync::Mutex;

use futures::channel::mpsc::{unbounded, UnboundedSender};
use futures::StreamExt;
use gpui::{App, AsyncApp};
use gpui_mobile::android::jni as host;
use jni::NativeMethod;

const CLASS: &str = "dev.hyuskui.links.HyuskuiLinkActivity";

/// Set while Rust listens; HyuskuiLinkActivity.nativeWake sends on it.
static WAKE: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

/// Hands the app's links to `crate::ui::deep_links::on_open_url`: the one that launched the app,
/// then each one opened while it runs. Call it once, in `run`.
pub fn listen(cx: &mut App) {
    let (sender, mut wakes) = unbounded();
    *WAKE.lock().unwrap() = Some(sender);
    if let Err(e) = bind() {
        log::error!("Deep links aren't in this build. Add HyuskuiLinkActivity: {e}");
        return;
    }
    // The launch link was kept before Rust started.
    take(cx);
    cx.spawn(async move |cx: &mut AsyncApp| {
        while wakes.next().await.is_some() {
            cx.update(take);
        }
    })
    .detach();
}

/// Lets Java call nativeWake. RegisterNatives works however the app's library was loaded.
fn bind() -> Result<(), String> {
    host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        // Safety: native_wake has the C ABI of a static `void nativeWake()`.
        let methods = [unsafe {
            NativeMethod::from_raw_parts(jni::jni_str!("nativeWake"), jni::jni_str!("()V"), native_wake as *mut c_void)
        }];
        unsafe { env.register_native_methods(&class, &methods) }.map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    })
}

/// Called by Java on its main thread, so it only wakes GPUI's task.
extern "system" fn native_wake(_env: *mut c_void, _class: *mut c_void) {
    if let Some(sender) = WAKE.lock().unwrap().as_ref() {
        let _ = sender.unbounded_send(());
    }
}

/// Moves the links Java holds to `crate::ui::deep_links`.
fn take(cx: &mut App) {
    let links = host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        let value = env
            .call_static_method(&class, jni::jni_str!("take"), jni::jni_sig!("()Ljava/lang/String;"), &[])
            .and_then(|v| v.l())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })?;
        Ok((!value.is_null()).then(|| host::get_string(env, &value)))
    });
    match links {
        Ok(Some(links)) => {
            for url in links.lines() {
                crate::ui::deep_links::open(url, cx);
            }
        }
        Ok(None) => {}
        Err(e) => log::error!("Deep links: {e}"),
    }
}
