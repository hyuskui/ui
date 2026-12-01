//! sidebar-10
//!
//! A sidebar in a popover
//! @order 10

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::popover::{Align, Popover, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{BLOCKS, CALENDAR, CHEVRON_DOWN, CIRCLE_HELP, COMMAND, ELLIPSIS, FILE, FOLDER, HOUSE, INBOX, SEARCH, SETTINGS_2, SPARKLES, STAR, TRASH_2};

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

/// The page's actions menu, in groups.
const ACTIONS: [&[&str]; 4] = [
    &["Customize Page", "Turn into wiki"],
    &["Copy Link", "Duplicate", "Move to", "Move to Trash"],
    &["Undo", "View analytics", "Version History", "Notifications"],
    &["Import", "Export"],
];

pub struct Sidebar10 {
    collapsed: bool,
    starred: bool,
    actions_open: bool,
}

impl Default for Sidebar10 {
    /// Like shadcn's block, the page's actions menu starts open.
    fn default() -> Self {
        Self { collapsed: false, starred: false, actions_open: true }
    }
}

impl Render for Sidebar10 {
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

        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(SidebarMenuButton::new("team", "Acme Inc").icon(COMMAND).trailing(svg().data(CHEVRON_DOWN).size(px(16.0))))
            .group(quick)
            .group(favorites)
            .group(workspaces)
            .group(
                SidebarGroup::new()
                    .pinned_bottom()
                    .button(SidebarMenuButton::new("calendar", "Calendar").icon(CALENDAR))
                    .button(SidebarMenuButton::new("settings", "Settings").icon(SETTINGS_2))
                    .button(SidebarMenuButton::new("templates", "Templates").icon(BLOCKS))
                    .button(SidebarMenuButton::new("trash", "Trash").icon(TRASH_2))
                    .button(SidebarMenuButton::new("help", "Help").icon(CIRCLE_HELP)),
            );

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let star = div()
            .id("star")
            .flex()
            .items_center()
            .justify_center()
            .size(px(28.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.starred = !this.starred;
                cx.notify();
            }));
        let theme = cx.theme().clone();
        let accent = theme.accent;
        let star = star
            .hover(move |style| style.bg(accent))
            .child(svg().data(STAR).size(px(16.0)).text_color(if self.starred { theme.ring } else { theme.foreground }));

        // The page's actions, in a popover from the "more" button.
        let groups = ACTIONS.iter().enumerate().map(|(ix, items)| {
            div()
                .flex()
                .flex_col()
                .p_1()
                .when(ix > 0, |this| this.border_t_1().border_color(theme.border))
                .children(items.iter().map(|item| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(32.0))
                        .px_2()
                        .rounded(px(4.0))
                        .text_sm()
                        .hover(move |style| style.bg(accent))
                        .child(*item)
                }))
        });
        let actions = Popover::new("actions", self.actions_open)
            .side(Side::Bottom)
            .align(Align::End)
            .padded(false)
            .width(px(224.0))
            .trigger(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(accent))
                    .when(self.actions_open, |this| this.bg(theme.accent))
                    .child(svg().data(ELLIPSIS).size(px(16.0)).text_color(theme.foreground)),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.actions_open = *open;
                cx.notify();
            }))
            .child(div().flex().flex_col().children(groups));

        let tile = |height: f32| div().w_full().h(px(height)).rounded(px(12.0)).bg(theme.muted.opacity(0.5));
        let main = div()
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
                    .child(div().h(px(16.0)).child(Separator::vertical()))
                    .child(Breadcrumb::new("trail").item(FAVORITES[0]))
                    .child(
                        div()
                            .ml_auto()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .child(div().text_color(theme.muted_foreground).font_weight(FontWeight::MEDIUM).child("Edit Oct 08"))
                            .child(star)
                            .child(actions),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .px_4()
                    .py_10()
                    .child(div().flex().flex_col().gap_4().w_full().max_w(px(768.0)).mx_auto().child(tile(96.0)).child(tile(420.0))),
            );

        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(sidebar)
            .child(main)
    }
}
