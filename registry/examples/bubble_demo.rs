use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::bubble::{Bubble, BubbleAlign, BubbleGroup, BubbleVariant};

// Lucide's thumbs-up and heart. Reactions are icons because the preview fonts have no emoji.
const THUMBS_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 10v12"/><path d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z"/></svg>"#;
const HEART: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"#;

pub fn bubble_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (fg, destructive) = (theme.foreground, theme.destructive);
    let reaction = |data: &'static [u8], color| svg().data(data).size(px(14.0)).text_color(color);

    div()
        .w(px(480.0))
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
