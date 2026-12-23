//! Carousel
//!
//! Albums in a multi-browse carousel above the recent photos. Swipe through them; each grows as it
//! reaches the start. Tap one to open it.
//! @order 12

use gpui::{div, hsla, prelude::*, px, Context, FontWeight, Window};

use crate::android::carousel::Carousel;
use crate::android::kit::{colors, is_dark, symbols, text, TypeScale};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::top_app_bar::{page_background, TopAppBar};
use crate::icons::icon;
use crate::theme::ActiveTheme;

/// Album name, photo count, and the hue of its tile.
const ALBUMS: [(&str, &str, f32); 6] = [
    ("Lisbon", "214 photos", 0.08),
    ("Garden", "86 photos", 0.30),
    ("Coast", "152 photos", 0.55),
    ("Concerts", "41 photos", 0.75),
    ("Snow", "97 photos", 0.62),
    ("Family", "1,208 photos", 0.95),
];

#[derive(Default)]
pub struct Albums {
    opened: Option<usize>,
}

impl Render for Albums {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        let dark = is_dark(cx.theme());
        let mut carousel = Carousel::new("albums").on_select(cx.listener(|this, ix: &usize, _, cx| {
            this.opened = Some(*ix);
            cx.notify();
        }));
        for (name, count, hue) in ALBUMS {
            let (fill, ink) = if dark {
                (hsla(hue, 0.35, 0.28, 1.0), hsla(hue, 0.5, 0.88, 1.0))
            } else {
                (hsla(hue, 0.55, 0.82, 1.0), hsla(hue, 0.6, 0.18, 1.0))
            };
            carousel = carousel.item(
                fill,
                div()
                    .size_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(icon(symbols::PHOTO_LIBRARY).size(px(24.0)).text_color(ink))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().type_scale(text::TITLE_MEDIUM).font_weight(FontWeight::MEDIUM).text_color(ink).child(name))
                            .child(div().type_scale(text::BODY_SMALL).text_color(ink.opacity(0.8)).child(count)),
                    ),
            );
        }
        let recent = ListGroup::new()
            .item(ListItem::new("r1", "Tram 28 at dusk").icon(symbols::PHOTO_LIBRARY).supporting("Lisbon · Today"))
            .item(ListItem::new("r2", "First tomatoes").icon(symbols::PHOTO_LIBRARY).supporting("Garden · Yesterday"))
            .item(ListItem::new("r3", "Low tide").icon(symbols::PHOTO_LIBRARY).supporting("Coast · Sunday"));
        let title = match self.opened {
            Some(ix) => format!("Opened {}", ALBUMS[ix].0),
            None => "Albums".to_string(),
        };

        TopAppBar::new("photos", "Photos").action("search", symbols::SEARCH, |_, _| {}).child(
            div()
                .bg(page_background(cx))
                .flex()
                .flex_col()
                .child(
                    div()
                        .px(px(16.0))
                        .pt(px(8.0))
                        .pb(px(12.0))
                        .type_scale(text::TITLE_SMALL)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c.on_surface_variant)
                        .child(title),
                )
                .child(carousel)
                .child(div().h(px(16.0)))
                .child(List::new().group(recent)),
        )
    }
}
