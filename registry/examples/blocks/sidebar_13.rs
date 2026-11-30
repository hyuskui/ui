//! sidebar-13
//!
//! A sidebar in a dialog
//! @order 13

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::dialog::{close_button, Modal};
use crate::ui::scroll_area::ScrollArea;
use crate::ui::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const BELL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/></svg>"#;
const MAP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z"/><path d="M15 5.764v15"/><path d="M9 3.236v15"/></svg>"#;
const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const PAINTBRUSH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18.37 2.63 14 7l-1.59-1.59a2 2 0 0 0-2.82 0L8 7l9 9 1.59-1.59a2 2 0 0 0 0-2.82L17 10l4.37-4.37a2.12 2.12 0 1 0-3-3Z"/><path d="M9 8c-2 3-4 3.5-7 4l8 10c2-1 6-5 6-7"/></svg>"#;
const MESSAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z"/></svg>"#;
const GLOBE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>"#;
const KEYBOARD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/></svg>"#;
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const VIDEO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"/><rect x="2" y="6" width="14" height="12" rx="2"/></svg>"#;
const LINK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"#;
const LOCK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"#;
const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></svg>"#;

const SECTIONS: [(&str, &[u8]); 12] = [
    ("Notifications", BELL),
    ("Navigation", MAP),
    ("Home", HOME),
    ("Appearance", PAINTBRUSH),
    ("Messages & media", MESSAGE),
    ("Language & region", GLOBE),
    ("Accessibility", KEYBOARD),
    ("Mark as read", CHECK),
    ("Audio & video", VIDEO),
    ("Connected accounts", LINK),
    ("Privacy & visibility", LOCK),
    ("Advanced", SETTINGS),
];

pub struct Sidebar13 {
    open: bool,
    section: usize,
}

impl Default for Sidebar13 {
    fn default() -> Self {
        Self { open: false, section: 4 }
    }
}

impl Render for Sidebar13 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let nav = SECTIONS.iter().enumerate().fold(SidebarGroup::new(), |group, (ix, (name, icon))| {
            group.button(SidebarMenuButton::new(("section", ix), *name).icon(icon).active(ix == self.section).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.section = ix;
                    cx.notify();
                }),
            ))
        });
        let view = cx.entity().downgrade();
        let close = close_button(
            "close",
            move |_, cx| {
                view.update(cx, |this, cx| {
                    this.open = false;
                    cx.notify();
                })
                .ok();
            },
            cx,
        );
        let theme = cx.theme().clone();
        let tile = || div().flex_none().w_full().h(px(140.0)).rounded(px(12.0)).bg(theme.muted.opacity(0.5));

        // Settings in a dialog: a sidebar of sections beside the open one.
        let panel = div()
            .relative()
            .flex()
            .w(px(800.0))
            .h(px(500.0))
            .overflow_hidden()
            .rounded(px(12.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .shadow_lg()
            .child(Sidebar::new("settings-nav", false).group(nav))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .h(px(64.0))
                            .px_4()
                            .child(Breadcrumb::new("trail").item("Settings").item(SECTIONS[self.section].0)),
                    )
                    .child(
                        ScrollArea::new("settings-content")
                            .flex_1()
                            .min_h_0()
                            .child(div().flex().flex_col().gap_4().p_4().pt_0().children((0..10).map(|_| tile()))),
                    ),
            )
            .child(div().absolute().top(px(12.0)).right(px(12.0)).child(close));

        div().size_full().flex().items_center().justify_center().bg(theme.background).child(
            Modal::new("settings", self.open)
                .trigger(Button::new("open-dialog", "Open Dialog").size(ButtonSize::Sm))
                .panel(panel)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                })),
        )
    }
}
