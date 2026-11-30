//! sidebar-10
//!
//! A sidebar in a popover
//! @order 10

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::popover::{Align, Popover, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const COMMAND: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/></svg>"#;
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;
const SPARKLES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/></svg>"#;
const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const INBOX: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"#;
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;
const FOLDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"#;
const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></svg>"#;
const BLOCKS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="7" x="14" y="3" rx="1"/><path d="M10 21V8a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-5a1 1 0 0 0-1-1H3"/></svg>"#;
const TRASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>"#;
const HELP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#;
const STAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>"#;
const MORE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;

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

/// The page's actions menu, in groups.
const ACTIONS: [&[&str]; 4] = [
    &["Customize Page", "Turn into wiki"],
    &["Copy Link", "Duplicate", "Move to", "Move to Trash"],
    &["Undo", "View analytics", "Version History", "Notifications"],
    &["Import", "Export"],
];

#[derive(Default)]
pub struct Sidebar10 {
    collapsed: bool,
    starred: bool,
    actions_open: bool,
}

impl Render for Sidebar10 {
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

        let sidebar = Sidebar::new("sidebar", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(SidebarMenuButton::new("team", "Acme Inc").icon(COMMAND).trailing(svg().data(CHEVRON_DOWN).size(px(16.0))))
            .group(quick)
            .group(favorites)
            .group(workspaces)
            .footer(SidebarMenuButton::new("calendar", "Calendar").icon(CALENDAR))
            .footer(SidebarMenuButton::new("settings", "Settings").icon(SETTINGS))
            .footer(SidebarMenuButton::new("templates", "Templates").icon(BLOCKS))
            .footer(SidebarMenuButton::new("trash", "Trash").icon(TRASH))
            .footer(SidebarMenuButton::new("help", "Help").icon(HELP));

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
                    .child(svg().data(MORE).size(px(16.0)).text_color(theme.foreground)),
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
                            .child(div().text_color(theme.muted_foreground).font_weight(FontWeight::MEDIUM).child("Edited Oct 08"))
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
