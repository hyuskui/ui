//! sidebar-04
//!
//! A floating sidebar with submenus
//! @order 4

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, 
    Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger, SidebarVariant,
};
use crate::icons::GALLERY_VERTICAL_END;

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
pub struct Sidebar04 {
    collapsed: bool,
}

impl Render for Sidebar04 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // One row per section, with its pages in a submenu under it.
        let menu = NAV.iter().enumerate().fold(SidebarGroup::new().menu_gap(px(8.0)), |group, (section_ix, (section, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("section", section_ix), *section).medium().flat_submenu(),
                |row, (ix, page)| row.item(SidebarMenuButton::new(("page", section_ix * 100 + ix), *page).active(*page == CURRENT)),
            );
            group.button(row)
        });

        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .variant(SidebarVariant::Floating)
            // shadcn's block sets `--sidebar-width: 19rem`.
            .width(px(304.0))
            .header_child(docs_header(cx))
            .group(menu);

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
            .child(sidebar)
            .child(page(trigger, cx))
    }
}

/// The page beside the sidebar: a header with the sidebar toggle and a breadcrumb, over
/// placeholder content.
fn page(trigger: impl IntoElement, cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border, radius) = (theme.muted, theme.border, theme.radius);
    let _ = border;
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
                .h(px(64.0))
                .px_4()
                .child(div().ml(px(-4.0)).child(trigger))
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(Breadcrumb::new("trail").item("Build Your Application").item(CURRENT)),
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

/// The docs header: a large menu button with the logo tile, the name over the version
/// (`leading-none`, 2px apart).
fn docs_header(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let (accent, primary, primary_fg, fg, radius) =
        (theme.accent, theme.primary, theme.primary_foreground, theme.foreground, theme.radius);
    div()
        .id("docs")
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .w_full()
        .h(px(48.0))
        .p_2()
        .rounded(radius - px(2.0))
        .text_sm()
        .text_color(fg)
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
                .bg(primary)
                .child(svg().data(GALLERY_VERTICAL_END).size(px(16.0)).text_color(primary_fg)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .line_height(px(14.0))
                .child(div().font_weight(FontWeight::MEDIUM).child("Documentation"))
                .child("v1.0.0"),
        )
}
