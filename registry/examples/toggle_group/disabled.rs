//! Disabled
//!
//! `disabled(true)` dims the whole group and ignores clicks on every item.
//! @order 5

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};
use crate::icons::{BOLD, ITALIC, UNDERLINE};

pub fn toggle_group_disabled(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let icon = |data: &'static [u8]| svg().data(data).size(px(16.0)).text_color(fg);
    ToggleGroup::new("toggle-group-disabled", ToggleGroupMode::Multiple)
        .disabled(true)
        .selected([0])
        .item(icon(BOLD))
        .item(icon(ITALIC))
        .item(icon(UNDERLINE))
}
