//! Top App Bar
//!
//! Opens with a large title under the buttons. Scroll the page and the title shrinks into the bar.
//! @order 2

use gpui::{prelude::*, Context, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::switch::Switch;
use crate::android::top_app_bar::TopAppBar;

pub struct DisplaySettings {
    /// Dark theme, adaptive brightness, wallpaper colors, notifications, account picture.
    on: [bool; 5],
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self { on: [false, true, false, false, true] }
    }
}

impl DisplaySettings {
    fn switch_row(
        &self,
        ix: usize,
        icon: &'static [u8],
        label: &'static str,
        supporting: &'static str,
        cx: &mut Context<Self>,
    ) -> ListItem {
        let toggle = cx.listener(move |this, _: &(), _, cx| {
            this.on[ix] = !this.on[ix];
            cx.notify();
        });
        ListItem::new(("display-row", ix), label)
            .icon(icon)
            .supporting(supporting)
            .trailing(Switch::new(("display-switch", ix), self.on[ix]).on_toggle(cx.listener(
                move |this, on: &bool, _, cx| {
                    this.on[ix] = *on;
                    cx.notify();
                },
            )))
            .on_click(move |window, cx| toggle(&(), window, cx))
    }
}

impl Render for DisplaySettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = if self.on[0] { "On until sunrise" } else { "Off until sunset" };
        TopAppBar::new("display", "Display")
            .large(true)
            .navigation(symbols::ARROW_BACK, |_, _| {})
            .action("search", symbols::SEARCH, |_, _| {})
            .child(
                List::new()
                    .group(
                        ListGroup::new()
                            .item(self.switch_row(0, symbols::DARK_MODE, "Dark theme", dark, cx))
                            .item(self.switch_row(
                                1,
                                symbols::LIGHT_MODE,
                                "Adaptive brightness",
                                "Learns from your changes",
                                cx,
                            )),
                    )
                    .group(
                        ListGroup::new()
                            .item(plain("text-size", symbols::TEXT_FIELDS, "Text size", "Default"))
                            .item(plain("timeout", symbols::SCHEDULE, "Screen timeout", "After 2 minutes")),
                    )
                    .group(
                        ListGroup::new()
                            .item(self.switch_row(
                                2,
                                symbols::STAR,
                                "Wallpaper colors",
                                "Match apps to your wallpaper",
                                cx,
                            ))
                            .item(plain("lock-screen", symbols::SETTINGS_FILLED, "Lock screen", "Clock, shortcuts")),
                    )
                    .group(
                        ListGroup::new()
                            .item(self.switch_row(
                                3,
                                symbols::NOTIFICATIONS,
                                "Notifications",
                                "Wake the screen for new ones",
                                cx,
                            ))
                            .item(self.switch_row(
                                4,
                                symbols::PERSON,
                                "Account",
                                "Show your picture when locked",
                                cx,
                            )),
                    )
                    .group(
                        ListGroup::new()
                            .item(plain("display-size", symbols::TEXT_FIELDS, "Display size", "Default"))
                            .item(plain("screen-saver", symbols::DARK_MODE, "Screen saver", "Off")),
                    )
                    .group(
                        ListGroup::new()
                            .item(plain("color-correction", symbols::LIGHT_MODE, "Color correction", "Off"))
                            .item(plain("night-light", symbols::SCHEDULE, "Night Light", "Will turn on at sunset")),
                    ),
            )
    }
}

fn plain(id: &'static str, icon: &'static [u8], label: &'static str, supporting: &'static str) -> ListItem {
    ListItem::new(id, label).icon(icon).supporting(supporting).on_click(|_, _| {})
}
