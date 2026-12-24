//! Firebase Cloud Messaging and local notifications behind `crate::ui::push::Backend`, so Android
//! notifications go through the same API as iOS. Install it once at startup:
//!
//! ```ignore
//! app.run(|cx| {
//!     crate::ui::push::init(crate::android::push::AndroidPush::new(), cx);
//! });
//! ```
//!
//! The Android work lives in Java: `dev.hyuskui.push.HyuskuiPush` (the permission, the channel,
//! AlarmManager and showing notifications), `HyuskuiPushReceiver` (alarms and reboots),
//! `HyuskuiPushActivity` (taps) and `HyuskuiFirebase` (FCM, the only file that needs Firebase).
//! Java queues what happens as JSON and wakes GPUI's thread, which takes it, so no Rust runs on a
//! Java thread beyond the wake-up. See /docs/android/push for the manifest, the Gradle lines and
//! how to add your google-services.json without committing it.
#![cfg(target_os = "android")]

use std::{cell::RefCell, collections::HashMap, ffi::c_void, rc::Rc, sync::Mutex};

use futures::StreamExt;
use futures::channel::{
    mpsc::{UnboundedSender, unbounded},
    oneshot,
};
use gpui::{App, AsyncApp, SharedString, Task};
use gpui_mobile::android::jni as host;
use jni::{JValue, NativeMethod};

use crate::ui::push::{
    self, Backend, Event, Local, Permission, PushError, Service, event_from_json, local_to_json, permission_from_str,
};

const CLASS: &str = "dev.hyuskui.push.HyuskuiPush";

/// Set while a backend is installed; HyuskuiPush.nativeWake sends on it.
static WAKE: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

#[derive(Default)]
struct Pending {
    next: i32,
    permission: HashMap<i32, oneshot::Sender<Permission>>,
    scheduled: HashMap<i32, oneshot::Sender<Result<(), PushError>>>,
}

impl Pending {
    fn request(&mut self) -> i32 {
        self.next += 1;
        self.next
    }
}

/// Delivers through FCM. Notifications show on one channel, "Notifications" unless you name it.
#[derive(Clone)]
pub struct AndroidPush {
    channel: (SharedString, SharedString),
    pending: Rc<RefCell<Pending>>,
}

impl Default for AndroidPush {
    fn default() -> Self {
        Self {
            channel: ("hyuskui.push".into(), "Notifications".into()),
            pending: Rc::default(),
        }
    }
}

impl AndroidPush {
    pub fn new() -> Self {
        Self::default()
    }

    /// The notification channel: its id, and the name users see in Settings. Use the same id for
    /// FCM's `default_notification_channel_id` in the manifest.
    pub fn channel(mut self, id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        self.channel = (id.into(), name.into());
        self
    }

    fn ask(&self, prompt: bool, cx: &mut App) -> Task<Permission> {
        let (sender, answer) = oneshot::channel();
        let request = self.pending.borrow_mut().request();
        self.pending.borrow_mut().permission.insert(request, sender);
        let called = call(
            jni::jni_str!("permission"),
            &jni::jni_sig!("(Landroid/app/Activity;IZ)V"),
            &[Arg::Int(request), Arg::Bool(prompt)],
        );
        if called.is_err() {
            self.pending.borrow_mut().permission.remove(&request);
            return Task::ready(Permission::Denied);
        }
        cx.spawn(async move |_| answer.await.unwrap_or(Permission::NotDetermined))
    }
}

impl Backend for AndroidPush {
    /// Creates the channel and starts taking what Java reports, including the tap that launched
    /// the app.
    fn start(&self, cx: &mut App) {
        let (sender, mut wakes) = unbounded();
        *WAKE.lock().unwrap() = Some(sender);
        if let Err(e) = bind() {
            log::error!("Push notifications aren't in this build. Add the dev.hyuskui.push Java files: {e}");
            return;
        }
        let pending = self.pending.clone();
        cx.spawn(async move |cx: &mut AsyncApp| {
            while wakes.next().await.is_some() {
                cx.update(|_| take(&pending));
            }
        })
        .detach();
        let (id, name) = self.channel.clone();
        let started = call(
            jni::jni_str!("start"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)V"),
            &[Arg::Str(&id), Arg::Str(&name)],
        );
        if let Err(e) = started {
            log::error!("Push notifications couldn't start: {e}");
        }
    }

    fn permission(&self, cx: &mut App) -> Task<Permission> {
        self.ask(false, cx)
    }

    /// Android has no quiet trial like iOS's provisional permission, so this always asks.
    fn request_permission(&self, _provisional: bool, cx: &mut App) -> Task<Permission> {
        self.ask(true, cx)
    }

    fn register(&self, _cx: &mut App) {
        let called = call(
            jni::jni_str!("register"),
            &jni::jni_sig!("(Landroid/app/Activity;)V"),
            &[],
        );
        if let Err(e) = called {
            push::receive(Event::RegisterFailed(PushError::Unavailable(
                format!("Push isn't in this build: {e}").into(),
            )));
        }
    }

    fn schedule(&self, local: &Local, cx: &mut App) -> Task<Result<(), PushError>> {
        let (sender, answer) = oneshot::channel();
        let request = self.pending.borrow_mut().request();
        self.pending.borrow_mut().scheduled.insert(request, sender);
        let json = local_to_json(local, 0.0);
        let called = call(
            jni::jni_str!("schedule"),
            &jni::jni_sig!("(Landroid/app/Activity;ILjava/lang/String;)V"),
            &[Arg::Int(request), Arg::Str(&json)],
        );
        if let Err(e) = called {
            self.pending.borrow_mut().scheduled.remove(&request);
            return Task::ready(Err(PushError::Unavailable(
                format!("Push isn't in this build: {e}").into(),
            )));
        }
        cx.spawn(async move |_| {
            answer
                .await
                .unwrap_or_else(|_| Err(PushError::Failed("Scheduling was interrupted.".into())))
        })
    }

    fn cancel(&self, id: &str, _cx: &mut App) {
        let called = call(
            jni::jni_str!("cancel"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)V"),
            &[Arg::Str(id)],
        );
        if let Err(e) = called {
            log::error!("Couldn't cancel notification {id}: {e}");
        }
    }

    fn open_settings(&self, _cx: &mut App) {
        let called = call(
            jni::jni_str!("openSettings"),
            &jni::jni_sig!("(Landroid/app/Activity;)V"),
            &[],
        );
        if let Err(e) = called {
            log::error!("Couldn't open notification settings: {e}");
        }
    }

    fn service(&self) -> Service {
        Service::Fcm
    }
}

/// An argument after the Activity, which every HyuskuiPush method takes first.
enum Arg<'s> {
    Int(i32),
    Bool(bool),
    Str(&'s str),
}

/// Calls a static `void` method of HyuskuiPush.
fn call(name: &jni::strings::JNIStr, signature: &jni::signature::MethodSignature, args: &[Arg]) -> Result<(), String> {
    host::with_env(|env| {
        let activity = host::activity(env)?;
        let class = host::find_app_class(env, CLASS)?;
        let strings = args
            .iter()
            .map(|arg| match arg {
                Arg::Str(s) => env.new_string(s).map(Some),
                _ => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut values = vec![JValue::Object(&activity)];
        for (arg, string) in args.iter().zip(&strings) {
            values.push(match (arg, string) {
                (Arg::Int(i), _) => JValue::Int(*i),
                (Arg::Bool(b), _) => JValue::Bool(*b),
                (Arg::Str(_), Some(s)) => JValue::Object(s),
                (Arg::Str(_), None) => unreachable!("every string argument was made above"),
            });
        }
        env.call_static_method(&class, name, signature, &values)
            .map(|_| ())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
    })
}

/// Lets Java call nativeWake. RegisterNatives works however the app's library was loaded.
fn bind() -> Result<(), String> {
    host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        // Safety: native_wake has the C ABI of a static `void nativeWake()`.
        let methods = [unsafe {
            NativeMethod::from_raw_parts(
                jni::jni_str!("nativeWake"),
                jni::jni_str!("()V"),
                native_wake as *mut c_void,
            )
        }];
        unsafe { env.register_native_methods(&class, &methods) }.map_err(|e| {
            env.exception_clear();
            e.to_string()
        })
    })
}

/// Called by Java on any thread, so it only wakes GPUI's task.
extern "system" fn native_wake(_env: *mut c_void, _class: *mut c_void) {
    if let Some(sender) = WAKE.lock().unwrap().as_ref() {
        let _ = sender.unbounded_send(());
    }
}

/// Moves what Java has queued to `crate::ui::push`, answering requests on the way.
fn take(pending: &Rc<RefCell<Pending>>) {
    let json = host::with_env(|env| {
        let class = host::find_app_class(env, CLASS)?;
        let value = env
            .call_static_method(
                &class,
                jni::jni_str!("take"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )
            .and_then(|v| v.l())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })?;
        Ok((!value.is_null()).then(|| host::get_string(env, &value)))
    });
    let json = match json {
        Ok(Some(json)) => json,
        Ok(None) => return,
        Err(e) => return log::error!("Push: {e}"),
    };
    let Ok(serde_json::Value::Array(events)) = serde_json::from_str(&json) else {
        return log::error!("Push: Java sent events this app can't read");
    };
    for value in events {
        let request = value.get("request").and_then(|v| v.as_i64()).unwrap_or_default() as i32;
        match value.get("type").and_then(|v| v.as_str()) {
            Some("permission") => {
                let status = value.get("status").and_then(|v| v.as_str()).unwrap_or_default();
                if let Some(answer) = pending.borrow_mut().permission.remove(&request) {
                    let _ = answer.send(permission_from_str(status));
                }
            }
            Some("scheduled") => {
                let result = match value.get("error").and_then(|v| v.as_str()) {
                    Some(error) => Err(PushError::Failed(error.to_string().into())),
                    None => Ok(()),
                };
                if let Some(answer) = pending.borrow_mut().scheduled.remove(&request) {
                    let _ = answer.send(result);
                }
            }
            _ => {
                if let Some(event) = event_from_json(&value, Service::Fcm) {
                    push::receive(event);
                }
            }
        }
    }
}
