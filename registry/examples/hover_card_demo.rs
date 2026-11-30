use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::hover_card::HoverCard;

pub fn hover_card_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    HoverCard::new("zed-card")
        .width(px(300.0))
        .trigger(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .underline()
                .cursor_pointer()
                .child("@zed-industries"),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(Avatar::new("ZI").size(px(40.0)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("@zed-industries"))
                        .child("The editor that GPUI was built for.")
                        .child(
                            div()
                                .pt_1()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("Joined March 2021"),
                        ),
                ),
        )
}
