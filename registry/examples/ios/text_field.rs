//! Text Field
//!
//! A rounded search-style field, form rows inside a grouped list, and a multi-line Text View for
//! notes. Tap a field to type; ⓧ clears it.
//! @order 9

use gpui::{div, prelude::*, px, Context, Entity, Window};

use crate::ios::kit::{grouped_background, safe_area};
use crate::ios::list::{List, ListSection};
use crate::ios::text_field::{TextField, TextFieldStyle, TextView};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;

#[derive(Default)]
pub struct Form {
    fields: Option<[Entity<TextInput>; 4]>,
}

impl Render for Form {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [search, name, email, notes] = self
            .fields
            .get_or_insert_with(|| {
                let field = |placeholder: &'static str, cx: &mut Context<Self>| {
                    cx.new(|cx| TextInput::new(cx).placeholder(placeholder).font_size(px(17.0)).bare())
                };
                [
                    field("Search", cx),
                    cx.new(|cx| TextInput::new(cx).default_value("Jordan Lee").font_size(px(17.0)).bare()),
                    field("name@example.com", cx),
                    cx.new(|cx| TextInput::new(cx).placeholder("Notes").font_size(px(17.0)).multi_line(4).bare()),
                ]
            })
            .clone();
        let theme = cx.theme();
        let safe = safe_area(window, cx);

        div()
            .id("form")
            .size_full()
            .overflow_y_scroll()
            .bg(grouped_background(theme))
            .text_color(theme.foreground)
            .pt(safe.top)
            .child(div().px(px(16.0)).pt(px(12.0)).child(TextField::new(search)))
            .child(
                List::new()
                    .section(
                        ListSection::new()
                            .header("Contact")
                            .child(TextField::new(name).style(TextFieldStyle::Plain).label("Name"))
                            .child(TextField::new(email).style(TextFieldStyle::Plain).label("Email")),
                    )
                    .section(
                        ListSection::new()
                            .header("Notes")
                            .footer("Only you can see these notes.")
                            .child(TextView::new(notes).style(TextFieldStyle::Plain)),
                    ),
            )
    }
}
