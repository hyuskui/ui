use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleGroup, BubbleVariant};
use crate::icons::{HEART, THUMBS_UP};

pub fn bubble_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (fg, destructive) = (theme.foreground, theme.destructive);
    let reaction = |data: &'static [u8], color| svg().data(data).size(px(14.0)).text_color(color);

    div()
        .w_full().max_w(px(480.0))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            BubbleGroup::new()
                .child(
                    Bubble::new("question")
                        .variant(BubbleVariant::Muted)
                        .child("Did the registry build pass after the rename?"),
                )
                .child(
                    Bubble::new("follow-up")
                        .variant(BubbleVariant::Muted)
                        .child("The docs page still links to the old route."),
                ),
        )
        .child(
            div().pb(px(14.0)).flex().flex_col().child(
                Bubble::new("answer")
                    .align(BubbleAlign::End)
                    .reactions(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(reaction(THUMBS_UP, fg))
                            .child(reaction(HEART, destructive)),
                    )
                    .child("It passed. I checked the registry output and removed the stale route."),
            ),
        )
        .child(
            Bubble::new("tinted")
                .variant(BubbleVariant::Tinted)
                .child("Preview deployed to staging."),
        )
        .child(
            Bubble::new("failed")
                .align(BubbleAlign::End)
                .variant(BubbleVariant::Destructive)
                .on_click(|_, _, _| {})
                .child("Message failed to send. Click to retry."),
        )
}
