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

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const COMMAND: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/></svg>"#;
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const CHEVRONS_UP_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></svg>"#;
const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;
const SPARKLES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/></svg>"#;
const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const INBOX: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"#;
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;
const FOLDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"#;
const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></svg>"#;
const TRASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;
const HELP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#;
const PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;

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
            .button(SidebarMenuButton::new("home", "Home").icon(HOME).active(true))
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
            .footer(SidebarMenuButton::new("settings", "Settings").icon(SETTINGS))
            .footer(SidebarMenuButton::new("trash", "Trash").icon(TRASH))
            .footer(SidebarMenuButton::new("help", "Help").icon(HELP));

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
