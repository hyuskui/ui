use gpui::{div, prelude::*, px, Context, Focusable, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::ui::popover::Popover;

const FIELDS: [(&str, &str); 4] = [
    ("Width", "100%"),
    ("Max. width", "300px"),
    ("Height", "25px"),
    ("Max. height", "none"),
];

#[derive(Default)]
pub struct PopoverDemo {
    open: bool,
}

impl Render for PopoverDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Each input is an entity kept across frames, so its text survives the popover closing.
        let rows: Vec<_> = FIELDS
            .iter()
            .enumerate()
            .map(|(ix, (label, value))| {
                let input = window.use_keyed_state(("popover-demo-input", ix), cx, |_, cx| {
                    TextInput::new(cx).default_value(*value)
                });
                // shadcn's `grid-cols-3 gap-4` with the input spanning two columns: a third of
                // the row, less its share of the gaps, for the label.
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(div().w(px(89.33)).flex_none().child(Label::new(*label)))
                    .child(div().flex_1().child(input))
            })
            .collect();
        // Opening focuses the first field, as Base UI focuses the first tabbable element.
        let first = window
            .use_keyed_state(("popover-demo-input", 0usize), cx, |_, cx| TextInput::new(cx))
            .read(cx)
            .focus_handle(cx);
        let theme = cx.theme();

        Popover::new("popover-demo", self.open)
            .width(px(320.0))
            .trigger(Button::new("popover-demo-trigger", "Open popover").variant(ButtonVariant::Outline))
            .initial_focus(first)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().font_weight(FontWeight::MEDIUM).line_height(px(14.0)).child("Dimensions"))
                            .child(div().text_color(theme.muted_foreground).child("Set the dimensions for the layer.")),
                    )
                    .child(div().flex().flex_col().gap_2().children(rows)),
            )
    }
}
