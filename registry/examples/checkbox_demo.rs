use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::checkbox::Checkbox;

pub struct Settings {
    terms: bool,
    terms_described: bool,
    notifications: bool,
}

// The second box starts checked, so `Default` is written out instead of derived.
impl Default for Settings {
    fn default() -> Self {
        Self { terms: false, terms_described: true, notifications: false }
    }
}

impl Render for Settings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, primary) = (theme.border, theme.primary);
        let checked = self.notifications;

        // shadcn's choice card: a `FieldLabel` around the field draws a bordered card, tinted
        // with the primary color once its box is checked.
        let card = div()
            .w_full()
            .p(px(10.0))
            .rounded(theme.radius_lg())
            .border_1()
            .border_color(if checked { primary.opacity(0.3) } else { border })
            .when(checked, |this| this.bg(primary.opacity(0.05)))
            .child(
                Checkbox::new("notifications-card", checked)
                    .label("Enable notifications")
                    .description("You can enable or disable notifications at any time.")
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.notifications = *checked;
                        cx.notify();
                    })),
            );

        div()
            .w_full().max_w(px(384.0))
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(
                Checkbox::new("terms", self.terms)
                    .label("Accept terms and conditions")
                    .plain_label(true)
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.terms = *checked;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("terms-described", self.terms_described)
                    .label("Accept terms and conditions")
                    .description("By clicking this checkbox, you agree to the terms.")
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.terms_described = *checked;
                        cx.notify();
                    })),
            )
            .child(Checkbox::new("notifications", false).label("Enable notifications").disabled(true))
            .child(card)
    }
}
