//! InputGroup
//!
//! Put a search field among the actions so people can find what they were after, as on a 404
//! page.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::empty::Empty;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;
use crate::icons::SEARCH;

pub fn empty_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let search = window.use_keyed_state("empty-input-group-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Try searching for pages...").bare()
    });
    let theme = cx.theme();

    div().w(px(440.0)).child(
        Empty::new("404 - Not Found")
            .description(
                "The page you're looking for doesn't exist. Try searching for what you need below.",
            )
            .child(
                div()
                    .w(px(300.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .child(
                        div().w_full().child(
                            InputGroup::new(search)
                                .leading(
                                    svg()
                                        .data(SEARCH)
                                        .size(px(16.0))
                                        .text_color(theme.muted_foreground),
                                )
                                .trailing(Kbd::new("/")),
                        ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Need help? Contact support"),
                    ),
            ),
    )
}
