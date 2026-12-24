//! Push Notifications
//!
//! A page says what notifications are for before iOS asks. Then send a test notification, go Home
//! or lock the screen, and tap the banner to come back; the one with a link opens the Deep Links
//! demo through the router. Register for remote push to see the APNs token your server sends to.
//! In the browser, a demo backend stands in for APNs.
//! @order 21

use std::time::Duration;

use gpui::{div, prelude::*, px, ClipboardItem, Context, Entity, FontWeight, SharedString, Subscription, Window};

use crate::icons::{icon, BELL, CLOCK, COPY, INBOX, LINK, SEND, SETTINGS};
use crate::ios::button::{Button, ButtonSize, ButtonStyle};
use crate::ios::kit::{safe_area, system, text};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::nav_stack::{NavPage, NavStack};
use crate::theme::ActiveTheme;
use crate::ui::push::{self, Local, Notification, Permission, Token, When};

/// How long the test notification waits: long enough to go Home first.
const DELAY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct PushDemo {
    page: Option<Entity<NotificationsPage>>,
    stack: Option<Entity<NavStack>>,
    _observe: Option<Subscription>,
}

impl Render for PushDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.page.is_none() {
            let page = cx.new(NotificationsPage::new);
            // The explainer gives way to the list once iOS has answered.
            self._observe = Some(cx.observe(&page, |_, _, cx| cx.notify()));
            self.page = Some(page);
        }
        let page = self.page.clone().unwrap();
        let explain = {
            let state = page.read(cx);
            state.permission == Some(Permission::NotDetermined) && !state.not_now
        };
        if explain {
            return explainer(&page, window, cx).into_any_element();
        }
        let stack = self
            .stack
            .get_or_insert_with(|| {
                cx.new(|_| NavStack::new(NavPage::new("Notifications", page.clone()).large_title(true).grouped(true)))
            })
            .clone();
        div().size_full().child(stack).into_any_element()
    }
}

/// Before iOS's one-time prompt: what notifications bring, and a way to say not yet.
fn explainer(page: &Entity<NotificationsPage>, window: &mut Window, cx: &mut Context<PushDemo>) -> impl IntoElement {
    let theme = cx.theme().clone();
    let insets = safe_area(window, cx);
    let asking = page.read(cx).asking;
    let (allow, later) = (page.clone(), page.clone());
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(theme.background)
        .text_color(theme.foreground)
        .pt(insets.top)
        .pb(insets.bottom + px(16.0))
        .px(px(32.0))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(12.0))
                .child(
                    div()
                        .size(px(76.0))
                        .rounded(px(18.0))
                        .bg(system::red())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(BELL).size(px(40.0)).text_color(gpui::white())),
                )
                .child(div().h(px(8.0)))
                .child(
                    div()
                        .text_size(px(28.0))
                        .font_weight(FontWeight::BOLD)
                        .text_center()
                        .child("Know When It Matters"),
                )
                .child(
                    div()
                        .text_size(px(text::BODY))
                        .line_height(px(22.0))
                        .text_center()
                        .text_color(theme.muted_foreground)
                        .child("Get a notification when an order ships or someone replies. Change it anytime in Settings."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    Button::new("push-allow", if asking { "Waiting…" } else { "Turn On Notifications" })
                        .size(ButtonSize::Large)
                        .full_width(true)
                        .disabled(asking)
                        .on_click(move |_, _, cx| allow.update(cx, |page, cx| page.ask(cx))),
                )
                .child(
                    Button::new("push-later", "Not Now")
                        .style(ButtonStyle::Plain)
                        .size(ButtonSize::Large)
                        .full_width(true)
                        .on_click(move |_, _, cx| {
                            later.update(cx, |page, cx| {
                                page.not_now = true;
                                cx.notify();
                            })
                        }),
                ),
        )
}

/// What arrived while the app was open, or was opened from a banner.
#[derive(Clone)]
struct Entry {
    notification: Notification,
    opened: bool,
    /// Its tap started the app.
    launched: bool,
}

struct NotificationsPage {
    /// None until iOS has said.
    permission: Option<Permission>,
    asking: bool,
    not_now: bool,
    token: Option<Token>,
    registering: bool,
    /// Why there is no token, or that the test is on its way.
    token_note: Option<SharedString>,
    sent_note: Option<SharedString>,
    copied: bool,
    inbox: Vec<Entry>,
    _subscriptions: Vec<Subscription>,
}

impl NotificationsPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let this = cx.entity().downgrade();
        let (received, tapped, tokens) = (this.clone(), this.clone(), this.clone());
        let subscriptions = vec![
            push::on_notification(cx, move |notification, cx| {
                let entry = Entry { notification: notification.clone(), opened: false, launched: false };
                let _ = received.update(cx, |page, cx| page.add(entry, cx));
            }),
            push::on_tap(cx, move |notification, cx| {
                let entry = Entry { notification: notification.clone(), opened: true, launched: false };
                let _ = tapped.update(cx, |page, cx| page.add(entry, cx));
            }),
            push::on_token(cx, move |token, cx| {
                let token = token.clone();
                let _ = tokens.update(cx, |page, cx| {
                    page.token = Some(token);
                    cx.notify();
                });
            }),
        ];
        let check = push::permission(cx);
        cx.spawn(async move |this, cx| {
            let permission = check.await;
            let _ = this.update(cx, |page, cx| {
                page.permission = Some(permission);
                cx.notify();
            });
        })
        .detach();
        // A tap that launched the app went to the deep link router before this page opened.
        let inbox = push::initial_notification(cx)
            .map(|notification| Entry { notification, opened: true, launched: true })
            .into_iter()
            .collect();
        Self {
            permission: None,
            asking: false,
            not_now: false,
            token: push::token(cx),
            registering: false,
            token_note: None,
            sent_note: None,
            copied: false,
            inbox,
            _subscriptions: subscriptions,
        }
    }

    fn add(&mut self, entry: Entry, cx: &mut Context<Self>) {
        // A banner tapped after it arrived in the foreground is the same notification.
        self.inbox.retain(|e| !(entry.opened && e.notification.id == entry.notification.id));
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
            let _ = this.update(cx, |page, cx| {
                page.permission = Some(permission);
                page.asking = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn send(&mut self, link: bool, cx: &mut Context<Self>) {
        let local = if link {
            Local::new("Your order shipped", "Tap to see where it is.", When::After(DELAY))
                .data("url", "hyuskui://demo/ios/deep_links")
        } else {
            Local::new("Test notification", "Sent from this device, with no server.", When::After(DELAY))
        };
        self.sent_note = Some("Arriving in 5 seconds. Go Home or lock the screen to see the banner.".into());
        cx.notify();
        let scheduled = push::schedule(local, cx);
        cx.spawn(async move |this, cx| {
            if let Err(error) = scheduled.await {
                let _ = this.update(cx, |page, cx| {
                    page.sent_note = Some(format!("Not sent: {error}").into());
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
            let _ = this.update(cx, |page, cx| {
                page.registering = false;
                match result {
                    Ok(token) => page.token = Some(token),
                    Err(error) => page.token_note = Some(format!("Not registered: {error}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for NotificationsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let allowed = self.permission.is_some_and(Permission::allowed);
        let mut list = List::new();

        let permission = match self.permission {
            Some(Permission::Denied) => Some(
                ListSection::new().footer("Turn on Allow Notifications in Settings to get banners.").row(
                    ListRow::new("settings", "Open Settings")
                        .icon(SETTINGS, system::gray())
                        .chevron(true)
                        .on_click(|_, _, cx| push::open_settings(cx)),
                ),
            ),
            Some(Permission::NotDetermined) => {
                let this = this.clone();
                Some(
                    ListSection::new().footer("iOS asks once. You can change it later in Settings.").row(
                        ListRow::new("allow", "Turn On Notifications")
                            .icon(BELL, system::red())
                            .tinted(true)
                            .on_click(move |_, _, cx| this.update(cx, |page, cx| page.ask(cx))),
                    ),
                )
            }
            _ => None,
        };
        if let Some(section) = permission {
            list = list.section(section);
        }

        if allowed {
            let (plain, link) = (this.clone(), this.clone());
            list = list.section(
                ListSection::new()
                    .footer(self.sent_note.clone().unwrap_or_else(|| {
                        "A local notification, scheduled on this device. Tap the banner to come back.".into()
                    }))
                    .row(
                        ListRow::new("send", "Send Test Notification")
                            .icon(CLOCK, system::red())
                            .on_click(move |_, _, cx| plain.update(cx, |page, cx| page.send(false, cx))),
                    )
                    .row(
                        ListRow::new("send-link", "Send One That Opens a Link")
                            .subtitle("hyuskui://demo/ios/deep_links")
                            .icon(LINK, system::blue())
                            .on_click(move |_, _, cx| link.update(cx, |page, cx| page.send(true, cx))),
                    ),
            );
        }

        let token = match &self.token {
            Some(token) => {
                let (value, copied) = (token.value.clone(), self.copied);
                let this = this.clone();
                ListSection::new()
                    .footer("Send this to your server. It pushes to the device with your own APNs key.")
                    .row(
                        ListRow::new("token", format!("{} Token", token.service.name()))
                            .subtitle(value.clone())
                            .icon(SEND, system::green())
                            .trailing(
                                Button::new("copy", if copied { "Copied" } else { "Copy" })
                                    .style(ButtonStyle::Gray)
                                    .size(ButtonSize::Small)
                                    .icon(COPY)
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                                        this.update(cx, |page, cx| {
                                            page.copied = true;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
            }
            None => {
                let this = this.clone();
                let note = self.token_note.clone().unwrap_or_else(|| {
                    "Gets the device token your server sends to. Remote push needs an iPhone and the aps-environment entitlement."
                        .into()
                });
                ListSection::new().footer(note).row(
                    ListRow::new("register", if self.registering { "Registering…" } else { "Register for Remote Push" })
                        .icon(SEND, system::green())
                        .on_click(move |_, _, cx| this.update(cx, |page, cx| page.register(cx))),
                )
            }
        };
        list = list.section(token);

        let mut inbox = ListSection::new().footer("What arrives while the app is open, and what you open, shows here.");
        if self.inbox.is_empty() {
            inbox = inbox.row(ListRow::new("empty", "No Notifications Yet").icon(INBOX, system::gray()));
        }
        for (ix, entry) in self.inbox.iter().enumerate() {
            let n = &entry.notification;
            let title = if n.title.is_empty() { SharedString::from("Notification") } else { n.title.clone() };
            let mut row = ListRow::new(("entry", ix), title)
                .icon(if n.url().is_some() { LINK } else { BELL }, if entry.opened { system::blue() } else { system::red() })
                .value(match (entry.opened, n.remote) {
                    (true, _) if entry.launched => "Launched App",
                    (true, _) => "Opened",
                    (false, true) => "Pushed",
                    (false, false) => "Arrived",
                });
            if !n.body.is_empty() {
                row = row.subtitle(n.body.clone());
            }
            inbox = inbox.row(row);
        }
        list.section(inbox)
    }
}
