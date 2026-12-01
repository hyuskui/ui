//! Settings Panel
//!
//! A button beside the fields reveals a second row of them.
//! @order 2
//! @height 288

use gpui::{div, prelude::*, px, Window};

use crate::icons::{icon, MAXIMIZE, MINIMIZE};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardSize};
use crate::ui::collapsible::Collapsible;
use crate::ui::input::TextInput;

#[derive(Default)]
pub struct CollapsibleSettings {
    open: bool,
}

impl Render for CollapsibleSettings {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        // Each TextInput owns its text and focus, so it lives in keyed state across renders.
        let inputs: Vec<_> = (0..4usize)
            .map(|ix| {
                window.use_keyed_state(("settings-radius", ix), cx, |_, cx| {
                    TextInput::new(cx).placeholder("0").default_value("0")
                })
            })
            .collect();
        let fg = cx.theme().foreground;
        let row = |a, b| div().flex().gap_2().child(div().flex_1().child(a)).child(div().flex_1().child(b));
        let [x, y, x2, y2] = <[_; 4]>::try_from(inputs).ok().expect("four inputs");

        div().w(px(320.0)).child(
            Card::new()
                .size(CardSize::Sm)
                .title("Radius")
                .description("Set the corner radius of the element.")
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(
                            div().flex_1().child(
                                Collapsible::new("settings-more", self.open)
                                    .child(row(x, y))
                                    .content(div().mt_2().child(row(x2, y2))),
                            ),
                        )
                        .child(
                            Button::new("settings-toggle", "")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .icon_only()
                                .leading(icon(if self.open { MINIMIZE } else { MAXIMIZE }).text_color(fg))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open = !this.open;
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }
}
