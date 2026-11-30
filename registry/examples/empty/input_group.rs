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

// Lucide's search. GPUI paints SVGs as a mask tinted with the text color.
const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;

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
