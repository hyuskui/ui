//! sidebar-13
//!
//! A sidebar in a dialog
//! @order 13

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::button::{Button, ButtonSize, ButtonStyle};
use crate::ui::dialog::{close_button_new_york, Modal, ModalTransition};
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarGroup, SidebarMenuButton};
use crate::icons::{BELL, CHECK, GLOBE, HOUSE, KEYBOARD, LINK, LOCK, MAP, MESSAGE_CIRCLE, PAINTBRUSH, SETTINGS_2, VIDEO};

const SECTIONS: [(&str, &[u8]); 12] = [
    ("Notifications", BELL),
    ("Navigation", MAP),
    ("Home", HOUSE),
    ("Appearance", PAINTBRUSH),
    ("Messages & media", MESSAGE_CIRCLE),
    ("Language & region", GLOBE),
    ("Accessibility", KEYBOARD),
    ("Mark as read", CHECK),
    ("Audio & video", VIDEO),
    ("Connected accounts", LINK),
    ("Privacy & visibility", LOCK),
    ("Advanced", SETTINGS_2),
];

pub struct Sidebar13 {
    open: bool,
    section: usize,
}

impl Default for Sidebar13 {
    fn default() -> Self {
        // Like shadcn's block, the dialog starts open.
        Self { open: true, section: 4 }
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
        let close = close_button_new_york(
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
        let tile = || div().flex_none().w_full().aspect_ratio(16.0 / 9.0).rounded(theme.radius + px(4.0)).bg(theme.muted.opacity(0.5));

        // Settings in a dialog: a sidebar of sections beside the open one.
        let panel = div()
            .relative()
            .flex()
            .w(px(800.0))
            .h(px(500.0))
            .overflow_hidden()
            // DialogContent's `rounded-lg`.
            .rounded(theme.radius_lg())
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .shadow_lg()
            .child(Sidebar::new("settings-nav", false).style(SidebarStyle::NewYork).group(nav))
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
                        div()
                            .id("settings-content")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(div().flex().flex_col().gap_4().p_4().pt_0().children((0..10).map(|_| tile()))),
                    ),
            )
            .child(close);

        div().size_full().flex().items_center().justify_center().bg(theme.background).child(
            Modal::new("settings", self.open)
                .scrim_color(gpui::black().opacity(0.5))
                .transition(ModalTransition::DIALOG_NEW_YORK)
                .trigger(Button::new("open-dialog", "Open Dialog").style(ButtonStyle::NewYork).size(ButtonSize::Sm))
                .panel(panel)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                })),
        )
    }
}
