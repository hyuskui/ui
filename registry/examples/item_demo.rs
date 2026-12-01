use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, BADGE_CHECK, CHEVRON_RIGHT};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize, ItemVariant};

pub fn item_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            Item::new("Basic Item")
                .description("A simple item with title and description.")
                .variant(ItemVariant::Outline)
                .actions(
                    Button::new("item-demo-action", "Action")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                ),
        )
        .child(
            Item::new("Your profile has been verified.")
                .variant(ItemVariant::Outline)
                .size(ItemSize::Sm)
                .media(icon(BADGE_CHECK).size(px(20.0)).text_color(fg))
                .actions(icon(CHEVRON_RIGHT).text_color(fg))
                .on_click(|_, _, _| {}),
        )
}
