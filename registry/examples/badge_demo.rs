use gpui::{div, prelude::*};

use crate::ui::badge::{Badge, BadgeVariant};

pub fn badge_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_2()
        .child(Badge::new("Badge"))
        .child(Badge::new("Secondary").variant(BadgeVariant::Secondary))
        .child(Badge::new("Destructive").variant(BadgeVariant::Destructive))
        .child(Badge::new("Outline").variant(BadgeVariant::Outline))
}
