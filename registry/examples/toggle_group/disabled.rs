//! Disabled
//!
//! `disabled(true)` dims the whole group and ignores clicks on every item.
//! @order 5

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const BOLD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/></svg>"#;
const ITALIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" x2="10" y1="4" y2="4"/><line x1="14" x2="5" y1="20" y2="20"/><line x1="15" x2="9" y1="4" y2="20"/></svg>"#;
const UNDERLINE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4v6a6 6 0 0 0 12 0V4"/><line x1="4" x2="20" y1="20" y2="20"/></svg>"#;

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
