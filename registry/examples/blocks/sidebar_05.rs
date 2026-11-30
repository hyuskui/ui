//! sidebar-05
//!
//! A sidebar with collapsible submenus
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Context, Div, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{
    Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger,
};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#;

/// The docs navigation: sections, each with its pages.
const NAV: [(&str, &[&str]); 5] = [
    ("Getting Started", &["Installation", "Project Structure"]),
    (
        "Building Your Application",
        &["Windows", "Views", "Elements", "Styling", "Actions", "Keybindings", "Focus", "Text Input", "Animation", "Async Tasks", "Testing", "Platforms"],
    ),
    ("API Reference", &["App", "Window", "Context", "Entity", "Element", "Styled", "Interactive Elements", "Canvas"]),
    ("Architecture", &["Accessibility", "Rendering", "Layout", "Text System", "WebAssembly"]),
    ("Community", &["Contribution Guide"]),
];
/// The page the preview is on.
const CURRENT: &str = "Elements";

#[derive(Default)]
pub struct Sidebar05 {
    collapsed: bool,
}

impl Render for Sidebar05 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // One row per section, with its pages in a submenu under it.
        let menu = NAV.iter().enumerate().fold(SidebarGroup::new(), |group, (section_ix, (section, pages))| {
            let row = pages.iter().enumerate().fold(
                SidebarMenuButton::new(("section", section_ix), *section)
                .collapsible(section_ix == 1),
                |row, (ix, page)| row.item(SidebarMenuButton::new(("page", section_ix * 100 + ix), *page).active(*page == CURRENT)),
            );
            group.button(row)
        });

        let sidebar = Sidebar::new("sidebar", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(
                SidebarMenuButton::new("docs", "Documentation")
                    .icon(GALLERY)
                    .description("v1.0.0")
                    .size(SidebarMenuButtonSize::Lg),
            )
            .header_child(search("Search the docs...", window, cx))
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
            .child(page(trigger, &["Building Your Application", CURRENT], cx))
    }
}

/// The search field under the header.
fn search(placeholder: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let input = window.use_keyed_state("search", cx, move |_, cx| TextInput::new(cx).placeholder(placeholder).bare());
    let muted_fg = cx.theme().muted_foreground;
    InputGroup::new(input).leading(svg().data(SEARCH).size(px(16.0)).text_color(muted_fg))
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
