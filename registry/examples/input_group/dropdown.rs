//! Dropdown
//!
//! A `DropdownMenu` with a ghost button trigger works as an addon, here to pick where to search.
//! @order 6

use gpui::{div, prelude::*, px, Context, Entity, SharedString, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::popover::Align;

const SCOPES: [&str; 3] = ["Documentation", "Blog Posts", "Changelog"];

#[derive(Default)]
pub struct InputGroupDropdown {
    query: Option<Entity<TextInput>>,
    scope: Option<SharedString>,
    open: bool,
}

impl Render for InputGroupDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The input needs a context to create, so it is made on first render and kept.
        let query = self
            .query
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Enter search query").bare()))
            .clone();
        let trigger = self.scope.clone().unwrap_or_else(|| "Search In...".into());

        let mut menu = DropdownMenu::new("input-group-dropdown-menu", self.open)
            .align(Align::End)
            .trigger(
                Button::new("input-group-dropdown-trigger", trigger)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }));
        for scope in SCOPES {
            let view = cx.entity();
            menu = menu.item(MenuItem::new(scope).on_select(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.scope = Some(scope.into());
                    cx.notify();
                });
            }));
        }

        // Tall enough for the menu to open downward inside the preview.
        div()
            .w(px(360.))
            .h(px(200.))
            .child(InputGroup::new(query).trailing(menu))
    }
}
