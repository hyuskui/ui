use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::marker::Marker;
use crate::ui::message::{Message, MessageAlign};
use crate::ui::spinner::Spinner;
use crate::icons::{COPY, REFRESH_CCW};

pub fn message_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let action = |id: &'static str, icon: &'static [u8]| {
        Button::new(id, "")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .icon_only()
            .leading(svg().data(icon).size(px(14.0)).text_color(muted))
    };

    div()
        .w(px(520.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Message::new()
                .align(MessageAlign::End)
                .avatar(Avatar::new("JL"))
                .child(
                    Bubble::new("question")
                        .child("Can you summarize what changed in the last release?"),
                ),
        )
        .child(
            Message::new()
                .avatar(Avatar::new("AI"))
                .header("Assistant")
                .footer(
                    div()
                        .flex()
                        .gap_1()
                        .child(action("copy", COPY))
                        .child(action("retry", REFRESH_CCW)),
                )
                .child(Bubble::new("answer").variant(BubbleVariant::Muted).child(
                    "Version 2.4 adds keyboard navigation to menus, fixes focus loss in \
                         dialogs and drops the deprecated theme API.",
                )),
        )
        .child(
            Message::new().child(
                Marker::new("status")
                    .icon(Spinner::new().color(muted))
                    .shimmer(true)
                    .label("Checking the changelog..."),
            ),
        )
}
