//! Card
//!
//! Skeletons in place of a card's heading, text and image while the card loads.
//! @order 2

use gpui::{div, prelude::*, px, relative};

use crate::ui::card::Card;
use crate::ui::skeleton::Skeleton;

pub fn skeleton_card() -> impl IntoElement {
    div().w(px(320.0)).child(
        Card::new().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Skeleton::new("card-title").w(relative(0.66)).h(px(16.0)))
                .child(Skeleton::new("card-description").w(relative(0.5)).h(px(16.0)))
                .child(Skeleton::new("card-image").mt_4().w_full().h(px(160.0))),
        ),
    )
}
