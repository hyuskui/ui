//! sidebar-10
//!
//! A sidebar in a popover
//! @order 10

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window, App};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::popover::{Align, Popover, Side};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem, MenuStyle};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{AUDIO_WAVEFORM, BLOCKS, CALENDAR, CHEVRON_DOWN, CIRCLE_HELP, COMMAND, ELLIPSIS, HOUSE, INBOX, PLUS, SEARCH, SETTINGS_2, SPARKLES, STAR, TRASH_2, ARROW_UP_RIGHT, LINK, STAR_OFF};

const FAVORITES: [(&str, &str); 10] = [
    ("📊", "Project Management & Task Tracking"),
    ("🍳", "Family Recipe Collection & Meal Planning"),
    ("💪", "Fitness Tracker & Workout Routines"),
    ("📚", "Book Notes & Reading List"),
    ("🌱", "Sustainable Gardening Tips & Plant Care"),
    ("🗣️", "Language Learning Progress & Resources"),
    ("🏠", "Home Renovation Ideas & Budget Tracker"),
    ("💰", "Personal Finance & Investment Portfolio"),
    ("🎬", "Movie & TV Show Watchlist with Reviews"),
    ("✅", "Daily Habit Tracker & Goal Setting"),
];
/// (emoji, name, pages as (emoji, name)).
const WORKSPACES: [(&str, &str, &[(&str, &str)]); 5] = [
    ("🏠", "Personal Life Management", &[("📔", "Daily Journal & Reflection"), ("🍏", "Health & Wellness Tracker"), ("🌟", "Personal Growth & Learning Goals")]),
    ("💼", "Professional Development", &[("🎯", "Career Objectives & Milestones"), ("🧠", "Skill Acquisition & Training Log"), ("🤝", "Networking Contacts & Events")]),
    ("🎨", "Creative Projects", &[("✍️", "Writing Ideas & Story Outlines"), ("🖼️", "Art & Design Portfolio"), ("🎵", "Music Composition & Practice Log")]),
    ("🏡", "Home Management", &[("💰", "Household Budget & Expense Tracking"), ("🔧", "Home Maintenance Schedule & Tasks"), ("📅", "Family Calendar & Event Planning")]),
    ("🧳", "Travel & Adventure", &[("🗺️", "Trip Planning & Itineraries"), ("🌎", "Travel Bucket List & Inspiration"), ("📸", "Travel Journal & Photo Gallery")]),
];
/// The teams the switcher offers: name and logo.
const TEAMS: [(&str, &[u8]); 3] = [("Acme Inc", COMMAND), ("Acme Corp.", AUDIO_WAVEFORM), ("Evil Corp.", COMMAND)];

/// The page's actions menu, in groups.
const ACTIONS: [&[&str]; 4] = [
    &["Customize Page", "Turn into wiki"],
    &["Copy Link", "Duplicate", "Move to", "Move to Trash"],
    &["Undo", "View analytics", "Version History", "Notifications"],
    &["Import", "Export"],
];

pub struct Sidebar10 {
    collapsed: bool,
    team: usize,
    teams_open: bool,
    starred: bool,
    actions_open: bool,
    /// Which favorite's "…" menu is open.
    favorite_menu: Option<usize>,
}

impl Default for Sidebar10 {
    /// Like shadcn's block, the page's actions menu starts open.
    fn default() -> Self {
        Self { collapsed: false, team: 0, teams_open: false, starred: false, actions_open: true, favorite_menu: None }
    }
}

impl Render for Sidebar10 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Notion-style navigation: quick actions, favorites, workspaces, and settings below.
        // shadcn's NavMain sits in the header, under the team switcher.
        let quick = [
            SidebarMenuButton::new("search-nav", "Search").icon(SEARCH),
            SidebarMenuButton::new("ask-ai", "Ask AI").icon(SPARKLES),
            SidebarMenuButton::new("home", "Home").icon(HOUSE).active(true),
            SidebarMenuButton::new("inbox", "Inbox").icon(INBOX),
        ];
        let favorites = FAVORITES.iter().enumerate().fold(SidebarGroup::new().label("Favorites"), |group, (ix, (emoji, name))| {
            // shadcn's hover-only "more" action, which opens the favorite's menu.
            let open = self.favorite_menu == Some(ix);
            let on_open_change = cx.listener(move |this, open: &bool, _, cx| {
                this.favorite_menu = open.then_some(ix);
                cx.notify();
            });
            let muted = cx.theme().muted_foreground;
            group.button(
                SidebarMenuButton::new(("favorite", ix), *name)
                    .emoji(*emoji)
                    .hover_action(ELLIPSIS)
                    .action_menu(open, move |action| favorite_menu(ix, open, action, muted, on_open_change).into_any_element()),
            )
        })
        .button(SidebarMenuButton::new("more-favorites", "More").icon(ELLIPSIS).dimmed());
        let workspaces = WORKSPACES.iter().enumerate().fold(SidebarGroup::new().label("Workspaces"), |group, (ix, (emoji, name, pages))| {
            let row = pages.iter().enumerate().fold(
                // shadcn's workspace row: a chevron over the emoji opens the pages, and a "+"
                // sits at the end. Both show only while the row is hovered.
                SidebarMenuButton::new(("workspace", ix), *name).emoji(*emoji).collapsible(false).chevron_action().hover_action(PLUS),
                |row, (page_ix, (page_emoji, page))| row.item(SidebarMenuButton::new(("workspace-page", ix * 10 + page_ix), *page).emoji(*page_emoji)),
            );
            group.button(row)
        })
        .button(SidebarMenuButton::new("more-workspaces", "More").icon(ELLIPSIS).dimmed());

        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header_lead({
                let view = cx.entity().downgrade();
                team_switcher(
                    self.team,
                    self.teams_open,
                    cx.listener(|this, open: &bool, _, cx| {
                        this.teams_open = *open;
                        cx.notify();
                    }),
                    move |ix, _, cx| {
                        view.update(cx, |this, cx| {
                            this.team = ix;
                            this.teams_open = false;
                            cx.notify();
                        })
                        .ok();
                    },
                    cx,
                )
            })
            .map(|sidebar| quick.into_iter().fold(sidebar, |sidebar, button| sidebar.header(button)))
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
                    .child(Breadcrumb::new("trail").item(FAVORITES[0].1))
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

/// shadcn's team switcher for these blocks: a fit-width row with a 20px primary tile, the team's
/// name and a faint chevron, opening a menu of teams under it.
fn team_switcher(
    team: usize,
    open: bool,
    on_open_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_select: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> DropdownMenu {
    let theme = cx.theme();
    let (name, logo) = TEAMS[team];
    let accent = theme.accent;
    let trigger = div()
        .id("team")
        .flex()
        .items_center()
        .gap_2()
        // `w-fit px-1.5` on a 32px row.
        .h(px(32.0))
        .px(px(6.0))
        .rounded(theme.radius_md())
        .text_sm()
        .cursor_pointer()
        // The open menu takes the pointer, as Radix's modal menu does, so the trigger shows
        // no hover fill while it is up.
        .when(!open, |this| this.hover(move |style| style.bg(accent)))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(20.0))
                .rounded(theme.radius_md())
                .bg(theme.primary)
                .child(svg().data(logo).size(px(12.0)).text_color(theme.primary_foreground)),
        )
        .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
        .child(svg().data(CHEVRON_DOWN).flex_none().size(px(16.0)).text_color(theme.foreground.opacity(0.5)));
    let logo_box = |logo: &'static [u8], radius, background| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(24.0))
            .rounded(radius)
            .border_1()
            .border_color(theme.border)
            .when_some(background, |this, background| this.bg(background))
            .child(svg().data(logo).size(px(16.0)).text_color(theme.foreground))
    };
    TEAMS
        .iter()
        .enumerate()
        .fold(
            DropdownMenu::new("teams", open)
                .style(MenuStyle::NewYork)
                .side(Side::Bottom)
                .align(Align::Start)
                .width(px(256.0))
                .label("Teams")
                .trigger(trigger)
                .on_open_change(on_open_change),
            |menu, (ix, (name, logo))| {
                let on_select = on_select.clone();
                // `rounded-xs` around each team's logo.
                menu.item(
                    MenuItem::new(*name)
                        .icon(logo_box(logo, px(2.0), None))
                        // `gap-2 p-2`: the 24px logo box makes 40px rows.
                        .padding(px(8.0))
                        .gap(px(8.0))
                        .shortcut(format!("⌘{}", ix + 1))
                        .on_select(move |_, window, cx| on_select(ix, window, cx)),
                )
            },
        )
        .separator()
        .item(
            MenuItem::new("Add team")
                .icon(logo_box(PLUS, theme.radius_md(), Some(theme.background)))
                .padding(px(8.0))
                .gap(px(8.0))
                .muted(true),
        )
}

/// shadcn's favorite menu: a 224px menu to the right of the "…", with muted icons.
fn favorite_menu(
    ix: usize,
    open: bool,
    trigger: gpui::AnyElement,
    muted: gpui::Hsla,
    on_open_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> DropdownMenu {
    let item = |label: &'static str, icon: &'static [u8]| {
        MenuItem::new(label).icon(svg().data(icon).size(px(16.0)).text_color(muted))
    };
    DropdownMenu::new(("favorite-menu", ix), open)
        // new-york-v4's `px-2 py-1.5` rows, 32px tall.
        .style(MenuStyle::NewYork)
        .side(Side::Right)
        .align(Align::Start)
        .width(px(224.0))
        .trigger(trigger)
        .on_open_change(on_open_change)
        .item(item("Remove from Favorites", STAR_OFF))
        .separator()
        .item(item("Copy Link", LINK))
        .item(item("Open in New Tab", ARROW_UP_RIGHT))
        .separator()
        .item(item("Delete", TRASH_2))
}
