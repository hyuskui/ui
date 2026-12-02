//! Tab Bar
//!
//! Four tabs with a badge on Inbox. The bar sits above the home indicator.
//! @order 3

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::icons::{HOUSE, INBOX, SEARCH, USER};
use crate::ios::kit::text;
use crate::ios::tab_bar::{Tab, TabBar};
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct Tabs {
    selected: usize,
}

const TITLES: [&str; 4] = ["Home", "Inbox", "Search", "Profile"];

impl Render for Tabs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .flex_1()
                    .pt(crate::ios::kit::safe_area(window, cx).top + px(52.0))
                    .px(px(16.0))
                    .text_size(px(text::LARGE_TITLE))
                    .font_weight(FontWeight::BOLD)
                    .child(TITLES[self.selected]),
            )
            .child(
                TabBar::new("tabs")
                    .tab(Tab::new(HOUSE, "Home"))
                    .tab(Tab::new(INBOX, "Inbox").badge("3"))
                    .tab(Tab::new(SEARCH, "Search"))
                    .tab(Tab::new(USER, "Profile"))
                    .selected(self.selected)
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.selected = *ix;
                        cx.notify();
                    })),
            )
    }
}
