//! sidebar-02
//!
//! A sidebar with collapsible sections
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, SharedString, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const CHEVRONS_UP_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></svg>"#;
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
const VERSIONS: [&str; 3] = ["1.0.1", "1.1.0-alpha", "2.0.0-beta1"];

#[derive(Default)]
pub struct Sidebar02 {
    collapsed: bool,
    version: usize,
    versions_open: bool,
}

impl Render for Sidebar02 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The version switcher: the header row opens a menu of releases.
        let version = self.version;
        let versions = VERSIONS.iter().enumerate().fold(
            DropdownMenu::new("versions", self.versions_open)
                .full_width(true)
                .width(px(240.0))
                .trigger(switcher("version", GALLERY, "Documentation".into(), format!("v{}", VERSIONS[version]).into(), false, cx))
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

        let mut sidebar = Sidebar::new("sidebar", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header_child(versions)
            .header_child(search("Search the docs...", window, cx));
        for (section_ix, (section, pages)) in NAV.iter().enumerate() {
            let group = pages.iter().enumerate().fold(SidebarGroup::new().label(*section).collapsible(true), |group, (ix, page)| {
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
        div()
            .size_full()
            .flex()
            .bg(bg)
            .text_color(fg)
            .child(sidebar)
            .child(page(trigger, &["Building Your Application", CURRENT], cx))
    }
}

/// A large row with an icon tile and two lines of text, like the header menu button, to open a
/// dropdown from. Collapsed to the icon rail it shows only the tile.
fn switcher(id: &'static str, icon: &'static [u8], title: SharedString, subtitle: SharedString, collapsed: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, primary, primary_fg, muted_fg) = (theme.accent, theme.primary, theme.primary_foreground, theme.muted_foreground);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(move |style| style.bg(accent))
        .map(|this| if collapsed { this.size(px(32.0)) } else { this.w_full().h(px(48.0)).p_2() })
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(32.0))
                .rounded(px(8.0))
                .bg(primary)
                .child(svg().data(icon).size(px(16.0)).text_color(primary_fg)),
        )
        .when(!collapsed, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .text_sm()
                    .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(div().truncate().text_xs().text_color(muted_fg).child(subtitle)),
            )
            .child(svg().data(CHEVRONS_UP_DOWN).flex_none().size(px(16.0)).text_color(muted_fg))
        })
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
