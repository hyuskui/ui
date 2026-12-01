use gpui::{div, prelude::*, px, App, FontWeight, SharedString, Window};

use crate::icons::{icon, CHEVRONS_UP_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::collapsible::Collapsible;

#[derive(Default)]
pub struct OrderDetails {
    open: bool,
}

impl Render for OrderDetails {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .px_4()
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("Order #4189"))
            .child(
                Button::new("order-toggle", "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .icon_only()
                    .leading(icon(CHEVRONS_UP_DOWN).text_color(theme.foreground))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = !this.open;
                        cx.notify();
                    })),
            );
        let status = box_row(cx)
            .flex()
            .items_center()
            .justify_between()
            .child(div().text_color(theme.muted_foreground).child("Status"))
            .child(div().font_weight(FontWeight::MEDIUM).child("Shipped"));

        // shadcn's preview keeps the order at its top edge while it opens and closes.
        div().w(px(350.0)).min_h(px(208.0)).child(
            Collapsible::new("order", self.open)
                .child(header)
                .child(div().mt_2().child(status))
                .content(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .mt_2()
                        .child(detail("Shipping address", "100 Market St, San Francisco", cx))
                        .child(detail("Items", "2x Studio Headphones", cx)),
                ),
        )
    }
}

/// A bordered row: `rounded-md border px-4 py-2 text-sm`.
fn box_row(cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .px_4()
        .py_2()
        .rounded(theme.radius_md())
        .border_1()
        .border_color(theme.border)
        .text_sm()
        .line_height(px(20.0))
}

fn detail(label: &'static str, value: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    box_row(cx)
        .child(div().font_weight(FontWeight::MEDIUM).child(label))
        .child(div().text_color(muted).child(value.into()))
}
