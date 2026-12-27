//! Android's NFC for `crate::ui::nfc`, and the "Ready to scan" sheet: Android has no scanning sheet
//! of its own, so the app shows one while a read or write runs. Install the backend once at startup:
//!
//! ```ignore
//! crate::ui::nfc::init(crate::android::nfc::NfcAdapter, cx);
//! ```
//!
//! then show [`ScanSheet`] while you wait for a tag:
//!
//! ```ignore
//! ScanSheet::new("scan", self.scanning) // true from the call until its task finishes
//! ```
//!
//! A small Java class, `dev.hyuskui.nfc.HyuskuiNfc`, turns on NfcAdapter's reader mode while a read
//! or write runs, does the tag I/O on Android's binder thread and wakes GPUI with the result, so
//! nothing polls. The manifest needs `android.permission.NFC`. To open your app when a tag is
//! tapped, write `Message::app_link(url, package_name().as_deref())` and give
//! `HyuskuiLinkActivity` (see `android::deep_links`) two intent filters for the link: VIEW (Android
//! 16 and later) and `NDEF_DISCOVERED` (before). From Android 17 the system first shows a
//! notification the person taps to open the link. See /docs/components/nfc for the Java file and the manifest lines.
//!
//! Off Android only [`ScanSheet`] does anything, so a screen that uses it still builds everywhere.

use std::rc::Rc;

use gpui::{App, ElementId, Window, div, prelude::*, px};

use crate::android::bottom_sheet::BottomSheet;
use crate::android::kit::{TypeScale, colors, text, text_button};
use crate::icons::icon;

#[cfg(target_os = "android")]
pub use backend::NfcAdapter;

/// Lucide's `nfc`, `smartphone-nfc` and `circle-check-big`, with strokes thin enough to draw large.
pub const NFC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d="M6 8.32a7.43 7.43 0 0 1 0 7.36"/><path d="M9.46 6.21a11.76 11.76 0 0 1 0 11.58"/><path d="M12.91 4.1a15.91 15.91 0 0 1 .01 15.8"/><path d="M16.37 2a20.16 20.16 0 0 1 0 20"/></svg>"#;
pub const PHONE_NFC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="12" x="2" y="6" rx="1"/><path d="M13 8.32a7.43 7.43 0 0 1 0 7.36"/><path d="M16.46 6.21a11.76 11.76 0 0 1 0 11.58"/><path d="M19.91 4.1a15.91 15.91 0 0 1 .01 15.8"/></svg>"#;
pub const TAG_WRITTEN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d="M21.801 10A10 10 0 1 1 17 3.335"/><path d="m9 11 3 3L22 4"/></svg>"#;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The modal bottom sheet shown while a read or write waits for a tag. Cancel, Back, a drag down or
/// a tap outside calls `on_cancel`, which by default is `crate::ui::nfc::cancel`: the running task
/// then fails with `Cancelled`, where the parent sets `open` to false as for any other result.
#[derive(IntoElement)]
pub struct ScanSheet {
    id: ElementId,
    open: bool,
    on_cancel: Option<Handler>,
}

impl ScanSheet {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            on_cancel: None,
        }
    }

    /// Replaces the default, `crate::ui::nfc::cancel`.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ScanSheet {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(cx);
        let cancel: Handler = self
            .on_cancel
            .unwrap_or_else(|| Rc::new(|_, cx| crate::ui::nfc::cancel(cx)));
        let button = cancel.clone();
        BottomSheet::new(self.id, self.open)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(px(16.0))
                    .pt(px(20.0))
                    .pb(px(12.0))
                    .child(icon(PHONE_NFC).size(px(56.0)).text_color(c.on_surface))
                    .child(
                        div()
                            .mt(px(20.0))
                            .type_scale(text::HEADLINE_SMALL)
                            .text_center()
                            .text_color(c.on_surface)
                            .child("Ready to scan"),
                    )
                    .child(
                        div()
                            .mt(px(12.0))
                            .type_scale(text::BODY_MEDIUM)
                            .text_center()
                            .text_color(c.on_surface_variant)
                            .child("Hold the back of your phone near the tag."),
                    )
                    .child(div().mt(px(28.0)).child(text_button(
                        "nfc-cancel",
                        "Cancel",
                        c.primary,
                        move |window, cx| button(window, cx),
                    ))),
            )
            .on_dismiss(move |window, cx| cancel(window, cx))
    }
}

/// The running app's package, for `Message::app_link`'s app record. None off Android.
pub fn package_name() -> Option<String> {
    #[cfg(target_os = "android")]
    return backend::package_name();
    #[cfg(not(target_os = "android"))]
    None
}

/// Opens a web link from a tag in the browser, or the app Android verified for it. Only http and
/// https: anyone can write a tag, so no other scheme is followed. Does nothing off Android.
pub fn open_link(url: &str) {
    #[cfg(target_os = "android")]
    backend::open_link(url);
    #[cfg(not(target_os = "android"))]
    let _ = url;
}

#[cfg(target_os = "android")]
mod backend {
    use std::ffi::c_void;
    use std::sync::Mutex;

    use futures::StreamExt;
    use futures::channel::mpsc::{UnboundedSender, unbounded};
    use futures::channel::oneshot;
    use gpui::{App, AsyncApp, Global, Task};
    use gpui_mobile::android::jni as host;
    use jni::objects::{JByteArray, JObject, JValueOwned};
    use jni::strings::JNIStr;
    use jni::{JValue, NativeMethod, jni_sig, jni_str};

    use crate::ui::nfc::{Availability, Message, Nfc, NfcError, Tag, TagInfo};

    const CLASS: &str = "dev.hyuskui.nfc.HyuskuiNfc";

    /// HyuskuiNfc.nativeWake sends on it.
    static WAKE: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

    /// Reads and writes tags with `android.nfc.NfcAdapter`'s reader mode.
    #[derive(Clone, Copy, Default)]
    pub struct NfcAdapter;

    #[derive(Default)]
    struct Session {
        last_id: u64,
        pending: Option<Pending>,
        listening: bool,
    }

    impl Global for Session {}

    struct Pending {
        id: u64,
        /// The message being written; None while reading.
        written: Option<Message>,
        reply: oneshot::Sender<Result<Tag, NfcError>>,
    }

    impl Nfc for NfcAdapter {
        fn availability(&self, _: &mut App) -> Availability {
            let code = with_activity(|env, class, activity| {
                env.call_static_method(
                    class,
                    jni_str!("availability"),
                    jni_sig!("(Landroid/content/Context;)I"),
                    &[JValue::Object(activity)],
                )
                .and_then(|v| v.i())
                .map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })
            });
            match code {
                Ok(2) => Availability::Ready,
                Ok(1) => Availability::Off,
                Ok(_) => Availability::Unsupported,
                Err(e) => {
                    log::error!("NFC: {e}. Is HyuskuiNfc.java in the app?");
                    Availability::Unsupported
                }
            }
        }

        fn read(&self, cx: &mut App) -> Task<Result<Tag, NfcError>> {
            self.start(None, cx)
        }

        fn write(&self, message: Message, cx: &mut App) -> Task<Result<Tag, NfcError>> {
            self.start(Some(message), cx)
        }

        fn cancel(&self, cx: &mut App) {
            let Some(pending) = cx.default_global::<Session>().pending.take() else {
                return;
            };
            let _ = pending.reply.send(Err(NfcError::Cancelled));
            run(jni_str!("cancel"));
        }

        fn open_settings(&self, _: &mut App) {
            run(jni_str!("openSettings"));
        }
    }

    impl NfcAdapter {
        fn start(&self, written: Option<Message>, cx: &mut App) -> Task<Result<Tag, NfcError>> {
            // A second request cancels the first, whether or not this one can start.
            self.cancel(cx);
            match self.availability(cx) {
                Availability::Ready => {}
                Availability::Off => return Task::ready(Err(NfcError::Off)),
                Availability::Unsupported => return Task::ready(Err(NfcError::Unsupported)),
            }
            let bytes = match written.as_ref().map(Message::to_ndef).transpose() {
                Ok(bytes) => bytes,
                Err(e) => return Task::ready(Err(e)),
            };
            if let Err(e) = listen(cx) {
                return Task::ready(Err(NfcError::Failed(e.into())));
            }
            let session = cx.default_global::<Session>();
            session.last_id += 1;
            let id = session.last_id;
            let (reply, answer) = oneshot::channel();
            session.pending = Some(Pending { id, written, reply });
            let started = with_activity(|env, class, activity| {
                let message = match &bytes {
                    Some(bytes) => JObject::from(env.byte_array_from_slice(bytes).map_err(|e| e.to_string())?),
                    None => JObject::null(),
                };
                env.call_static_method(
                    class,
                    jni_str!("start"),
                    jni_sig!("(Landroid/app/Activity;J[B)V"),
                    &[
                        JValue::Object(activity),
                        JValue::Long(id as i64),
                        JValue::Object(&message),
                    ],
                )
                .map(drop)
                .map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })
            });
            if let Err(e) = started {
                cx.default_global::<Session>().pending = None;
                return Task::ready(Err(NfcError::Failed(e.into())));
            }
            cx.spawn(async move |_: &mut AsyncApp| answer.await.unwrap_or(Err(NfcError::Cancelled)))
        }
    }

    /// Binds nativeWake and takes results on GPUI's thread whenever Java calls it. Once per app.
    fn listen(cx: &mut App) -> Result<(), String> {
        if cx.default_global::<Session>().listening {
            return Ok(());
        }
        let (sender, mut wakes) = unbounded();
        *WAKE.lock().unwrap() = Some(sender);
        with_activity(|env, class, _| {
            // Safety: native_wake has the C ABI of a static `void nativeWake()`.
            let methods = [unsafe {
                NativeMethod::from_raw_parts(jni_str!("nativeWake"), jni_str!("()V"), native_wake as *mut c_void)
            }];
            unsafe { env.register_native_methods(class, &methods) }.map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
        })?;
        cx.default_global::<Session>().listening = true;
        cx.spawn(async move |cx: &mut AsyncApp| {
            while wakes.next().await.is_some() {
                cx.update(take);
            }
        })
        .detach();
        Ok(())
    }

    /// Called by Java on a binder thread or its main thread, so it only wakes GPUI's task.
    extern "system" fn native_wake(_env: *mut c_void, _class: *mut c_void) {
        if let Some(sender) = WAKE.lock().unwrap().as_ref() {
            let _ = sender.unbounded_send(());
        }
    }

    /// Answers the waiting request with the results Java holds. Results of cancelled requests are
    /// dropped.
    fn take(cx: &mut App) {
        loop {
            let result = with_activity(|env, class, _| {
                let value = env
                    .call_static_method(class, jni_str!("take"), jni_sig!("()[B"), &[])
                    .and_then(JValueOwned::l)
                    .map_err(|e| {
                        env.exception_clear();
                        e.to_string()
                    })?;
                if value.is_null() {
                    return Ok(None);
                }
                // Safety: take() returns a byte[].
                let array = unsafe { JByteArray::from_raw(env, value.into_raw()) };
                env.convert_byte_array(&array).map(Some).map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })
            });
            let bytes = match result {
                Ok(Some(bytes)) => bytes,
                Ok(None) => return,
                Err(e) => {
                    log::error!("NFC: {e}");
                    // The result is gone, so the request waiting for it would wait for ever.
                    if let Some(pending) = cx.default_global::<Session>().pending.take() {
                        let _ = pending.reply.send(Err(NfcError::Failed(e.into())));
                        run(jni_str!("cancel"));
                    }
                    return;
                }
            };
            let Some((header, data)) = bytes.split_first_chunk::<15>() else {
                continue;
            };
            let id = u64::from_be_bytes(header[..8].try_into().unwrap());
            let session = cx.default_global::<Session>();
            let Some(pending) = session.pending.take_if(|pending| pending.id == id) else {
                continue;
            };
            let _ = pending.reply.send(decode(header, data, pending.written));
        }
    }

    /// A result as HyuskuiNfc.java packs it: id, status, writable, capacity, kind, then data.
    fn decode(header: &[u8; 15], data: &[u8], written: Option<Message>) -> Result<Tag, NfcError> {
        let (status, writable, kind) = (header[8], header[9] != 0, header[14]);
        let capacity = usize::try_from(i32::from_be_bytes(header[10..14].try_into().unwrap())).ok();
        match status {
            0 => {
                let message = match written {
                    Some(message) => message,
                    // A blank tag.
                    None if data.is_empty() => Message::default(),
                    None => Message::from_ndef(data)?,
                };
                let kind = match kind {
                    1 => Some("NFC Forum Type 1"),
                    2 => Some("NFC Forum Type 2"),
                    3 => Some("NFC Forum Type 3"),
                    4 => Some("NFC Forum Type 4"),
                    5 => Some("MIFARE Classic"),
                    _ => None,
                };
                Ok(Tag {
                    message,
                    info: TagInfo {
                        kind: kind.map(Into::into),
                        capacity,
                        writable,
                    },
                })
            }
            1 => Err(NfcError::Lost),
            2 => Err(NfcError::NotNdef),
            3 => Err(NfcError::ReadOnly),
            4 => Err(NfcError::TooLarge {
                needed: written.map_or(Ok(0), |message| message.size())?,
                capacity: capacity.unwrap_or(0),
            }),
            5 => Err(NfcError::Invalid),
            _ => Err(NfcError::Failed(String::from_utf8_lossy(data).into_owned().into())),
        }
    }

    /// Runs `f` with the helper class and the activity, on the calling thread.
    fn with_activity<T>(
        f: impl FnOnce(&mut jni::Env, &jni::objects::JClass, &JObject) -> Result<T, String>,
    ) -> Result<T, String> {
        host::with_env(|env| {
            env.with_local_frame(8, |env| -> jni::errors::Result<Result<T, String>> {
                Ok((|| {
                    let class = host::find_app_class(env, CLASS)?;
                    let activity = host::activity(env)?;
                    f(env, &class, &activity)
                })())
            })
            .map_err(|e| e.to_string())?
        })
    }

    /// Calls a `void name(Activity)` of the helper.
    fn run(name: &JNIStr) {
        let result = with_activity(|env, class, activity| {
            env.call_static_method(
                class,
                name,
                jni_sig!("(Landroid/app/Activity;)V"),
                &[JValue::Object(activity)],
            )
            .map(drop)
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
        });
        if let Err(e) = result {
            log::error!("NFC: {e}");
        }
    }

    pub(super) fn open_link(url: &str) {
        let result = with_activity(|env, class, activity| {
            let url = env.new_string(url).map_err(|e| e.to_string())?;
            env.call_static_method(
                class,
                jni_str!("openLink"),
                jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)Z"),
                &[JValue::Object(activity), JValue::Object(&url)],
            )
            .and_then(|v| v.z())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
        });
        match result {
            Ok(true) => {}
            Ok(false) => log::info!("NFC: not a web link, left closed: {url}"),
            Err(e) => log::error!("NFC: {e}"),
        }
    }

    pub(super) fn package_name() -> Option<String> {
        with_activity(|env, _, activity| {
            let name = env
                .call_method(
                    activity,
                    jni_str!("getPackageName"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )
                .and_then(JValueOwned::l)
                .map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })?;
            Ok(host::get_string(env, &name))
        })
        .ok()
        .filter(|name| !name.is_empty())
    }
}
