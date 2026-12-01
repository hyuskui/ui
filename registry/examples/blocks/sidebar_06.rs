//! sidebar-06
//!
//! A sidebar with submenus as dropdowns
//! @order 6

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::button::{Button, ButtonSize, ButtonStyle};
use crate::ui::input::TextInput;
use crate::ui::popover::{Align, Popover, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarTrigger};
use crate::icons::{ELLIPSIS, GALLERY_VERTICAL_END};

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

#[derive(Default)]
pub struct Sidebar06 {
    collapsed: bool,
    /// The section whose menu is open.
    menu: Option<usize>,
}

impl Render for Sidebar06 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (accent, fg, radius) = (theme.accent, theme.foreground, theme.radius);

        // Each section opens its pages in a menu beside the sidebar instead of under it.
        let mut sections = Vec::new();
        for (section_ix, (section, pages)) in NAV.iter().enumerate() {
            let row = div()
                .id(("section", section_ix))
                .flex()
                .items_center()
                .gap_2()
                .h(px(32.0))
                .px_2()
                .rounded(radius - px(2.0))
                .text_sm()
                .cursor_pointer()
                .when(self.menu == Some(section_ix), |this| this.bg(accent))
                .hover(move |style| style.bg(accent))
                .child(div().flex_1().truncate().child(*section))
                .child(svg().data(ELLIPSIS).size(px(16.0)).text_color(fg));
            let items = pages.iter().map(|page| {
                div()
                    .flex()
                    .items_center()
                    .h(px(32.0))
                    .px_2()
                    .rounded(radius - px(4.0))
                    .text_sm()
                    .when(*page == CURRENT, |this| this.bg(accent).font_weight(FontWeight::MEDIUM))
                    .hover(move |style| style.bg(accent))
                    .child(*page)
            });
            sections.push(
                Popover::new(("menu", section_ix), self.menu == Some(section_ix))
                    .side(Side::Right)
                    .align(Align::Start)
                    .padded(false)
                    .full_width(true)
                    .width(px(224.0))
                    .trigger(row)
                    .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                        if *open {
                            this.menu = Some(section_ix);
                        } else if this.menu == Some(section_ix) {
                            this.menu = None;
                        }
                        cx.notify();
                    }))
                    .child(div().flex().flex_col().p_1().children(items)),
            );
        }

        // An opt-in card pinned to the foot of the sidebar: shadcn's Card with `gap-2 py-4
        // shadow-none`, its header and content at 16px sides.
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("Email").bare());
        let newsletter = div().p_1().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .py_4()
                .rounded(radius + px(4.0))
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .px_4()
                        .child(div().text_sm().line_height(px(14.0)).font_weight(FontWeight::SEMIBOLD).child("Subscribe to our newsletter"))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child("Opt-in to receive updates and news about the sidebar."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .px_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .h(px(32.0))
                                .px_3()
                                .rounded(radius - px(2.0))
                                .border_1()
                                .border_color(theme.input)
                                .bg(theme.background)
                                .text_sm()
                                .child(div().flex_1().child(email)),
                        )
                        .child(div().flex().flex_col().child(Button::new("subscribe", "Subscribe").style(ButtonStyle::NewYork).size(ButtonSize::Sm))),
                ),
        );

        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header_child(docs_header(cx))
            // A SidebarMenu of section rows, 4px apart in the new-york style.
            .group(SidebarGroup::new().child(div().flex().flex_col().gap_1().children(sections)))
            .footer_child(newsletter);

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(sidebar)
            .child(page(trigger, cx))
    }
}

/// The page beside the sidebar: a header with the sidebar toggle and a breadcrumb, over
/// placeholder content.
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
                .border_b_1()
                .border_color(border)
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
