use gpui::{div, prelude::*, px, svg, App, FontWeight, Window};

use crate::icons::{ARROW_UP_RIGHT, TABLER_FOLDER_CODE};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::empty::Empty;

pub fn empty_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div().w_full().max_w(px(638.0)).child(
        Empty::new("No Projects Yet")
            .description("You haven't created any projects yet. Get started by creating your first project.")
            .icon(TABLER_FOLDER_CODE)
            .row()
            .child(Button::new("empty-create", "Create Project"))
            .child(Button::new("empty-import", "Import Project").variant(ButtonVariant::Outline))
            // A muted link button; Button's link variant has no muted color, so it is built here.
            .footer(
                div()
                    .id("empty-learn-more")
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_size(px(12.8))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(muted)
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child("Learn More")
                    .child(svg().data(ARROW_UP_RIGHT).size(px(14.0)).text_color(muted)),
            ),
    )
}
