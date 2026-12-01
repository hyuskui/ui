//! sidebar-15
//!
//! A left and right sidebar
//! @order 15

use gpui::{div, img, prelude::*, px, svg, App, Context, Div, FontWeight, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarSide, SidebarTrigger};
use crate::icons::{BLOCKS, CHECK, ELLIPSIS, CALENDAR, CHEVRONS_UP_DOWN, CHEVRON_DOWN, CIRCLE_HELP, COMMAND, FILE, FOLDER, HOUSE, INBOX, PLUS, SEARCH, SETTINGS_2, SPARKLES, TRASH_2};

const FAVORITES: [&str; 10] = [
    "Project Management & Task Tracking",
    "Family Recipe Collection & Meal Planning",
    "Fitness Tracker & Workout Routines",
    "Book Notes & Reading List",
    "Sustainable Gardening Tips & Plant Care",
    "Language Learning Progress & Resources",
    "Home Renovation Ideas & Budget Tracker",
    "Personal Finance & Investment Portfolio",
    "Movie & TV Show Watchlist with Reviews",
    "Daily Habit Tracker & Goal Setting",
];
const WORKSPACES: [(&str, &[&str]); 5] = [
    ("Personal Life Management", &["Daily Journal & Reflection", "Health & Wellness Tracker", "Personal Growth & Learning Goals"]),
    ("Professional Development", &["Career Objectives & Milestones", "Skill Acquisition & Training Log", "Networking Contacts & Events"]),
    ("Creative Projects", &["Writing Ideas & Story Outlines", "Art & Design Portfolio", "Music Composition & Practice Log"]),
    ("Home Management", &["Household Budget & Expense Tracking", "Home Maintenance Schedule & Tasks", "Family Calendar & Event Planning"]),
    ("Travel & Adventure", &["Trip Planning & Itineraries", "Travel Bucket List & Inspiration", "Travel Journal & Photo Gallery"]),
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
        Self { collapsed: false, month: TODAY, date: Some(TODAY), checked: [true, true, false, true, true, true, true, false] }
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
        })
        .button(SidebarMenuButton::new("more-favorites", "More").icon(ELLIPSIS).dimmed());
        let workspaces = WORKSPACES.iter().enumerate().fold(SidebarGroup::new().label("Workspaces"), |group, (ix, (name, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("workspace", ix), *name).icon(FOLDER).collapsible(false),
                |row, (page_ix, page)| row.item(SidebarMenuButton::new(("workspace-page", ix * 10 + page_ix), *page)),
            );
            group.button(row)
        })
        .button(SidebarMenuButton::new("more-workspaces", "More").icon(ELLIPSIS).dimmed());

        let left = Sidebar::new("left", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(SidebarMenuButton::new("team", "Acme Inc").icon(COMMAND).trailing(svg().data(CHEVRON_DOWN).size(px(16.0))))
            .group(quick)
            .group(favorites)
            .group(workspaces)
            .group(
                SidebarGroup::new()
                    .pinned_bottom()
                    .button(SidebarMenuButton::new("calendar-nav", "Calendar").icon(CALENDAR))
                    .button(SidebarMenuButton::new("settings", "Settings").icon(SETTINGS_2))
                    .button(SidebarMenuButton::new("templates", "Templates").icon(BLOCKS))
                    .button(SidebarMenuButton::new("trash", "Trash").icon(TRASH_2))
                    .button(SidebarMenuButton::new("help", "Help").icon(CIRCLE_HELP)),
            );

        // A month calendar, then the calendars to show, each group folding away.
        let calendar = div().flex().justify_center().child(
            Calendar::new("calendar", self.month)
                // new-york-v4's calendar: 12px padding, and the block widens its cells to 33px.
                .cell_size(px(33.0))
                .padding(px(12.0))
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
        let theme = cx.theme().clone();
        let mut flat = 0;
        let mut right = Sidebar::new("right", false).style(SidebarStyle::NewYork)
            .side(SidebarSide::Right)
            .header_border(true)
            .header_child(account(cx))
            .group(SidebarGroup::new().child(calendar))
            .group(SidebarGroup::separator());
        // The calendars to show, each group folding away; the first two of each are on.
        for (group_ix, (name, calendars)) in CALENDARS.iter().enumerate() {
            let mut group = SidebarGroup::new().label(*name).collapsible(group_ix == 0).compact();
            for calendar in calendars.iter() {
                let n = flat;
                flat += 1;
                let on = self.checked[n];
                let check = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(16.0))
                    .rounded(theme.radius - px(4.0))
                    .border_1()
                    .border_color(if on { theme.primary } else { theme.border })
                    .when(on, |this| this.bg(theme.primary))
                    .when(on, |this| this.child(svg().data(CHECK).size(px(12.0)).text_color(theme.primary_foreground)));
                let accent = theme.accent;
                group = group.child(
                    div()
                        .id(("calendar", n))
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.0))
                        .p_2()
                        .rounded(theme.radius - px(2.0))
                        .text_sm()
                        .cursor_pointer()
                        .hover(move |style| style.bg(accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.checked[n] = !this.checked[n];
                            cx.notify();
                        }))
                        .child(check)
                        .child(*calendar),
                );
            }
            right = right.group(group).group(SidebarGroup::separator());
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

/// shadcn's sample user; its GitHub avatar stands in for `/avatars/shadcn.jpg`.
const USER: (&str, &str, &str) = ("shadcn", "m@example.com", "https://avatars.githubusercontent.com/u/124599?v=4");

/// The signed-in account in the header: a large menu button with a `rounded-lg` avatar, two
/// lines of `text-sm leading-tight` and a chevrons-up-down.
fn account(cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, fg, muted, radius) = (theme.accent, theme.foreground, theme.muted, theme.radius);
    div()
        .id("account")
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .w_full()
        .h(px(48.0))
        .p_2()
        .rounded(radius - px(2.0))
        .text_sm()
        .cursor_pointer()
        .hover(move |style| style.bg(accent))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(32.0))
                .rounded(radius)
                .bg(muted)
                .child(img(USER.2).size_full().rounded(radius).with_fallback(|| div().child("CN").into_any_element())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .line_height(px(17.5))
                .child(div().truncate().font_weight(FontWeight::MEDIUM).child(USER.0))
                .child(div().truncate().text_xs().line_height(px(15.0)).child(USER.1)),
        )
        .child(svg().data(CHEVRONS_UP_DOWN).flex_none().size(px(16.0)).text_color(fg))
}

/// The page between the sidebars: a 56px header with the toggle and the page's name, over
/// two centered placeholders (`max-w-3xl`).
fn page(trigger: impl IntoElement, _trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, radius) = (theme.muted, theme.radius);
    let tile = move || div().w_full().max_w(px(768.0)).rounded(radius + px(4.0)).bg(muted.opacity(0.5));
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
                .h(px(56.0))
                .px_3()
                .child(trigger)
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(Breadcrumb::new("trail").item("Project Management & Task Tracking")),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .p_4()
                .child(tile().flex_none().h(px(96.0)))
                .child(tile().flex_1()),
        )
}
