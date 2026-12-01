//! sidebar-14
//!
//! A sidebar on the right
//! @order 14

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarSide, SidebarTrigger};

/// The docs navigation: sections, each with its pages.
const NAV: [(&str, &[&str]); 5] = [
    ("Getting Started", &["Installation", "Project Structure"]),
    (
        "Build Your Application",
        &[
            "Routing",
            "Data Fetching",
            "Rendering",
            "Caching",
            "Styling",
            "Optimizing",
            "Configuring",
            "Testing",
            "Authentication",
            "Deploying",
            "Upgrading",
            "Examples",
        ],
    ),
    ("API Reference", &["Components", "File Conventions", "Functions", "next.config.js Options", "CLI", "Edge Runtime"]),
    ("Architecture", &["Accessibility", "Fast Refresh", "Next.js Compiler", "Supported Browsers", "Turbopack"]),
    ("Community", &["Contribution Guide"]),
];
/// The page the preview is on.
const CURRENT: &str = "Data Fetching";

#[derive(Default)]
pub struct Sidebar14 {
    collapsed: bool,
}

impl Render for Sidebar14 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A table of contents on the right: each section with its pages under it.
        let contents = NAV.iter().enumerate().fold(SidebarGroup::new().label("Table of Contents"), |group, (section_ix, (section, pages))| {
            let row = pages.iter().enumerate().fold(SidebarMenuButton::new(("section", section_ix), *section).medium(), |row, (ix, page)| {
                row.item(SidebarMenuButton::new(("page", section_ix * 100 + ix), *page).active(*page == CURRENT))
            });
            group.button(row)
        });
        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .side(SidebarSide::Right)
            .group(contents);

        let trigger = SidebarTrigger::new("toggle").side(SidebarSide::Right).on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let theme = cx.theme();
        let (bg, fg, muted, border) = (theme.background, theme.foreground, theme.muted, theme.border);
        let radius = theme.radius;
        let tile = move || div().rounded(radius + px(4.0)).bg(muted.opacity(0.5));

        // The page comes first, with the toggle at the right end of its header.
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
                    .h(px(64.0))
                    .px_4()
                    .border_b_1()
                    .border_color(border)
                    .child(Breadcrumb::new("trail").item("Build Your Application").item(CURRENT))
                    .child(div().ml_auto().mr(px(-4.0)).child(trigger)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_4()
                    .child(div().flex().gap_4().children((0..3).map(move |_| div().flex_1().child(tile().w_full().aspect_ratio(16.0 / 9.0)))))
                    .child(tile().flex_1()),
            );

        div().size_full().flex().bg(bg).text_color(fg).child(main).child(sidebar)
    }
}
