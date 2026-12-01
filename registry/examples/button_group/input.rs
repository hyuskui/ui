//! Input
//!
//! `input()` joins a text field to the buttons. Create it with `.bare()`; the group draws its
//! border and focus ring.
//! @order 6

use gpui::{prelude::*, px, svg, Context, Entity, Window};

use crate::icons::SEARCH;
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::input::TextInput;

#[derive(Default)]
pub struct ButtonGroupInput {
    search: Option<Entity<TextInput>>,
}

impl Render for ButtonGroupInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let search = self
            .search
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Search...").bare()))
            .clone();
        let fg = cx.theme().foreground;
        ButtonGroup::new("search")
            .input(search)
            .child(
                GroupButton::new("")
                    .icon_only()
                    .leading(svg().data(SEARCH).flex_none().size(px(16.0)).text_color(fg)),
            )
    }
}
