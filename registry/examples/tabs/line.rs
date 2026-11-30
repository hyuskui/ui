//! Line
//!
//! `TabsVariant::Line` drops the track and slides a thin underline to the active tab.
//! @order 1

use gpui::{div, prelude::*, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::tabs::{Tabs, TabsVariant};

#[derive(Default)]
pub struct TabsLine {
    tab: usize,
}

impl Render for TabsLine {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Tabs::new("tabs-line", self.tab)
                    .variant(TabsVariant::Line)
                    .tab("Overview")
                    .tab("Analytics")
                    .tab("Reports")
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.tab = *ix;
                        cx.notify();
                    })),
            )
            .child(div().text_sm().text_color(theme.muted_foreground).child(match self.tab {
                0 => "A summary of this week's activity.",
                1 => "Traffic and conversion trends.",
                _ => "Exports and scheduled reports.",
            }))
    }
}
