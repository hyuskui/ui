//! sidebar-01
//!
//! A simple sidebar with navigation grouped by section
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, SharedString, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{CHEVRONS_UP_DOWN, GALLERY_VERTICAL_END, SEARCH};

/// The docs navigation: sections, each with its pages.
const NAV: [(&str, &[&str]); 4] = [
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
];
/// The page the preview is on.
const CURRENT: &str = "Data Fetching";
const VERSIONS: [&str; 3] = ["1.0.1", "1.1.0-alpha", "2.0.0-beta1"];

#[derive(Default)]
pub struct Sidebar01 {
    collapsed: bool,
    version: usize,
    versions_open: bool,
}

impl Render for Sidebar01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The version switcher: the header row opens a menu of releases.
        let version = self.version;
        let versions = VERSIONS.iter().enumerate().fold(
            DropdownMenu::new("versions", self.versions_open)
                .full_width(true)
                .width(px(239.0))
                .trigger(switcher("version", format!("v{}", VERSIONS[version]).into(), cx))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.versions_open = *open;
                    cx.notify();
                })),
            |menu, (ix, v)| {
                menu.item(MenuItem::new(format!("v{v}")).checked(ix == version).on_select(cx.listener(move |this, _, _, cx| {
                    this.version = ix;
                    this.versions_open = false;
                    cx.notify();
                })))
            },
        );

        let mut sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header_child(versions)
            .header_child(search(window, cx));
        for (section_ix, (section, pages)) in NAV.iter().enumerate() {
            let group = pages.iter().enumerate().fold(SidebarGroup::new().label(*section), |group, (ix, page)| {
                group.button(SidebarMenuButton::new(("page", section_ix * 100 + ix), *page).active(*page == CURRENT))
            });
            sidebar = sidebar.group(group);
        }

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let theme = cx.theme();
        let (bg, fg) = (theme.background, theme.foreground);
        div().size_full().flex().bg(bg).text_color(fg).child(sidebar).child(page(trigger, cx))
    }
}

/// The version switcher's row: a large menu button with the docs logo, the name over the
/// selected version (`leading-none`, 2px apart) and a chevrons-up-down at the end.
fn switcher(id: &'static str, version: SharedString, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, primary, primary_fg, fg, radius) =
        (theme.accent, theme.primary, theme.primary_foreground, theme.foreground, theme.radius);
    div()
        .id(id)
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
                .child(version),
        )
        .child(svg().data(CHEVRONS_UP_DOWN).flex_none().ml_auto().size(px(16.0)).text_color(fg))
}

/// shadcn's SearchForm: a 32px sidebar input with a search icon, inset like a group.
fn search(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("search", cx, |_, cx| TextInput::new(cx).placeholder("Search the docs...").bare());
    let theme = cx.theme();
    div().px_2().child(
        div()
            .relative()
            .flex()
            .items_center()
            .h(px(32.0))
            .pl(px(32.0))
            .pr_3()
            .rounded(theme.radius - px(2.0))
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .text_sm()
            .child(
                svg()
                    .data(SEARCH)
                    .absolute()
                    .left(px(7.0))
                    .size(px(16.0))
                    .text_color(theme.foreground.opacity(0.5)),
            )
            .child(div().flex_1().child(input)),
    )
}

/// The page beside the sidebar: a bordered header with the sidebar toggle and a breadcrumb,
/// over placeholder content.
fn page(trigger: impl IntoElement, cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border, radius) = (theme.muted, theme.border, theme.radius);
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
                .border_b_1()
                .border_color(border)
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
                .child(div().flex().gap_4().children((0..3).map(move |_| div().flex_1().child(tile().w_full().aspect_ratio(16.0 / 9.0)))))
                .child(tile().flex_1()),
        )
}
