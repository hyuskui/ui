//! Navigation Stack
//!
//! Settings → General → About. The large title scrolls into the bar; tap Back or swipe from the
//! left edge to go back.
//! @order 2

use gpui::{div, prelude::*, AnyElement, App, Context, Entity, WeakEntity, Window};

use crate::icons::{BELL, BLUETOOTH, CLOCK, INFO, KEYBOARD, LANGUAGES, LOCK, MOON, PLANE, SETTINGS, SUN, WIFI};
use crate::ios::kit::system;
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::nav_stack::{NavPage, NavStack};

#[derive(Default)]
pub struct NavigationDemo {
    stack: Option<Entity<NavStack>>,
}

impl Render for NavigationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stack = self
            .stack
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    let stack = cx.entity().downgrade();
                    let root = cx.new(|_| SettingsPage { stack });
                    NavStack::new(NavPage::new("Settings", root).large_title(true).grouped(true))
                })
            })
            .clone();
        div().size_full().child(stack)
    }
}

struct SettingsPage {
    stack: WeakEntity<NavStack>,
}

impl Render for SettingsPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let stack = self.stack.clone();
        let row = |id: &'static str, title: &'static str, icon, color| {
            ListRow::new(id, title).icon(icon, color).chevron(true).on_click(|_, _, _| {})
        };
        List::new()
            .section(
                ListSection::new()
                    .row(row("airplane", "Airplane Mode", PLANE, system::orange()))
                    .row(row("wifi", "Wi-Fi", WIFI, system::blue()).value("Home"))
                    .row(row("bluetooth", "Bluetooth", BLUETOOTH, system::blue()).value("On")),
            )
            .section(
                ListSection::new()
                    .row(ListRow::new("general", "General").icon(SETTINGS, system::gray()).chevron(true).on_click(
                        move |_, _, cx| {
                            let inner = stack.clone();
                            stack
                                .update(cx, |nav, cx| {
                                    let page = cx.new(|_| GeneralPage { stack: inner });
                                    nav.push(NavPage::new("General", page).grouped(true), cx);
                                })
                                .ok();
                        },
                    ))
                    .row(row("display", "Display & Brightness", SUN, system::blue())),
            )
            .section(
                ListSection::new()
                    .row(row("notifications", "Notifications", BELL, system::red()))
                    .row(row("focus", "Focus", MOON, system::indigo()))
                    .row(row("screen-time", "Screen Time", CLOCK, system::indigo())),
            )
            .section(ListSection::new().row(row("privacy", "Privacy & Security", LOCK, system::blue())))
    }
}

struct GeneralPage {
    stack: WeakEntity<NavStack>,
}

impl Render for GeneralPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let stack = self.stack.clone();
        List::new()
            .section(
                ListSection::new().row(
                    ListRow::new("about", "About").icon(INFO, system::gray()).chevron(true).on_click(move |_, _, cx| {
                        stack
                            .update(cx, |nav, cx| {
                                let page = cx.new(|_| AboutPage);
                                nav.push(NavPage::new("About", page).grouped(true).trailing(done), cx);
                            })
                            .ok();
                    }),
                ),
            )
            .section(
                ListSection::new()
                    .row(ListRow::new("keyboard", "Keyboard").icon(KEYBOARD, system::gray()).chevron(true).on_click(|_, _, _| {}))
                    .row(
                        ListRow::new("language", "Language & Region")
                            .icon(LANGUAGES, system::blue())
                            .chevron(true)
                            .on_click(|_, _, _| {}),
                    ),
            )
    }
}

fn done(_: &mut Window, _: &mut App) -> AnyElement {
    div().child("Edit").into_any_element()
}

struct AboutPage;

impl Render for AboutPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        List::new()
            .section(
                ListSection::new()
                    .row(ListRow::new("name", "Name").value("Jordan's iPhone"))
                    .row(ListRow::new("version", "iOS Version").value("26.1"))
                    .row(ListRow::new("model", "Model Name").value("iPhone 17 Pro")),
            )
            .section(
                ListSection::new()
                    .row(ListRow::new("songs", "Songs").value("1,024"))
                    .row(ListRow::new("photos", "Photos").value("8,311"))
                    .row(ListRow::new("capacity", "Capacity").value("256 GB")),
            )
    }
}
