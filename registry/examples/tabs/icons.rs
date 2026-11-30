//! Icons
//!
//! `tab_with_icon` puts an icon before the label. Color the icon to match the tab's state.
//! @order 4

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::tabs::Tabs;
use crate::icons::{APP_WINDOW, CODE};

#[derive(Default)]
pub struct TabsIcons {
    tab: usize,
}

impl Render for TabsIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let tab = self.tab;
        let icon = |data: &'static [u8], ix: usize| {
            let color = if ix == tab { theme.foreground } else { theme.muted_foreground };
            svg().data(data).size(px(16.0)).text_color(color)
        };
        Tabs::new("tabs-icons", self.tab)
            .tab_with_icon(icon(APP_WINDOW, 0), "Preview")
            .tab_with_icon(icon(CODE, 1), "Code")
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                cx.notify();
            }))
    }
}
