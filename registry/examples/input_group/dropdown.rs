//! Dropdown
//!
//! A `DropdownMenu` with a ghost button trigger works as an addon: a "more" menu, or a menu to
//! pick where to search.
//! @order 9

use gpui::{div, prelude::*, px, Context, Div, Entity, FontWeight, SharedString, Stateful, Window};

use crate::icons::{icon, CHEVRON_DOWN, ELLIPSIS};
use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::popover::Align;

const FILE_ACTIONS: [&str; 3] = ["Settings", "Copy path", "Open location"];
const SCOPES: [&str; 3] = ["Documentation", "Blog Posts", "Changelog"];

#[derive(Default)]
pub struct InputGroupDropdown {
    inputs: Option<[Entity<TextInput>; 2]>,
    scope: Option<SharedString>,
    /// Which menu is open: 0 for the file menu, 1 for the search scope.
    open: Option<usize>,
}

/// shadcn's ghost `InputGroupButton`: 24px tall, 7px corners, muted until hovered.
fn ghost(id: &'static str, cx: &Context<InputGroupDropdown>) -> Stateful<Div> {
    let theme = cx.theme();
    let (fg, muted_fg, muted) = (theme.foreground, theme.muted_foreground, theme.muted);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .h(px(24.))
        .min_w(px(24.))
        .rounded(theme.radius - px(3.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(muted_fg)
        .cursor_pointer()
        .hover(move |style| style.bg(muted).text_color(fg))
}

impl InputGroupDropdown {
    fn menu(&self, ix: usize, trigger: Stateful<Div>, items: [&'static str; 3], cx: &mut Context<Self>) -> DropdownMenu {
        let mut menu = DropdownMenu::new(("input-group-dropdown-menu", ix), self.open == Some(ix))
            .align(Align::End)
            .trigger(trigger)
            .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                this.open = open.then_some(ix);
                cx.notify();
            }));
        for item in items {
            let view = cx.entity();
            menu = menu.item(MenuItem::new(item).on_select(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    if ix == 1 {
                        this.scope = Some(item.into());
                    }
                    cx.notify();
                });
            }));
        }
        menu
    }
}

impl Render for InputGroupDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The inputs need a context to create, so they are made on first render and kept.
        let [file, query] = self
            .inputs
            .get_or_insert_with(|| {
                [
                    cx.new(|cx| TextInput::new(cx).placeholder("Enter file name").bare()),
                    cx.new(|cx| TextInput::new(cx).placeholder("Enter search query").bare()),
                ]
            })
            .clone();
        let fg = cx.theme().muted_foreground;
        let scope = self.scope.clone().unwrap_or_else(|| "Search In...".into());

        let more = ghost("input-group-dropdown-more", cx).child(icon(ELLIPSIS).text_color(fg));
        let search_in = ghost("input-group-dropdown-scope", cx)
            .pl(px(8.))
            .pr(px(6.))
            .text_xs()
            .child(scope)
            .child(icon(CHEVRON_DOWN).size(px(12.)).text_color(fg));

        let more = self.menu(0, more, FILE_ACTIONS, cx);
        let search_in = self.menu(1, search_in, SCOPES, cx);

        // Tall enough for the menus to open downward inside the preview.
        div()
            .w(px(384.))
            .h(px(200.))
            .flex()
            .flex_col()
            .gap_4()
            .child(InputGroup::new(file).trailing(div().mr(px(-4.8)).child(more)))
            .child(InputGroup::new(query).trailing(div().mr(px(-4.8)).child(search_in)))
    }
}
