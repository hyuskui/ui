//! Apple Push Notification service and local notifications behind `crate::ui::push::Backend`.
//! Listen before the app runs, then install it once it does:
//!
//! ```ignore
//! let app = gpui_platform::application();
//! crate::ios::push::listen(&app);
//! app.run(|cx| {
//!     crate::ui::push::init(crate::ios::push::ApplePush::new(), cx);
//! });
//! ```
//!
//! UNUserNotificationCenter and the app delegate's token callbacks live in a small Swift file,
//! `HyuskuiPush.swift`, that your build.rs compiles with swiftc and links. GPUI's app delegate has
//! no remote notification callbacks, so the Swift file adds them to its class when you register.
//! Swift queues what happens as JSON and wakes GPUI's thread, which takes it; Swift never runs
//! Rust beyond the wake-up. See /docs/ios/push for the Swift file, the build.rs lines and the
//! `aps-environment` entitlement that remote push needs.
#![cfg(target_os = "ios")]

use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::{CStr, CString, c_char},
    rc::Rc,
    sync::Mutex,
};

use futures::StreamExt;
use futures::channel::{
    mpsc::{UnboundedSender, unbounded},
    oneshot,
};
use gpui::{App, AsyncApp, Task};

use crate::ui::push::{
    self, Backend, Event, Local, Permission, PushError, Service, event_from_json, local_to_json, permission_from_str,
};

unsafe extern "C" {
    fn hyuskui_push_install();
    fn hyuskui_push_start(wake: extern "C" fn());
    fn hyuskui_push_take() -> *mut c_char;
    fn hyuskui_push_free(text: *mut c_char);
    fn hyuskui_push_permission(prompt: bool, provisional: bool) -> i32;
    fn hyuskui_push_register();
    fn hyuskui_push_schedule(json: *const c_char) -> i32;
    fn hyuskui_push_cancel(id: *const c_char);
    fn hyuskui_push_open_settings();
}

/// Becomes the notification center's delegate as soon as launch finishes, so the tap that launched
/// the app reaches `crate::ui::push::on_tap`. Call it before `run`.
pub fn listen(_app: &gpui::Application) {
    unsafe { hyuskui_push_install() }
}

/// Set while a backend is installed; Swift's wake-up sends on it.
static WAKE: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

extern "C" fn wake() {
    if let Some(sender) = WAKE.lock().unwrap().as_ref() {
        let _ = sender.unbounded_send(());
    }
}

#[derive(Default)]
struct Pending {
    permission: HashMap<i32, oneshot::Sender<Permission>>,
    scheduled: HashMap<i32, oneshot::Sender<Result<(), PushError>>>,
}

/// Delivers through APNs. Remote push needs the `aps-environment` entitlement and a provisioning
/// profile with push turned on; local notifications need neither.
#[derive(Clone, Default)]
pub struct ApplePush {
    pending: Rc<RefCell<Pending>>,
}

impl ApplePush {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Moves what Swift has queued to `crate::ui::push`, answering requests on the way.
fn take(pending: &Rc<RefCell<Pending>>) {
    let text = unsafe { hyuskui_push_take() };
    if text.is_null() {
        return;
    }
    let json = unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned();
    unsafe { hyuskui_push_free(text) };
    let Ok(serde_json::Value::Array(events)) = serde_json::from_str(&json) else {
        eprintln!("push: Swift sent events this app can't read");
        return;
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
                if let Some(event) = event_from_json(&value, Service::Apns) {
                    if let Event::RegisterFailed(error) = &event {
                        eprintln!("push: APNs registration failed: {error}");
                    }
                    push::receive(event);
                }
            }
        }
    }
}

impl ApplePush {
    fn ask(&self, prompt: bool, provisional: bool, cx: &mut App) -> Task<Permission> {
        let (sender, answer) = oneshot::channel();
        let request = unsafe { hyuskui_push_permission(prompt, provisional) };
        self.pending.borrow_mut().permission.insert(request, sender);
        cx.spawn(async move |_| answer.await.unwrap_or(Permission::NotDetermined))
    }
}

impl Backend for ApplePush {
    /// Takes over the notification center's delegate if `listen` didn't, and starts taking what
    /// Swift reports, including anything that arrived before.
    fn start(&self, cx: &mut App) {
        let (sender, mut wakes) = unbounded();
        *WAKE.lock().unwrap() = Some(sender);
        let pending = self.pending.clone();
        cx.spawn(async move |cx: &mut AsyncApp| {
            while wakes.next().await.is_some() {
                cx.update(|_| take(&pending));
            }
        })
        .detach();
        unsafe { hyuskui_push_start(wake) }
    }

    fn permission(&self, cx: &mut App) -> Task<Permission> {
        self.ask(false, false, cx)
    }

    fn request_permission(&self, provisional: bool, cx: &mut App) -> Task<Permission> {
        self.ask(true, provisional, cx)
    }

    fn register(&self, _cx: &mut App) {
        unsafe { hyuskui_push_register() }
    }

    fn schedule(&self, local: &Local, cx: &mut App) -> Task<Result<(), PushError>> {
        let json = CString::new(local_to_json(local, 1.0).replace('\0', "")).unwrap_or_default();
        let (sender, answer) = oneshot::channel();
        let request = unsafe { hyuskui_push_schedule(json.as_ptr()) };
        self.pending.borrow_mut().scheduled.insert(request, sender);
        cx.spawn(async move |_| {
            answer.await.unwrap_or_else(|_| Err(PushError::Failed("Scheduling was interrupted.".into())))
        })
    }

    fn cancel(&self, id: &str, _cx: &mut App) {
        let id = CString::new(id.replace('\0', "")).unwrap_or_default();
        unsafe { hyuskui_push_cancel(id.as_ptr()) }
    }

    fn open_settings(&self, _cx: &mut App) {
        unsafe { hyuskui_push_open_settings() }
    }

    fn service(&self) -> Service {
        Service::Apns
    }
}
