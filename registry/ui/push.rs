//! Push notifications: one API over Apple Push Notification service on iOS and Firebase Cloud
//! Messaging on Android, with no push service in between, plus local notifications that need no
//! server at all.
//!
//! Install the platform's backend once at startup with [`init`], as payments installs a store:
//!
//! ```ignore
//! let app = gpui_platform::application();
//! // iOS only, before run, so a tap that launches the app isn't missed:
//! crate::ios::push::listen(&app);
//! app.run(|cx| {
//!     crate::ui::push::init(crate::ios::push::ApplePush::new(), cx);
//!     // Android: crate::ui::push::init(crate::android::push::AndroidPush::new(), cx);
//!     crate::ui::push::open_links(cx).detach();
//! });
//! ```
//!
//! Ask with [`request_permission`], then [`register`] for the device token your server sends to
//! (an APNs token in hex, or an FCM registration token). [`on_token`] hears when it changes.
//! [`on_notification`] hears notifications that arrive while the app is open, which also show as
//! a banner; [`on_tap`] hears the notification the user opened, the one that launched the app
//! included. A notification whose data holds a `url` can open a screen through the deep link
//! router: [`open_links`] hands those links to `crate::ui::deep_links`.
//!
//! [`schedule`] shows a notification from the device itself, after a delay or at a time.
//!
//! Until a backend is installed every request is refused as unavailable. [`DemoPush`] answers like
//! a real one, for previews. See /docs/components/push for the server side: APNs with a .p8 key and
//! the FCM HTTP v1 API.

use std::{
    cell::{Cell, RefCell},
    collections::hash_map::RandomState,
    fmt,
    hash::BuildHasher,
    rc::Rc,
    time::{Duration, SystemTime},
};

use futures::channel::oneshot;
use gpui::{App, AsyncApp, Global, SharedString, Subscription, Task};

/// Whether the app may show notifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// Not asked yet, or Android will ask again: [`request_permission`] shows the system prompt.
    NotDetermined,
    Granted,
    /// iOS only: notifications go quietly to Notification Center until the user keeps them.
    Provisional,
    /// Turned off. Only the system Settings can turn them back on ([`open_settings`]).
    Denied,
}

impl Permission {
    /// Granted or provisional: notifications will be delivered.
    pub fn allowed(self) -> bool {
        matches!(self, Permission::Granted | Permission::Provisional)
    }
}

/// Which service a device token is for, and so how your server sends to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    /// Apple Push Notification service: the token is hex, sent to with HTTP/2 and a .p8 key.
    Apns,
    /// Firebase Cloud Messaging: a registration token, sent to with the HTTP v1 API.
    Fcm,
    /// [`DemoPush`]: no server can reach it.
    Demo,
}

impl Service {
    pub fn name(self) -> &'static str {
        match self {
            Service::Apns => "APNs",
            Service::Fcm => "FCM",
            Service::Demo => "Demo",
        }
    }
}

/// The address your server pushes to. It changes now and then (a restore, a reinstall, FCM
/// rotating it), so send it to your server on every [`on_token`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub service: Service,
    pub value: SharedString,
}

/// A notification that arrived or was tapped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notification {
    /// The local notification's id, or the platform's id for a remote one.
    pub id: SharedString,
    pub title: SharedString,
    pub body: SharedString,
    /// The payload's custom keys, every value as text: APNs keys beside `aps`, FCM `data`.
    pub data: Vec<(SharedString, SharedString)>,
    /// Sent by a server, rather than scheduled on the device.
    pub remote: bool,
    /// Arrived through a door any app can open, so it may not be a real notification: on Android,
    /// a tap on a notification FCM showed without `click_action`, which comes in through the
    /// launcher activity. Route it like any link, and don't act on more than a screen.
    pub unverified: bool,
}

impl Notification {
    /// The value of a custom key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.data.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_ref())
    }

    /// The link the notification opens, from its `url` key. Treat it as untrusted: route it
    /// through `crate::ui::deep_links::Router` as [`open_links`] does.
    pub fn url(&self) -> Option<&str> {
        self.get("url")
    }
}

/// When a local notification shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// This long from now. iOS needs at least a second.
    After(Duration),
    /// At this wall-clock time; a time already past shows it straight away.
    At(SystemTime),
}

/// A notification for the device to show by itself: see [`schedule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub id: SharedString,
    pub title: SharedString,
    pub body: SharedString,
    pub when: When,
    pub data: Vec<(SharedString, SharedString)>,
}

impl Local {
    /// A notification with a fresh id. Keep [`Local::id`] to [`cancel`] it.
    pub fn new(title: impl Into<SharedString>, body: impl Into<SharedString>, when: When) -> Self {
        Self { id: fresh_id(), title: title.into(), body: body.into(), when, data: Vec::new() }
    }

    /// Names it yourself. Scheduling another with the same id replaces it.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// A custom key, given back in [`Notification::data`]. A `url` opens a screen with
    /// [`open_links`].
    pub fn data(mut self, key: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.data.push((key.into(), value.into()));
        self
    }

    /// Seconds from now, at least `floor`: what the platforms schedule with.
    pub fn delay_secs(&self, floor: f64) -> f64 {
        let secs = match self.when {
            When::After(after) => after.as_secs_f64(),
            When::At(at) => at.duration_since(now()).map(|d| d.as_secs_f64()).unwrap_or(0.0),
        };
        secs.max(floor)
    }
}

fn fresh_id() -> SharedString {
    thread_local!(static NEXT: Cell<u64> = const { Cell::new(0) });
    let n = NEXT.with(|next| next.replace(next.get() + 1));
    // Random per launch, so an id from an earlier launch is never handed out again.
    let seed = RandomState::new().hash_one(n);
    format!("local-{seed:016x}").into()
}

/// The wall clock. The web has none in std, so there it's the epoch and [`When::At`] means now.
fn now() -> SystemTime {
    #[cfg(target_family = "wasm")]
    return SystemTime::UNIX_EPOCH;
    #[cfg(not(target_family = "wasm"))]
    SystemTime::now()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushError {
    /// Push can't work in this build or on this device: no backend, no Firebase config, no
    /// `aps-environment` entitlement, no Google Play services.
    Unavailable(SharedString),
    /// The request went wrong, such as no network while registering.
    Failed(SharedString),
}

impl fmt::Display for PushError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PushError::Unavailable(message) | PushError::Failed(message) => f.write_str(message),
        }
    }
}

/// What a backend reports through [`receive`], on GPUI's thread.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A device token, after [`Backend::register`] or whenever the service changes it.
    Token(Token),
    /// [`Backend::register`] couldn't get a token.
    RegisterFailed(PushError),
    /// A notification arrived while the app was in the foreground.
    Received(Notification),
    /// The user opened a notification. `launched` when that tap started the app.
    Tapped { notification: Notification, launched: bool },
}

/// A way to deliver notifications: APNs, FCM or the demo. Methods run on GPUI's thread.
pub trait Backend: 'static {
    /// Called once by [`init`]: start hearing from the platform, and report what arrived before.
    fn start(&self, _cx: &mut App) {}

    /// What the user has allowed, without asking.
    fn permission(&self, cx: &mut App) -> Task<Permission>;

    /// Shows the system prompt if the user hasn't answered yet, then says what they allowed.
    /// `provisional` asks iOS for quiet delivery without a prompt.
    fn request_permission(&self, provisional: bool, cx: &mut App) -> Task<Permission>;

    /// Starts fetching the device token; it arrives as [`Event::Token`] or
    /// [`Event::RegisterFailed`].
    fn register(&self, cx: &mut App);

    /// Schedules `local`, replacing one with the same id.
    fn schedule(&self, local: &Local, cx: &mut App) -> Task<Result<(), PushError>>;

    /// Cancels a scheduled notification, and takes it out of Notification Center if it showed.
    fn cancel(&self, id: &str, cx: &mut App);

    /// The app's notification settings, where a denied permission can be turned back on.
    fn open_settings(&self, _cx: &mut App) {}

    /// The service the device token is for.
    fn service(&self) -> Service;
}

type Handler<T> = Rc<RefCell<dyn FnMut(&T, &mut App)>>;

struct Handlers<T> {
    next: Cell<usize>,
    list: RefCell<Vec<(usize, Handler<T>)>>,
}

impl<T> Default for Handlers<T> {
    fn default() -> Self {
        Self { next: Cell::new(0), list: RefCell::default() }
    }
}

impl<T: 'static> Handlers<T> {
    fn add(self: &Rc<Self>, handler: impl FnMut(&T, &mut App) + 'static) -> Subscription {
        let id = self.next.get();
        self.next.set(id + 1);
        self.list.borrow_mut().push((id, Rc::new(RefCell::new(handler))));
        let weak = Rc::downgrade(self);
        Subscription::new(move || {
            if let Some(handlers) = weak.upgrade() {
                handlers.list.borrow_mut().retain(|(other, _)| *other != id);
            }
        })
    }

    fn is_empty(&self) -> bool {
        self.list.borrow().is_empty()
    }

    fn call(&self, value: &T, cx: &mut App) {
        // A handler may subscribe or unsubscribe others, so call a snapshot.
        let list: Vec<Handler<T>> = self.list.borrow().iter().map(|(_, h)| h.clone()).collect();
        for handler in list {
            (handler.borrow_mut())(value, cx);
        }
    }
}

struct Push {
    backend: Rc<dyn Backend>,
    token: Option<Token>,
    tokens: Rc<Handlers<Token>>,
    received: Rc<Handlers<Notification>>,
    taps: Rc<Handlers<Notification>>,
    /// Taps waiting for the first [`on_tap`].
    waiting: Vec<Notification>,
    initial: Option<Notification>,
    /// [`register`] calls waiting for the next token or failure.
    registering: Vec<oneshot::Sender<Result<Token, PushError>>>,
}

impl Global for Push {}

/// Events that arrived and the app to deliver them to: backends may report from a platform
/// callback with no `App` at hand.
#[derive(Default)]
struct Inbox {
    queue: RefCell<Vec<Event>>,
    app: RefCell<Option<AsyncApp>>,
    scheduled: Cell<bool>,
}

thread_local! {
    static INBOX: Inbox = Inbox::default();
}

/// Installs the backend notifications come through, such as `ApplePush` or `AndroidPush`.
/// Subscriptions made before carry over.
pub fn init(backend: impl Backend, cx: &mut App) {
    ensure(cx);
    let backend: Rc<dyn Backend> = Rc::new(backend);
    cx.global_mut::<Push>().backend = backend.clone();
    backend.start(cx);
}

fn ensure(cx: &mut App) {
    if cx.has_global::<Push>() {
        return;
    }
    cx.set_global(Push {
        backend: Rc::new(NoPush),
        token: None,
        tokens: Rc::default(),
        received: Rc::default(),
        taps: Rc::default(),
        waiting: Vec::new(),
        initial: None,
        registering: Vec::new(),
    });
    let app = cx.to_async();
    INBOX.with(|inbox| *inbox.app.borrow_mut() = Some(app.clone()));
    schedule_delivery(&app);
}

fn backend(cx: &mut App) -> Rc<dyn Backend> {
    ensure(cx);
    cx.global::<Push>().backend.clone()
}

/// Hands an event to the subscribers, on GPUI's thread at its next turn. Backends call this;
/// apps don't need to.
pub fn receive(event: Event) {
    INBOX.with(|inbox| {
        inbox.queue.borrow_mut().push(event);
        let app = inbox.app.borrow().clone();
        if let Some(app) = app {
            schedule_delivery(&app);
        }
    });
}

fn schedule_delivery(app: &AsyncApp) {
    if INBOX.with(|inbox| inbox.scheduled.replace(true)) {
        return;
    }
    let (executor, app) = (app.foreground_executor().clone(), app.clone());
    executor.spawn(async move { app.update(deliver) }).detach();
}

fn deliver(cx: &mut App) {
    INBOX.with(|inbox| inbox.scheduled.set(false));
    if !cx.has_global::<Push>() {
        return;
    }
    let events = INBOX.with(|inbox| std::mem::take(&mut *inbox.queue.borrow_mut()));
    for event in events {
        match event {
            Event::Token(token) => {
                let push = cx.global_mut::<Push>();
                push.token = Some(token.clone());
                for waiting in push.registering.drain(..) {
                    let _ = waiting.send(Ok(token.clone()));
                }
                let tokens = push.tokens.clone();
                tokens.call(&token, cx);
            }
            Event::RegisterFailed(error) => {
                for waiting in cx.global_mut::<Push>().registering.drain(..) {
                    let _ = waiting.send(Err(error.clone()));
                }
            }
            Event::Received(notification) => {
                let received = cx.global::<Push>().received.clone();
                received.call(&notification, cx);
            }
            Event::Tapped { notification, launched } => {
                let push = cx.global_mut::<Push>();
                if launched {
                    push.initial.get_or_insert_with(|| notification.clone());
                }
                push.waiting.push(notification);
            }
        }
    }
    deliver_taps(cx);
}

fn deliver_taps(cx: &mut App) {
    let push = cx.global_mut::<Push>();
    // Until something subscribes, taps wait: the one that launched the app comes before the
    // window that shows it.
    if push.taps.is_empty() || push.waiting.is_empty() {
        return;
    }
    let (taps, waiting) = (push.taps.clone(), std::mem::take(&mut push.waiting));
    for notification in waiting {
        taps.call(&notification, cx);
    }
}

/// What the user has allowed, without asking.
pub fn permission(cx: &mut App) -> Task<Permission> {
    backend(cx).permission(cx)
}

/// Asks to show notifications: the system prompt the first time, then the answer the user gave.
/// Ask when the user does something notifications help with, after saying why.
pub fn request_permission(cx: &mut App) -> Task<Permission> {
    backend(cx).request_permission(false, cx)
}

/// iOS: delivers quietly to Notification Center without asking first, so the user can try them.
/// Elsewhere it asks as [`request_permission`] does.
pub fn request_provisional(cx: &mut App) -> Task<Permission> {
    backend(cx).request_permission(true, cx)
}

/// The device token to send to your server. Resolves with the next token, or why there is none.
/// The token also goes to every [`on_token`] subscriber, now and each time it changes.
pub fn register(cx: &mut App) -> Task<Result<Token, PushError>> {
    let backend = backend(cx);
    let (sender, answer) = oneshot::channel();
    cx.global_mut::<Push>().registering.push(sender);
    backend.register(cx);
    cx.spawn(async move |_| {
        answer.await.unwrap_or_else(|_| Err(PushError::Failed("Registering was interrupted.".into())))
    })
}

/// The last device token, if [`register`] has delivered one.
pub fn token(cx: &App) -> Option<Token> {
    cx.try_global::<Push>().and_then(|push| push.token.clone())
}

/// The service device tokens are for: APNs, FCM or the demo.
pub fn service(cx: &mut App) -> Service {
    backend(cx).service()
}

/// Calls `handler` with every new device token. Send it to your server each time.
pub fn on_token(cx: &mut App, handler: impl FnMut(&Token, &mut App) + 'static) -> Subscription {
    ensure(cx);
    cx.global::<Push>().tokens.clone().add(handler)
}

/// Calls `handler` with each notification that arrives while the app is in the foreground. It
/// shows as a banner too, as the user would see it with the app closed.
pub fn on_notification(cx: &mut App, handler: impl FnMut(&Notification, &mut App) + 'static) -> Subscription {
    ensure(cx);
    cx.global::<Push>().received.clone().add(handler)
}

/// Calls `handler` with each notification the user opens, from the background or a cold launch.
/// Taps wait for the first subscriber, so the one that launched the app arrives once there is one.
pub fn on_tap(cx: &mut App, handler: impl FnMut(&Notification, &mut App) + 'static) -> Subscription {
    ensure(cx);
    let subscription = cx.global::<Push>().taps.clone().add(handler);
    if !cx.global::<Push>().waiting.is_empty() {
        let app = cx.to_async();
        cx.foreground_executor().spawn(async move { app.update(deliver_taps) }).detach();
    }
    subscription
}

/// The notification whose tap launched the app, once it has been delivered. It also reaches
/// [`on_tap`]; use this only to know how the app started.
pub fn initial_notification(cx: &App) -> Option<Notification> {
    cx.try_global::<Push>().and_then(|push| push.initial.clone())
}

/// Opens the `url` of each tapped notification with `crate::ui::deep_links::open`, so your
/// deep link [`Router`](crate::ui::deep_links::Router) decides what it shows, as for any link.
pub fn open_links(cx: &mut App) -> Subscription {
    on_tap(cx, |notification, cx| {
        if let Some(url) = notification.url() {
            crate::ui::deep_links::open(url, cx);
        }
    })
}

/// Shows `local` from the device itself, with no server: after a delay or at a time. Resolves
/// once it is scheduled, with the id to [`cancel`] it by. Needs permission like any notification.
pub fn schedule(local: Local, cx: &mut App) -> Task<Result<SharedString, PushError>> {
    let task = backend(cx).schedule(&local, cx);
    cx.spawn(async move |_| task.await.map(|()| local.id))
}

/// Cancels a scheduled notification, or takes a shown one out of Notification Center.
pub fn cancel(id: &str, cx: &mut App) {
    backend(cx).cancel(id, cx);
}

/// Opens the app's notification settings, for a user who turned notifications off.
pub fn open_settings(cx: &mut App) {
    backend(cx).open_settings(cx);
}

/// What [`init`] replaces: it refuses everything.
struct NoPush;

impl Backend for NoPush {
    fn permission(&self, _: &mut App) -> Task<Permission> {
        Task::ready(Permission::Denied)
    }

    fn request_permission(&self, _: bool, _: &mut App) -> Task<Permission> {
        Task::ready(Permission::Denied)
    }

    fn register(&self, _: &mut App) {
        receive(Event::RegisterFailed(PushError::Unavailable("No push backend is set up in this app.".into())));
    }

    fn schedule(&self, _: &Local, _: &mut App) -> Task<Result<(), PushError>> {
        Task::ready(Err(PushError::Unavailable("No push backend is set up in this app.".into())))
    }

    fn cancel(&self, _: &str, _: &mut App) {}

    fn service(&self) -> Service {
        Service::Demo
    }
}

/// Scheduled notifications by id; dropping the task cancels one.
type Scheduled = Vec<(SharedString, Task<()>)>;

/// Answers like a real backend, for previews and screens built before push is set up: the prompt
/// is granted after a moment, the token is made up, and scheduled notifications arrive in the
/// foreground on time. Clones share their state.
#[derive(Clone, Default)]
pub struct DemoPush {
    permission: Rc<Cell<Option<Permission>>>,
    pending: Rc<RefCell<Scheduled>>,
}

impl DemoPush {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts with this answer already given, as after an earlier launch.
    pub fn with_permission(self, permission: Permission) -> Self {
        self.permission.set(Some(permission));
        self
    }
}

impl Backend for DemoPush {
    fn permission(&self, _: &mut App) -> Task<Permission> {
        Task::ready(self.permission.get().unwrap_or(Permission::NotDetermined))
    }

    fn request_permission(&self, provisional: bool, cx: &mut App) -> Task<Permission> {
        let permission = self.permission.clone();
        let timer = cx.background_executor().timer(Duration::from_millis(600));
        cx.foreground_executor().spawn(async move {
            timer.await;
            let answer = match permission.get() {
                Some(answer) if answer != Permission::NotDetermined => answer,
                _ if provisional => Permission::Provisional,
                _ => Permission::Granted,
            };
            permission.set(Some(answer));
            answer
        })
    }

    fn register(&self, cx: &mut App) {
        let timer = cx.background_executor().timer(Duration::from_millis(400));
        cx.foreground_executor()
            .spawn(async move {
                timer.await;
                let value = "8f2c0d4e91b7a3f6c5e0d2b1a4f7c9e3d6b0a5f8c2e1d4b7a0f3c6e9d2b5a8f1";
                receive(Event::Token(Token { service: Service::Demo, value: value.into() }));
            })
            .detach();
    }

    fn schedule(&self, local: &Local, cx: &mut App) -> Task<Result<(), PushError>> {
        if !self.permission.get().is_some_and(Permission::allowed) {
            return Task::ready(Err(PushError::Unavailable("Notifications aren't allowed.".into())));
        }
        let timer = cx.background_executor().timer(Duration::from_secs_f64(local.delay_secs(0.0)));
        let notification = Notification {
            id: local.id.clone(),
            title: local.title.clone(),
            body: local.body.clone(),
            data: local.data.clone(),
            remote: false,
            unverified: false,
        };
        let (pending, id) = (Rc::downgrade(&self.pending), local.id.clone());
        let task = cx.foreground_executor().spawn(async move {
            timer.await;
            if let Some(pending) = pending.upgrade() {
                pending.borrow_mut().retain(|(other, _)| *other != id);
            }
            receive(Event::Received(notification));
        });
        let mut pending = self.pending.borrow_mut();
        pending.retain(|(other, _)| *other != local.id);
        pending.push((local.id.clone(), task));
        Task::ready(Ok(()))
    }

    fn cancel(&self, id: &str, _: &mut App) {
        self.pending.borrow_mut().retain(|(other, _)| other != id);
    }

    fn service(&self) -> Service {
        Service::Demo
    }
}

/// Reads a notification from the JSON the iOS and Android bridges send:
/// `{"id", "title", "body", "data": {key: text}, "remote", "unverified"}`.
pub fn notification_from_json(value: &serde_json::Value) -> Notification {
    let text = |key: &str| SharedString::from(value.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string());
    let data = value
        .get("data")
        .and_then(|d| d.as_object())
        .map(|map| {
            map.iter()
                .map(|(key, value)| {
                    let value = match value {
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    (SharedString::from(key.clone()), SharedString::from(value))
                })
                .collect()
        })
        .unwrap_or_default();
    Notification {
        id: text("id"),
        title: text("title"),
        body: text("body"),
        data,
        remote: value.get("remote").and_then(|v| v.as_bool()).unwrap_or(false),
        unverified: value.get("unverified").and_then(|v| v.as_bool()).unwrap_or(false),
    }
}

/// Reads one bridge event, `{"type": ...}`; `None` for answers the backend handles itself.
pub fn event_from_json(value: &serde_json::Value, service: Service) -> Option<Event> {
    let text = |key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    match value.get("type")?.as_str()? {
        "token" => Some(Event::Token(Token { service, value: text("value").into() })),
        "register_failed" => Some(Event::RegisterFailed(if value.get("unavailable").and_then(|v| v.as_bool()) == Some(true) {
            PushError::Unavailable(text("error").into())
        } else {
            PushError::Failed(text("error").into())
        })),
        "received" => Some(Event::Received(notification_from_json(value.get("notification")?))),
        "tapped" => Some(Event::Tapped {
            notification: notification_from_json(value.get("notification")?),
            launched: value.get("launched").and_then(|v| v.as_bool()).unwrap_or(false),
        }),
        _ => None,
    }
}

/// The JSON the bridges schedule from: `{"id", "title", "body", "delay", "data": {key: text}}`.
pub fn local_to_json(local: &Local, floor: f64) -> String {
    let data: serde_json::Map<String, serde_json::Value> =
        local.data.iter().map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string()))).collect();
    serde_json::json!({
        "id": local.id.as_ref(),
        "title": local.title.as_ref(),
        "body": local.body.as_ref(),
        "delay": local.delay_secs(floor),
        "data": data,
    })
    .to_string()
}

/// Reads a permission the bridges report.
pub fn permission_from_str(status: &str) -> Permission {
    match status {
        "granted" => Permission::Granted,
        "provisional" => Permission::Provisional,
        "denied" => Permission::Denied,
        _ => Permission::NotDetermined,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bridge_events() {
        let tapped = serde_json::json!({
            "type": "tapped",
            "launched": true,
            "notification": {
                "id": "abc",
                "title": "Order shipped",
                "body": "Line one\nline two",
                "data": {"url": "hyuskui://product/2", "count": 3, "nested": {"a": 1}},
                "remote": true,
            },
        });
        let Some(Event::Tapped { notification, launched }) = event_from_json(&tapped, Service::Apns) else {
            panic!("not a tap");
        };
        assert!(launched);
        assert_eq!(notification.body, "Line one\nline two");
        assert_eq!(notification.url(), Some("hyuskui://product/2"));
        assert_eq!(notification.get("count"), Some("3"));
        assert_eq!(notification.get("nested"), Some(r#"{"a":1}"#));
        assert!(notification.remote);
        assert!(!notification.unverified);

        let launcher = serde_json::json!({"type": "tapped", "launched": true, "notification": {"id": "m1", "unverified": true}});
        let Some(Event::Tapped { notification, .. }) = event_from_json(&launcher, Service::Fcm) else {
            panic!("not a tap");
        };
        assert!(notification.unverified);

        let token = serde_json::json!({"type": "token", "value": "ab12"});
        assert_eq!(
            event_from_json(&token, Service::Fcm),
            Some(Event::Token(Token { service: Service::Fcm, value: "ab12".into() }))
        );
        let failed = serde_json::json!({"type": "register_failed", "error": "no entitlement", "unavailable": true});
        assert_eq!(
            event_from_json(&failed, Service::Apns),
            Some(Event::RegisterFailed(PushError::Unavailable("no entitlement".into())))
        );
        assert_eq!(event_from_json(&serde_json::json!({"type": "permission"}), Service::Apns), None);
    }

    #[test]
    fn schedules_with_a_floor_and_fresh_ids() {
        let local = Local::new("Hi", "There", When::After(Duration::from_millis(200))).data("url", "myapp://x");
        assert_eq!(local.delay_secs(1.0), 1.0);
        let past = Local::new("Hi", "There", When::At(SystemTime::UNIX_EPOCH));
        assert_eq!(past.delay_secs(0.0), 0.0);
        let json: serde_json::Value = serde_json::from_str(&local_to_json(&local, 1.0)).unwrap();
        assert_eq!(json["delay"], 1.0);
        assert_eq!(json["data"]["url"], "myapp://x");
        assert_ne!(Local::new("a", "b", When::After(Duration::ZERO)).id, local.id);
        assert_eq!(permission_from_str("provisional"), Permission::Provisional);
        assert!(!permission_from_str("whatever").allowed());
    }
}
