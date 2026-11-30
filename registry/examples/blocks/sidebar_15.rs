//! sidebar-15
//!
//! A left and right sidebar
//! @order 15

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::checkbox::Checkbox;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarSide, SidebarTrigger};
use crate::icons::{CALENDAR, CHEVRONS_UP_DOWN, CHEVRON_DOWN, CIRCLE_HELP, COMMAND, FILE, FOLDER, HOUSE, INBOX, PLUS, SEARCH, SETTINGS_2, SPARKLES, TRASH_2};

const FAVORITES: [&str; 5] = [
    "Project Management & Task Tracking",
    "Family Recipe Collection",
    "Fitness Tracker & Workout Routines",
    "Book Notes & Reading List",
    "Sustainable Gardening Tips",
];
const WORKSPACES: [(&str, &[&str]); 4] = [
    ("Personal Life Management", &["Daily Journal & Reflection", "Health & Wellness Tracking", "Personal Growth & Learning Goals"]),
    ("Professional Development", &["Career Objectives & Milestones", "Skill Acquisition & Training Log", "Networking Contacts & Events"]),
    ("Creative Projects", &["Writing Ideas & Story Outlines", "Art & Design Portfolio", "Music Composition & Practice Log"]),
    ("Home Management", &["Household Budget & Expense Tracking", "Home Maintenance Schedule", "Family Calendar & Event Planning"]),
];
/// Fixed so the preview looks the same every day; pass your app's real date instead.
const TODAY: CivilDate = CivilDate { year: 2026, month: 11, day: 12 };
const CALENDARS: [(&str, &[&str]); 3] = [
    ("My Calendars", &["Personal", "Work", "Family"]),
    ("Favorites", &["Holidays", "Birthdays"]),
    ("Other", &["Travel", "Reminders", "Deadlines"]),
];

pub struct Sidebar15 {
    collapsed: bool,
    month: CivilDate,
    date: Option<CivilDate>,
    checked: [bool; 8],
}

impl Default for Sidebar15 {
    fn default() -> Self {
        Self { collapsed: false, month: TODAY, date: Some(TODAY), checked: [true, true, false, true, false, false, false, false] }
    }
}

impl Render for Sidebar15 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Notion-style navigation: quick actions, favorites, workspaces, and settings below.
        let quick = SidebarGroup::new()
            .button(SidebarMenuButton::new("search-nav", "Search").icon(SEARCH))
            .button(SidebarMenuButton::new("ask-ai", "Ask AI").icon(SPARKLES))
            .button(SidebarMenuButton::new("home", "Home").icon(HOUSE).active(true))
            .button(SidebarMenuButton::new("inbox", "Inbox").icon(INBOX).badge("10"));
        let favorites = FAVORITES.iter().enumerate().fold(SidebarGroup::new().label("Favorites"), |group, (ix, name)| {
            group.button(SidebarMenuButton::new(("favorite", ix), *name).icon(FILE))
        });
        let workspaces = WORKSPACES.iter().enumerate().fold(SidebarGroup::new().label("Workspaces"), |group, (ix, (name, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("workspace", ix), *name).icon(FOLDER).collapsible(false),
                |row, (page_ix, page)| row.item(SidebarMenuButton::new(("workspace-page", ix * 10 + page_ix), *page)),
            );
            group.button(row)
        });

        let left = Sidebar::new("left", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(SidebarMenuButton::new("team", "Acme Inc").icon(COMMAND).trailing(svg().data(CHEVRON_DOWN).size(px(16.0))))
            .group(quick)
            .group(favorites)
            .group(workspaces)
            .footer(SidebarMenuButton::new("calendar-nav", "Calendar").icon(CALENDAR))
            .footer(SidebarMenuButton::new("settings", "Settings").icon(SETTINGS_2))
            .footer(SidebarMenuButton::new("trash", "Trash").icon(TRASH_2))
            .footer(SidebarMenuButton::new("help", "Help").icon(CIRCLE_HELP));

        // A month calendar, then the calendars to show, each group folding away.
        let calendar = div().flex().justify_center().child(
            Calendar::new("calendar", self.month)
                .today(Some(TODAY))
                .selected(self.date)
                .on_select(cx.listener(|this, date: &CivilDate, _, cx| {
                    this.date = Some(*date);
                    cx.notify();
                }))
                .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                    this.month = *month;
                    cx.notify();
                })),
        );
        let mut flat = 0;
        let mut groups = Vec::new();
        for (group_ix, (name, calendars)) in CALENDARS.iter().enumerate() {
            let mut group = SidebarGroup::new().label(*name).collapsible(group_ix == 0);
            for calendar in calendars.iter() {
                let n = flat;
                flat += 1;
                group = group.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.0))
                        .px_2()
                        .text_sm()
                        .child(Checkbox::new(("calendar-check", n), self.checked[n]).on_toggle(cx.listener(move |this, on: &bool, _, cx| {
                            this.checked[n] = *on;
                            cx.notify();
                        })))
                        .child(*calendar),
                );
            }
            groups.push(group);
        }

        let mut right = Sidebar::new("right", false)
            .side(SidebarSide::Right)
            .header_child(account(false, cx))
            .group(SidebarGroup::new().child(calendar));
        for group in groups {
            right = right.group(group);
        }
        let right = right.footer(SidebarMenuButton::new("new-calendar", "New Calendar").icon(PLUS));

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let theme = cx.theme();
        let (bg, fg) = (theme.background, theme.foreground);
        div()
            .size_full()
            .flex()
            .bg(bg)
            .text_color(fg)
            .child(left)
            .child(page(trigger, &["Workspaces", FAVORITES[0]], cx))
            .child(right)
    }
}

/// The signed-in account at the foot of the sidebar, opening the account menu.
fn account(collapsed: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, muted_fg) = (theme.accent, theme.muted_foreground);
    div()
        .id("account")
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(move |style| style.bg(accent))
        .map(|this| if collapsed { this.size(px(32.0)) } else { this.w_full().h(px(48.0)).p_2() })
        .child(Avatar::new("AL").size(AvatarSize::Custom(px(32.0))))
        .when(!collapsed, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .text_sm()
                    .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child("Ada Lovelace"))
                    .child(div().truncate().text_xs().text_color(muted_fg).child("ada@example.com")),
            )
            .child(svg().data(CHEVRONS_UP_DOWN).flex_none().size(px(16.0)).text_color(muted_fg))
        })
}

/// The page beside the sidebar: a header with the sidebar toggle and a breadcrumb, over
/// placeholder content.
fn page(trigger: impl IntoElement, trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border) = (theme.muted, theme.border);
    let tile = move || div().rounded(px(12.0)).bg(muted.opacity(0.5));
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
                .gap_2()
                .h(px(64.0))
                .px_4()
                .border_b_1()
                .border_color(border)
                .child(trigger)
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(trail.iter().fold(Breadcrumb::new("trail"), |crumbs, item| crumbs.item(item.to_string()))),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(div().flex().gap_4().children((0..3).map(move |_| tile().flex_1().h(px(180.0)))))
                .child(tile().flex_1()),
        )
}
