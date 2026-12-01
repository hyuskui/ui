//! InputGroup
//!
//! Put a search field in the content so people can find what they were after, as on a 404
//! page.
//! @order 5

use gpui::{div, prelude::*, px, svg, HighlightStyle, StyledText, UnderlineStyle, App, Window};

use crate::icons::SEARCH;
use crate::theme::ActiveTheme;
use crate::ui::empty::Empty;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::kbd::Kbd;

pub fn empty_input_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Grouped inputs are `.bare()`: the InputGroup draws the border and focus ring.
    let search = window.use_keyed_state("empty-input-group-search", cx, |_, cx| {
        TextInput::new(cx).placeholder("Try searching for pages...").bare()
    });
    let theme = cx.theme();
    let text = "Need help? Contact support";
    let link = HighlightStyle {
        underline: Some(UnderlineStyle { thickness: px(1.0), color: Some(theme.muted_foreground), wavy: false }),
        ..Default::default()
    };

    div().w(px(638.0)).child(
        Empty::new("404 - Not Found")
            .description(
                "The page you're looking for doesn't exist. Try searching for what you need below.",
            )
            // sm:w-3/4 of the 384px content column.
            .child(
                div().w(px(288.0)).child(
                    InputGroup::new(search)
                        .leading(svg().data(SEARCH).size(px(16.0)).text_color(theme.muted_foreground))
                        .trailing(Kbd::new("/")),
                ),
            )
            .child(
                div()
                    .line_height(px(22.75))
                    .text_color(theme.muted_foreground)
                    .child(StyledText::new(text).with_highlights(vec![(11..text.len(), link)])),
            ),
    )
}
