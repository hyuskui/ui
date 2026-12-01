//! sidebar-07
//!
//! A sidebar that collapses to icons
//! @order 7
//! @featured

use gpui::{div, img, prelude::*, px, svg, App, Context, Div, FontWeight, SharedString, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::{Align, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{
    AUDIO_WAVEFORM, BADGE_CHECK, BELL, BOOK_OPEN, BOT, CHART_PIE, CHEVRONS_UP_DOWN, COMMAND, CREDIT_CARD,
    ELLIPSIS, FRAME, GALLERY_VERTICAL_END, LOG_OUT, MAP, PLUS, SETTINGS_2, SPARKLES, SQUARE_TERMINAL,
};

/// The teams the switcher offers: name, logo and plan.
const TEAMS: [(&str, &[u8], &str); 3] =
    [("Acme Inc", GALLERY_VERTICAL_END, "Enterprise"), ("Acme Corp.", AUDIO_WAVEFORM, "Startup"), ("Evil Corp.", COMMAND, "Free")];
/// The main navigation: a section with its icon and pages. The first starts open.
const PLATFORM: [(&str, &[u8], &[&str]); 4] = [
    ("Playground", SQUARE_TERMINAL, &["History", "Starred", "Settings"]),
    ("Models", BOT, &["Genesis", "Explorer", "Quantum"]),
    ("Documentation", BOOK_OPEN, &["Introduction", "Get Started", "Tutorials", "Changelog"]),
    ("Settings", SETTINGS_2, &["General", "Team", "Billing", "Limits"]),
];
const PROJECTS: [(&str, &[u8]); 3] = [("Design Engineering", FRAME), ("Sales & Marketing", CHART_PIE), ("Travel", MAP)];
/// shadcn's sample user; its GitHub avatar stands in for `/avatars/shadcn.jpg`.
const USER: (&str, &str, &str) = ("shadcn", "m@example.com", "https://avatars.githubusercontent.com/u/124599?v=4");

#[derive(Default)]
pub struct Sidebar07 {
    collapsed: bool,
    team: usize,
    teams_open: bool,
    account_open: bool,
}

impl Render for Sidebar07 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let collapsed = self.collapsed;
        // The team switcher: the header row opens a menu of teams.
        let team = self.team;
        let (name, logo, plan) = TEAMS[team];
        let teams = TEAMS.iter().enumerate().fold(
            DropdownMenu::new("teams", self.teams_open)
                .full_width(true)
                .side(Side::Right)
                .width(px(239.0))
                .label("Teams")
                .trigger(large_row("team", tile(logo, cx), name.into(), plan.into(), collapsed, cx))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.teams_open = *open;
                    cx.notify();
                })),
            |menu, (ix, (name, logo, _))| {
                menu.item(
                    MenuItem::new(*name)
                        .icon(svg().data(*logo).size(px(14.0)).text_color(cx.theme().foreground))
                        .shortcut(format!("⌘{}", ix + 1))
                        .on_select(cx.listener(move |this, _, _, cx| {
                            this.team = ix;
                            this.teams_open = false;
                            cx.notify();
                        })),
                )
            },
        )
        .separator()
        .item(MenuItem::new("Add team").icon(svg().data(PLUS).size(px(16.0)).text_color(cx.theme().foreground)));

        // Platform: each section opens its pages under it; the first starts open.
        let platform = PLATFORM.iter().enumerate().fold(SidebarGroup::new().label("Platform"), |group, (ix, (name, icon, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("platform", ix), *name).icon(icon).collapsible(ix == 0),
                |row, (page_ix, page)| row.item(SidebarMenuButton::new(("platform-page", ix * 10 + page_ix), *page)),
            );
            group.button(row)
        });
        let mut sidebar = Sidebar::new("sidebar", collapsed).style(SidebarStyle::NewYork).header_child(teams).group(platform);
        // Projects hide on the icon rail.
        if !collapsed {
            let projects = PROJECTS
                .iter()
                .enumerate()
                .fold(SidebarGroup::new().label("Projects"), |group, (ix, (name, icon))| {
                    group.button(SidebarMenuButton::new(("project", ix), *name).icon(icon))
                })
                .button(SidebarMenuButton::new("more-projects", "More").icon(ELLIPSIS).dimmed());
            sidebar = sidebar.group(projects);
        }

        // The account menu at the foot of the sidebar.
        let account = DropdownMenu::new("account-menu", self.account_open)
            .full_width(true)
            .side(Side::Right)
            .align(Align::End)
            .width(px(239.0))
            .trigger(large_row("account", avatar(cx), USER.0.into(), USER.1.into(), collapsed, cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.account_open = *open;
                cx.notify();
            }))
            .label(format!("{} · {}", USER.0, USER.1))
            .separator()
            .item(MenuItem::new("Upgrade to Pro").icon(svg().data(SPARKLES).size(px(16.0)).text_color(cx.theme().foreground)))
            .separator()
            .item(MenuItem::new("Account").icon(svg().data(BADGE_CHECK).size(px(16.0)).text_color(cx.theme().foreground)))
            .item(MenuItem::new("Billing").icon(svg().data(CREDIT_CARD).size(px(16.0)).text_color(cx.theme().foreground)))
            .item(MenuItem::new("Notifications").icon(svg().data(BELL).size(px(16.0)).text_color(cx.theme().foreground)))
            .separator()
            .item(MenuItem::new("Log out").icon(svg().data(LOG_OUT).size(px(16.0)).text_color(cx.theme().foreground)));
        let sidebar = sidebar.footer_child(account);

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let theme = cx.theme();
        let (bg, fg) = (theme.background, theme.foreground);
        div().size_full().flex().bg(bg).text_color(fg).child(sidebar).child(page(trigger, collapsed, cx))
    }
}

/// The team logo on a 32px tile in the primary color.
fn tile(logo: &'static [u8], cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded(theme.radius)
        .bg(theme.primary)
        .child(svg().data(logo).size(px(16.0)).text_color(theme.primary_foreground))
}

/// The user's avatar: a 32px picture with `rounded-lg` corners, initials until it loads.
fn avatar(cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, radius) = (theme.muted, theme.radius);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded(radius)
        .bg(muted)
        .text_sm()
        .child(img(USER.2).size_full().rounded(radius).with_fallback(|| div().child("CN").into_any_element()))
}

/// A large menu button to open a dropdown from: a 32px leading element, two lines of
/// `text-sm leading-tight` (the second `text-xs`) and a chevrons-up-down. On the icon rail
/// only the leading element shows.
fn large_row(id: &'static str, leading: Div, title: SharedString, subtitle: SharedString, collapsed: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, fg, radius) = (theme.accent, theme.foreground, theme.radius);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .rounded(radius - px(2.0))
        .text_sm()
        .text_color(fg)
        .cursor_pointer()
        .hover(move |style| style.bg(accent))
        .map(|this| if collapsed { this.size(px(32.0)) } else { this.w_full().h(px(48.0)).p_2() })
        .child(leading)
        .when(!collapsed, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .line_height(px(17.5))
                    .child(div().truncate().font_weight(FontWeight::MEDIUM).child(title))
                    .child(div().truncate().text_xs().line_height(px(15.0)).child(subtitle)),
            )
            .child(svg().data(CHEVRONS_UP_DOWN).flex_none().size(px(16.0)).text_color(fg))
        })
}

/// The page beside the sidebar: a borderless header with the sidebar toggle and a breadcrumb,
/// 64px tall (48px while the sidebar is on its icons), over placeholder content.
fn page(trigger: impl IntoElement, collapsed: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, radius) = (theme.muted, theme.radius);
    let tile = move || div().rounded(radius + px(4.0)).bg(muted.opacity(0.5));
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
                .h(px(if collapsed { 48.0 } else { 64.0 }))
                .px_4()
                .child(div().ml(px(-4.0)).child(trigger))
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(Breadcrumb::new("trail").item("Build Your Application").item("Data Fetching")),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .pt_0()
                .child(div().flex().gap_4().children((0..3).map(move |_| div().flex_1().child(tile().w_full().aspect_ratio(16.0 / 9.0)))))
                .child(tile().flex_1()),
        )
}
