//! Icons
//!
//! `tab_with_icon` puts an icon before the label. Color the icon to match the tab's state.
//! @order 4

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::tabs::Tabs;

/// Lucide's `app-window`.
const APP_WINDOW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M10 4v4"/><path d="M2 8h20"/><path d="M6 4v4"/></svg>"#;
/// Lucide's `code`.
const CODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>"#;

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
