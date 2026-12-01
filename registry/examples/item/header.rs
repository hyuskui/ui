//! Header
//!
//! `header` puts full-width content, such as a cover image, on its own line above the title.
//! @order 7

use gpui::{div, img, prelude::*, px, ObjectFit};

use crate::ui::item::{Item, ItemVariant};

// The covers are requested at twice their 149px size, so they are never drawn shrunk.
const MODELS: [(&str, &str, &str); 3] = [
    (
        "v0-1.5-sm",
        "Everyday tasks and UI generation.",
        "https://images.unsplash.com/photo-1650804068570-7fb2e3dbf888?q=80&w=298&h=298&auto=format&fit=crop",
    ),
    (
        "v0-1.5-lg",
        "Advanced thinking or reasoning.",
        "https://images.unsplash.com/photo-1610280777472-54133d004c8c?q=80&w=298&h=298&auto=format&fit=crop",
    ),
    (
        "v0-2.0-mini",
        "Open Source model for everyone.",
        "https://images.unsplash.com/photo-1602146057681-08560aee8cde?q=80&w=298&h=298&auto=format&fit=crop",
    ),
];

/// Each card's width: three columns of the 558px row with 16px gaps.
const CARD: f32 = (558.0 - 2.0 * 16.0) / 3.0;

pub fn item_header() -> impl IntoElement {
    div().w(px(558.0)).flex().gap_4().children(MODELS.into_iter().map(|(name, description, image)| {
        // A square cover: the card's width less its padding and border.
        let side = px(CARD - 2.0 * 12.0 - 2.0);
        div().w(px(CARD)).child(
            Item::new(name)
                .description(description)
                .variant(ItemVariant::Outline)
                // `object-cover` scales the photo past the square, so clip it to the box.
                .header(
                    div().size(side).rounded(px(6.0)).overflow_hidden().child(
                        img(image).size_full().rounded(px(6.0)).object_fit(ObjectFit::Cover),
                    ),
                ),
        )
    }))
}
