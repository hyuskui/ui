//! Variants
//!
//! `BadgeVariant::Default`, `Secondary`, `Destructive`, `Outline` and `Ghost`, which only shows a
//! background on hover.
//! @order 1

use gpui::{div, prelude::*};

use crate::ui::badge::{Badge, BadgeVariant};

pub fn badge_variants() -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(Badge::new("Default"))
        .child(Badge::new("Secondary").variant(BadgeVariant::Secondary))
        .child(Badge::new("Destructive").variant(BadgeVariant::Destructive))
        .child(Badge::new("Outline").variant(BadgeVariant::Outline))
        .child(Badge::new("Ghost").variant(BadgeVariant::Ghost))
}
