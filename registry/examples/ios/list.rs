//! List
//!
//! A Settings screen: grouped sections with icon tiles, values, a switch and disclosure chevrons.
//! @order 1

use gpui::{div, prelude::*, Context, Window};

use crate::icons::{BELL, BLUETOOTH, LOCK, MOON, PLANE, SETTINGS, USER, WIFI};
use crate::ios::kit::{grouped_background, system};
use crate::theme::ActiveTheme;
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::switch::Switch;

pub struct SettingsList {
    airplane_mode: bool,
}

impl Default for SettingsList {
    fn default() -> Self {
        Self { airplane_mode: false }
    }
}

impl Render for SettingsList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let airplane = Switch::new("airplane", self.airplane_mode).on_toggle(cx.listener(|this, on: &bool, _, cx| {
            this.airplane_mode = *on;
            cx.notify();
        }));

        div()
            .id("settings")
            .size_full()
            .overflow_y_scroll()
            .bg(grouped_background(cx.theme()))
            .pt(crate::ios::kit::safe_area(window, cx).top)
            .child(
            List::new()
                .section(
                    ListSection::new().row(
                        ListRow::new("account", "Jordan Lee")
                            .subtitle("Apple Account, iCloud and more")
                            .icon(USER, system::gray())
                            .chevron(true)
                            .on_click(|_, _, _| {}),
                    ),
                )
                .section(
                    ListSection::new()
                        .row(ListRow::new("airplane", "Airplane Mode").icon(PLANE, system::orange()).trailing(airplane))
                        .row(
                            ListRow::new("wifi", "Wi-Fi")
                                .icon(WIFI, system::blue())
                                .value(if self.airplane_mode { "Off" } else { "Home" })
                                .chevron(true)
                                .on_click(|_, _, _| {}),
                        )
                        .row(
                            ListRow::new("bluetooth", "Bluetooth")
                                .icon(BLUETOOTH, system::blue())
                                .value("On")
                                .chevron(true)
                                .on_click(|_, _, _| {}),
                        ),
                )
                .section(
                    ListSection::new()
                        .header("Alerts")
                        .footer("Focus silences notifications while you work or sleep.")
                        .row(ListRow::new("notifications", "Notifications").icon(BELL, system::red()).chevron(true).on_click(|_, _, _| {}))
                        .row(ListRow::new("focus", "Focus").icon(MOON, system::indigo()).chevron(true).on_click(|_, _, _| {})),
                )
                .section(
                    ListSection::new()
                        .row(ListRow::new("general", "General").icon(SETTINGS, system::gray()).chevron(true).on_click(|_, _, _| {}))
                        .row(ListRow::new("privacy", "Privacy & Security").icon(LOCK, system::blue()).chevron(true).on_click(|_, _, _| {})),
                )
                .section(ListSection::new().row(ListRow::new("sign-out", "Sign Out").destructive(true).on_click(|_, _, _| {}))),
        )
    }
}
