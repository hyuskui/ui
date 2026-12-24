//! Push Notifications
//!
//! A page says what notifications are for before Android asks. Then send a test notification, go
//! Home and tap it in the shade to come back; the one with a link opens the Deep Links demo
//! through the router. Register for remote push to see the FCM token your server sends to; without
//! your google-services.json in the build, it says FCM is off.
//! @order 17

use std::time::Duration;

use gpui::{ClipboardItem, Context, SharedString, Subscription, Window, div, prelude::*, px};

use crate::android::kit::{TypeScale, colors, symbols, text, text_button};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::top_app_bar::{TopAppBar, page_background};
use crate::icons::icon;
use crate::ui::push::{self, Local, Notification, Permission, Token, When};

const DELAY: Duration = Duration::from_secs(5);

#[derive(Clone)]
struct Entry {
    notification: Notification,
    opened: bool,
    launched: bool,
}

#[derive(Default)]
pub struct PushDemo {
    started: bool,
    permission: Option<Permission>,
    asking: bool,
    not_now: bool,
    token: Option<Token>,
    registering: bool,
    token_note: Option<SharedString>,
    sent_note: Option<SharedString>,
    copied: bool,
    inbox: Vec<Entry>,
    _subscriptions: Vec<Subscription>,
}

impl PushDemo {
    /// Subscribes once, on the first render: the build script makes the demo with `Default`.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.started = true;
        let this = cx.entity().downgrade();
        let (received, tapped, tokens) = (this.clone(), this.clone(), this.clone());
        self._subscriptions = vec![
            push::on_notification(cx, move |notification, cx| {
                let entry = Entry {
                    notification: notification.clone(),
                    opened: false,
                    launched: false,
                };
                let _ = received.update(cx, |demo, cx| demo.add(entry, cx));
            }),
            push::on_tap(cx, move |notification, cx| {
                let entry = Entry {
                    notification: notification.clone(),
                    opened: true,
                    launched: false,
                };
                let _ = tapped.update(cx, |demo, cx| demo.add(entry, cx));
            }),
            push::on_token(cx, move |token, cx| {
                let token = token.clone();
                let _ = tokens.update(cx, |demo, cx| {
                    demo.token = Some(token);
                    cx.notify();
                });
            }),
        ];
        let check = push::permission(cx);
        cx.spawn(async move |this, cx| {
            let permission = check.await;
            let _ = this.update(cx, |demo, cx| {
                demo.permission = Some(permission);
                cx.notify();
            });
        })
        .detach();
        // A tap that launched the app went to the deep link router before this page opened.
        self.inbox = push::initial_notification(cx)
            .map(|notification| Entry {
                notification,
                opened: true,
                launched: true,
            })
            .into_iter()
            .collect();
        self.token = push::token(cx);
    }

    fn add(&mut self, entry: Entry, cx: &mut Context<Self>) {
        // A notification tapped after it arrived in the foreground is the same one.
        self.inbox
            .retain(|e| !(entry.opened && e.notification.id == entry.notification.id));
        self.inbox.insert(0, entry);
        self.inbox.truncate(20);
        self.sent_note = None;
        cx.notify();
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        self.asking = true;
        cx.notify();
        let answer = push::request_permission(cx);
        cx.spawn(async move |this, cx| {
            let permission = answer.await;
            let _ = this.update(cx, |demo, cx| {
                demo.permission = Some(permission);
                demo.asking = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn send(&mut self, link: bool, cx: &mut Context<Self>) {
        let local = if link {
            Local::new("Your order shipped", "Tap to see where it is.", When::After(DELAY))
                .data("url", "hyuskui://demo/android/deep_links")
        } else {
            Local::new(
                "Test notification",
                "Sent from this device, with no server.",
                When::After(DELAY),
            )
        };
        self.sent_note = Some("Arriving in about 5 seconds. Go Home to see it in the shade.".into());
        cx.notify();
        let scheduled = push::schedule(local, cx);
        cx.spawn(async move |this, cx| {
            if let Err(error) = scheduled.await {
                let _ = this.update(cx, |demo, cx| {
                    demo.sent_note = Some(format!("Not sent: {error}").into());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn register(&mut self, cx: &mut Context<Self>) {
        self.registering = true;
        self.token_note = None;
        cx.notify();
        let registered = push::register(cx);
        cx.spawn(async move |this, cx| {
            let result = registered.await;
            let _ = this.update(cx, |demo, cx| {
                demo.registering = false;
                match result {
                    Ok(token) => demo.token = Some(token),
                    Err(error) => demo.token_note = Some(error.to_string().into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for PushDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.started {
            self.start(cx);
        }
        if self.permission == Some(Permission::NotDetermined) && !self.not_now {
            return explainer(self.asking, cx).into_any_element();
        }
        let this = cx.entity();
        let note = |text: SharedString, cx: &mut Context<Self>| {
            div()
                .px(px(32.0))
                .pb(px(8.0))
                .type_scale(text::BODY_SMALL)
                .text_color(colors(cx).on_surface_variant)
                .child(text)
        };
        let mut body = div().flex().flex_col();

        match self.permission {
            Some(Permission::Denied) => {
                body = body
                    .child(
                        List::new().group(
                            ListGroup::new().item(
                                ListItem::new("settings", "Notifications are off")
                                    .supporting("Turn them on in Settings")
                                    .icon(symbols::NOTIFICATIONS_OFF)
                                    .on_click(|_, cx| push::open_settings(cx)),
                            ),
                        ),
                    )
                    .child(note(
                        "Android asks only twice. After that, only Settings can turn them on.".into(),
                        cx,
                    ));
            }
            Some(Permission::NotDetermined) => {
                let this = this.clone();
                body = body.child(
                    List::new().group(
                        ListGroup::new().item(
                            ListItem::new("allow", "Turn on notifications")
                                .icon(symbols::NOTIFICATIONS)
                                .on_click(move |_, cx| this.update(cx, |demo, cx| demo.ask(cx))),
                        ),
                    ),
                );
            }
            _ => {}
        }

        if self.permission.is_some_and(Permission::allowed) {
            let (plain, link) = (this.clone(), this.clone());
            body = body
                .child(
                    List::new().group(
                        ListGroup::new()
                            .item(
                                ListItem::new("send", "Send test notification")
                                    .supporting("A local notification, scheduled on this device")
                                    .icon(symbols::SCHEDULE)
                                    .on_click(move |_, cx| plain.update(cx, |demo, cx| demo.send(false, cx))),
                            )
                            .item(
                                ListItem::new("send-link", "Send one that opens a link")
                                    .supporting("hyuskui://demo/android/deep_links")
                                    .icon(symbols::LINK)
                                    .on_click(move |_, cx| link.update(cx, |demo, cx| demo.send(true, cx))),
                            ),
                    ),
                )
                .when_some(self.sent_note.clone(), |this, sent| this.child(note(sent, cx)));
        }

        let token = match &self.token {
            Some(token) => {
                let (value, copied) = (token.value.clone(), self.copied);
                let this = this.clone();
                ListItem::new("token", format!("{} token", token.service.name()))
                    .supporting(value.clone())
                    .icon(symbols::SEND)
                    .trailing_text(if copied { "Copied" } else { "Copy" })
                    .on_click(move |_, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                        this.update(cx, |demo, cx| {
                            demo.copied = true;
                            cx.notify();
                        });
                    })
            }
            None => {
                let this = this.clone();
                ListItem::new(
                    "register",
                    if self.registering {
                        "Registering…"
                    } else {
                        "Register for remote push"
                    },
                )
                .supporting("Gets the token your server sends to")
                .icon(symbols::SEND)
                .on_click(move |_, cx| this.update(cx, |demo, cx| demo.register(cx)))
            }
        };
        body = body.child(List::new().group(ListGroup::new().item(token))).when_some(
            self.token_note.clone().or_else(|| {
                self.token
                    .is_some()
                    .then(|| "Send this to your server. It pushes with your own Firebase service account.".into())
            }),
            |this, text| this.child(note(text, cx)),
        );

        let mut inbox = ListGroup::new();
        if self.inbox.is_empty() {
            inbox = inbox.item(
                ListItem::new("empty", "No notifications yet")
                    .supporting("They show here as they arrive")
                    .icon(symbols::INBOX),
            );
        }
        for (ix, entry) in self.inbox.iter().enumerate() {
            let n = &entry.notification;
            let title = if n.title.is_empty() {
                SharedString::from("Notification")
            } else {
                n.title.clone()
            };
            let status = match (entry.opened, n.remote) {
                (true, _) if entry.launched => "Launched app",
                (true, _) => "Opened",
                (false, true) => "Pushed",
                (false, false) => "Arrived",
            };
            inbox = inbox.item(
                ListItem::new(("entry", ix), title)
                    .supporting(n.body.clone())
                    .icon(if n.url().is_some() {
                        symbols::LINK
                    } else {
                        symbols::NOTIFICATIONS
                    })
                    .trailing_text(status),
            );
        }
        body = body.child(List::new().group(inbox));

        div()
            .size_full()
            .bg(page_background(cx))
            .child(TopAppBar::new("push", "Notifications").large(true).child(body))
            .into_any_element()
    }
}

/// Before Android's one-time prompt: what notifications bring, and a way to say not yet.
fn explainer(asking: bool, cx: &mut Context<PushDemo>) -> impl IntoElement {
    let c = colors(cx);
    let (allow, later) = (cx.entity(), cx.entity());
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(page_background(cx))
        .text_color(c.on_surface)
        .px(px(24.0))
        .pb(px(24.0))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(16.0))
                .child(
                    div()
                        .size(px(72.0))
                        .rounded_full()
                        .bg(c.primary_container)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            icon(symbols::NOTIFICATIONS)
                                .size(px(36.0))
                                .text_color(c.on_primary_container),
                        ),
                )
                .child(
                    div()
                        .type_scale(text::HEADLINE_SMALL)
                        .text_center()
                        .child("Know when it matters"),
                )
                .child(
                    div()
                        .type_scale(text::BODY_LARGE)
                        .text_center()
                        .text_color(c.on_surface_variant)
                        .child(
                            "Get a notification when an order ships or someone replies. Change it anytime in Settings.",
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(text_button("push-later", "Not now", c.primary, move |_, cx| {
                    later.update(cx, |demo, cx| {
                        demo.not_now = true;
                        cx.notify();
                    })
                }))
                .child(
                    div()
                        .id("push-allow")
                        .my(px(4.0))
                        .h(px(40.0))
                        .px(px(24.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .bg(if asking { c.on_surface.opacity(0.12) } else { c.primary })
                        .type_scale(text::LABEL_LARGE)
                        .text_color(if asking {
                            c.on_surface.opacity(0.38)
                        } else {
                            c.on_primary
                        })
                        .cursor_pointer()
                        .child("Turn on")
                        .when(!asking, |this| {
                            this.on_click(move |_, _, cx| allow.update(cx, |demo, cx| demo.ask(cx)))
                        }),
                ),
        )
}
