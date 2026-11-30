use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::marker::Marker;
use crate::ui::message::{Message, MessageAlign};
use crate::ui::spinner::Spinner;

// Lucide's copy and refresh-ccw.
const COPY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const RETRY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v-5"/></svg>"#;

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
                        .child(action("retry", RETRY)),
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
                    .child("Checking the changelog..."),
            ),
        )
}
