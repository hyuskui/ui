//! File
//!
//! A file picker drawn in the input's frame, like `<Input type="file" />`: a medium "Choose File"
//! label and the chosen file's name. Open your platform's file dialog from `on_click` (on
//! desktop, `cx.prompt_for_paths`).
//! @order 6

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::field::Field;

pub fn input_file(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let picker = div()
        .id("input-file-picture")
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(theme.radius_lg())
        .border_1()
        .border_color(theme.input)
        .text_sm()
        .line_height(px(20.))
        .text_color(theme.foreground)
        .cursor_pointer()
        // The browser's `::file-selector-button`: medium text, 4px before the file name.
        .child(div().mr_1().font_weight(FontWeight::MEDIUM).child("Choose File"))
        .child("No file chosen");

    div().w(px(320.)).child(
        Field::new()
            .label("Picture")
            .description("Select a picture to upload.")
            .child(picker),
    )
}
