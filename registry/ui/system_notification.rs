use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Global, OperatingSystem, PlatformTarget, SharedString, SystemNotification, SystemNotificationAction,
};

use crate::ui::toast::{toast, Toast};

/// A message for the operating system's notification center, built for [`notify`].
#[derive(Clone)]
pub struct Notification {
    tag: SharedString,
    title: SharedString,
    body: SharedString,
    actions: Vec<SystemNotificationAction>,
}

impl Notification {
    /// `tag` names the notification: posting another with the same tag replaces it, and a
    /// click comes back to [`on_notification_response`] carrying it.
    pub fn new(tag: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { tag: tag.into(), title: title.into(), body: SharedString::default(), actions: Vec::new() }
    }

    /// The text under the title.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = body.into();
        self
    }

    /// A button on the notification. `id` comes back in [`NotificationResponse::action`] when
    /// it's pressed. The toast fallback shows only the first one.
    pub fn action(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.actions.push(SystemNotificationAction { id: id.into(), label: label.into() });
        self
    }
}

/// Where [`notify`] sent the notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// The operating system's notification center.
    System,
    /// A [`Toast`] in the app's `Toaster`, because the system can't take it here.
    Toast,
}

/// A click on a system notification or one of its buttons. With the toast fallback, only the
/// button reports back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationResponse {
    /// The [`Notification::new`] tag.
    pub tag: SharedString,
    /// The pressed button's id, or `None` when the notification itself was clicked.
    pub action: Option<SharedString>,
}

type Handler = Rc<RefCell<Box<dyn FnMut(&NotificationResponse, &mut App)>>>;

#[derive(Default)]
struct Notifications {
    handler: Option<Handler>,
    listening: bool,
}

impl Global for Notifications {}

/// Whether [`notify`] reaches the operating system here:
///
/// - Windows and Linux desktop apps: yes. On Windows, call `cx.set_app_identity` first unless
///   the app is installed as a package.
/// - macOS: only when running from a `.app` bundle, since macOS won't deliver notifications
///   for a bare binary such as `cargo run`.
/// - The web and iOS: no.
pub fn system_notifications_available(cx: &App) -> bool {
    let platform = cx.platform_info();
    if platform.target != PlatformTarget::Native {
        return false;
    }
    match platform.os {
        // For a bare binary the "bundle" is just its folder, so look for a real `.app`.
        OperatingSystem::Mac => cx
            .app_path()
            .is_ok_and(|path| path.extension().is_some_and(|extension| extension == "app")),
        OperatingSystem::Windows | OperatingSystem::Linux | OperatingSystem::FreeBsd => true,
        _ => false,
    }
}

/// Posts `notification` to the operating system's notification center. Where that isn't
/// available (see [`system_notifications_available`]) it shows as a [`Toast`] instead, so
/// render a `Toaster` in the window. The returned [`Delivery`] says which it was.
///
/// On macOS the first notification asks the user for permission. If they decline, later
/// ones are dropped without an error.
pub fn notify(notification: Notification, cx: &mut App) -> Delivery {
    if system_notifications_available(cx) {
        cx.show_system_notification(SystemNotification {
            tag: notification.tag,
            title: notification.title,
            body: notification.body,
            actions: notification.actions,
        });
        return Delivery::System;
    }

    let mut fallback = Toast::new(notification.title);
    if !notification.body.is_empty() {
        fallback = fallback.description(notification.body);
    }
    if let Some(action) = notification.actions.into_iter().next() {
        let tag = notification.tag;
        fallback = fallback.action(action.label, move |_, _, cx| {
            respond(NotificationResponse { tag: tag.clone(), action: Some(action.id.clone()) }, cx);
        });
    }
    toast(fallback, cx);
    Delivery::Toast
}

/// Removes a delivered notification from the notification center, where the system allows it.
/// A toast fallback leaves on its own after five seconds.
pub fn dismiss_notification(tag: &str, cx: &mut App) {
    if system_notifications_available(cx) {
        cx.dismiss_system_notification(tag).detach();
    }
}

/// Runs `handler` when the user clicks a notification or one of its buttons. Register it at
/// startup: on macOS, clicking a notification can launch the app, and the click arrives as
/// soon as there's a handler. Registering again replaces the handler.
pub fn on_notification_response(
    cx: &mut App,
    handler: impl FnMut(&NotificationResponse, &mut App) + 'static,
) {
    let handler: Handler = Rc::new(RefCell::new(Box::new(handler)));
    let available = system_notifications_available(cx);
    let state = cx.default_global::<Notifications>();
    state.handler = Some(handler);
    if available && !state.listening {
        state.listening = true;
        cx.on_system_notification_response(|response, cx| {
            respond(NotificationResponse { tag: response.tag, action: response.action_id }, cx);
        });
    }
}

fn respond(response: NotificationResponse, cx: &mut App) {
    let handler = cx.try_global::<Notifications>().and_then(|state| state.handler.clone());
    if let Some(handler) = handler {
        (handler.borrow_mut())(&response, cx);
    }
}
