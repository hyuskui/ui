//! Select
//!
//! A currency picker joined to an amount field, with the send button in its own group.
//! @order 9

use gpui::{div, prelude::*, px, svg, Context, Entity, Window};

use crate::icons::{ARROW_RIGHT, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::popover::Align;

const CURRENCIES: [(&str, &str); 3] = [("$", "US Dollar"), ("€", "Euro"), ("£", "British Pound")];

#[derive(Default)]
pub struct ButtonGroupSelect {
    amount: Option<Entity<TextInput>>,
    /// Index into `CURRENCIES`.
    currency: usize,
    open: bool,
}

impl Render for ButtonGroupSelect {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let amount = self
            .amount
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("10.00").bare()))
            .clone();
        let theme = cx.theme();
        let (fg, muted_fg) = (theme.foreground, theme.muted_foreground);
        let icon = move |data: &'static [u8], color| svg().data(data).flex_none().size(px(16.0)).text_color(color);

        let mut menu = DropdownMenu::new("currency-menu", self.open).align(Align::Start).on_open_change(cx.listener(
            |this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            },
        ));
        for (ix, (symbol, name)) in CURRENCIES.into_iter().enumerate() {
            menu = menu.item(
                MenuItem::new(format!("{symbol} {name}")).radio(self.currency == ix).on_select(cx.listener(
                    move |this, _, _, cx| {
                        this.currency = ix;
                        cx.notify();
                    },
                )),
            );
        }
        // shadcn's `SelectTrigger`: no fill, the value in mono, a muted chevron 6px after it.
        let trigger = GroupButton::new("")
            .variant(crate::ui::button::ButtonVariant::Outline)
            .leading(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .font_family("Geist Mono")
                    .font_weight(gpui::FontWeight::NORMAL)
                    .child(CURRENCIES[self.currency].0)
                    .child(icon(CHEVRON_DOWN, muted_fg)),
            )
            .wrap(move |button| menu.trigger(button).into_any_element());

        ButtonGroup::new("payment")
            .group(ButtonGroup::new("amount").child(trigger).input(amount))
            .group(ButtonGroup::new("send").child(GroupButton::new("").icon_only().leading(icon(ARROW_RIGHT, fg))))
    }
}
