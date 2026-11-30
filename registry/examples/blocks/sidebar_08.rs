//! sidebar-08
//!
//! An inset sidebar with secondary navigation
//! @order 8

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::{Align, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarGroup, SidebarInset, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger, SidebarVariant};
use crate::icons::{BELL, BOOK_OPEN, BOT, CHART_PIE, CHEVRONS_UP_DOWN, COMMAND, ELLIPSIS, FRAME, LIFE_BUOY, MAP, SEND, SETTINGS_2, SPARKLES, SQUARE_TERMINAL};

/// The main navigation: a section with its icon and pages.
const PLATFORM: [(&str, &[u8], &[&str]); 4] = [
    ("Playground", SQUARE_TERMINAL, &["History", "Starred", "Settings"]),
    ("Models", BOT, &["Genesis", "Explorer", "Quantum"]),
    ("Documentation", BOOK_OPEN, &["Introduction", "Get Started", "Tutorials", "Changelog"]),
    ("Settings", SETTINGS_2, &["General", "Team", "Billing", "Limits"]),
];
const PROJECTS: [(&str, &[u8]); 3] = [("Design Engineering", FRAME), ("Sales & Marketing", CHART_PIE), ("Travel", MAP)];

#[derive(Default)]
pub struct Sidebar08 {
    collapsed: bool,
    account_open: bool,
}

impl Render for Sidebar08 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let collapsed = self.collapsed;
        let platform = PLATFORM.iter().enumerate().fold(SidebarGroup::new().label("Platform"), |group, (ix, (name, icon, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("platform", ix), *name).icon(icon).collapsible(ix == 0),
                |row, (page_ix, page)| row.item(SidebarMenuButton::new(("platform-page", ix * 10 + page_ix), *page)),
            );
            group.button(row)
        });
        let projects = PROJECTS
            .iter()
            .enumerate()
            .fold(SidebarGroup::new().label("Projects"), |group, (ix, (name, icon))| {
                group.button(SidebarMenuButton::new(("project", ix), *name).icon(icon))
            })
            .button(SidebarMenuButton::new("more-projects", "More").icon(ELLIPSIS));

        let account = DropdownMenu::new("account-menu", self.account_open)
            .full_width(true)
            .side(Side::Right)
            .align(Align::End)
            .width(px(224.0))
            .trigger(account(collapsed, cx))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.account_open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Upgrade to Pro").icon(svg().data(SPARKLES).size(px(16.0))))
            .separator()
            .item(MenuItem::new("Account"))
            .item(MenuItem::new("Billing"))
            .item(MenuItem::new("Notifications").icon(svg().data(BELL).size(px(16.0))))
            .separator()
            .item(MenuItem::new("Log out"));

        // Inset: the sidebar sits on its own color, and the page floats beside it.
        let sidebar = Sidebar::new("sidebar", collapsed)
            .variant(SidebarVariant::Inset)
            .header(
                SidebarMenuButton::new("company", "Acme Inc")
                    .icon(COMMAND)
                    .description("Enterprise")
                    .size(SidebarMenuButtonSize::Lg),
            )
            .group(platform)
            .group(projects)
            .footer(SidebarMenuButton::new("support", "Support").icon(LIFE_BUOY))
            .footer(SidebarMenuButton::new("feedback", "Feedback").icon(SEND))
            .footer_child(account);

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let theme = cx.theme();
        let (bg, fg, sidebar_bg) = (theme.background, theme.foreground, theme.muted.opacity(0.5));
        div().size_full().bg(bg).text_color(fg).child(
            div()
                .size_full()
                .flex()
                .bg(sidebar_bg)
                .child(sidebar)
                .child(SidebarInset::new().child(page(trigger, &["Platform", "Playground"], cx))),
        )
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
