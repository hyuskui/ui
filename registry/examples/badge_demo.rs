use gpui::{div, prelude::*};

use crate::ui::badge::{Badge, BadgeVariant};

pub fn badge_demo() -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(Badge::new("Stable"))
        .child(Badge::new("Beta").variant(BadgeVariant::Secondary))
        .child(Badge::new("v0.1.0").variant(BadgeVariant::Outline))
        .child(Badge::new("Deprecated").variant(BadgeVariant::Destructive))
}
