//! List
//!
//! A settings page: an account row, then grouped rows with icons and the value under each name.
//! Tap Dark theme or its switch to turn it on.
//! @order 1

use gpui::{prelude::*, App, Context, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::switch::Switch;
use crate::android::top_app_bar::TopAppBar;

#[derive(Default)]
pub struct SettingsList {
    dark_theme: bool,
}

impl Render for SettingsList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark_theme = self.dark_theme;
        let this = cx.entity();
        let toggle_switch = move |on: &bool, _: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| {
                this.dark_theme = *on;
                cx.notify();
            })
        };
        let toggle_row = toggle_switch.clone();
        TopAppBar::new("settings", "Settings")
            .navigation(symbols::ARROW_BACK, |_, _| {})
            .action("search", symbols::SEARCH, |_, _| {})
            .child(
                List::new()
                    .group(
                        ListGroup::new().item(
                            ListItem::new("account", "Jordan Lee")
                                .avatar("J")
                                .supporting("Account, backup and sync")
                                .on_click(|_, _| {}),
                        ),
                    )
                    .group(
                        ListGroup::new()
                            .item(ListItem::new("wifi", "Wi-Fi").icon(symbols::WIFI).supporting("Home").on_click(|_, _| {}))
                            .item(
                                ListItem::new("bluetooth", "Bluetooth")
                                    .icon(symbols::BLUETOOTH)
                                    .supporting("Headphones connected")
                                    .on_click(|_, _| {}),
                            ),
                    )
                    .group(
                        ListGroup::new()
                            .item(
                                ListItem::new("notifications", "Notifications")
                                    .icon(symbols::NOTIFICATIONS)
                                    .supporting("App alerts, history")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                ListItem::new("dark-theme", "Dark theme")
                                    .icon(symbols::DARK_MODE)
                                    .supporting(if dark_theme { "On until sunrise" } else { "Off until sunset" })
                                    .trailing(Switch::new("dark-theme-switch", dark_theme).on_toggle(toggle_switch))
                                    .on_click(move |window, cx| toggle_row(&!dark_theme, window, cx)),
                            )
                            .item(
                                ListItem::new("screen-time", "Screen time")
                                    .icon(symbols::SCHEDULE)
                                    .supporting("2 h 14 min today")
                                    .on_click(|_, _| {}),
                            )
                            .item(
                                ListItem::new("text-size", "Text size")
                                    .icon(symbols::TEXT_FIELDS)
                                    .supporting("Default")
                                    .on_click(|_, _| {}),
                            ),
                    ),
            )
    }
}
