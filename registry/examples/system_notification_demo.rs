use gpui::{div, prelude::*, px, Context, OperatingSystem, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::system_notification::{notify, on_notification_response, Delivery, Notification};
use crate::ui::toast::Toaster;

#[derive(Default)]
pub struct SystemNotificationDemo {
    listening: bool,
    status: Option<SharedString>,
}

impl Render for SystemNotificationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.listening {
            // In an app, register this once at startup.
            self.listening = true;
            // Windows shows notifications only for an app with an identity. Packaged apps have one.
            if cx.platform_info().os == OperatingSystem::Windows {
                cx.set_app_identity("com.hyuskui.previews", "hyuskui previews");
            }
            let view = cx.entity().downgrade();
            on_notification_response(cx, move |response, cx| {
                let status = match &response.action {
                    Some(action) => format!("Pressed \"{action}\" on {}", response.tag),
                    None => format!("Clicked {}", response.tag),
                };
                view.update(cx, |this, cx| {
                    this.status = Some(status.into());
                    cx.notify();
                })
                .ok();
            });
        }

        let theme = cx.theme();
        let status = self.status.clone().unwrap_or_else(|| "Nothing sent yet".into());

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(Button::new("notify", "Notify").variant(ButtonVariant::Outline).on_click(cx.listener(
                        |this, _, _, cx| {
                            let delivery = notify(
                                Notification::new("build", "Build finished").body("Finished in 12.4s"),
                                cx,
                            );
                            this.sent(delivery, cx);
                        },
                    )))
                    .child(
                        Button::new("notify-action", "Notify with action")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let delivery = notify(
                                    Notification::new("invite", "Ana invited you to Design Review")
                                        .body("Today at 3:00 PM")
                                        .action("accept", "Accept"),
                                    cx,
                                );
                                this.sent(delivery, cx);
                            })),
                    ),
            )
            .child(div().text_sm().text_color(theme.muted_foreground).child(status))
            // The fallback where the system can't take notifications, such as on the web.
            .child(Toaster::new())
    }
}

impl SystemNotificationDemo {
    fn sent(&mut self, delivery: Delivery, cx: &mut Context<Self>) {
        self.status = Some(
            match delivery {
                Delivery::System => "Sent to the system's notification center",
                Delivery::Toast => "Shown as a toast: no system notifications here",
            }
            .into(),
        );
        cx.notify();
    }
}
