//! sidebar-06
//!
//! A sidebar with submenus as dropdowns
//! @order 6

use gpui::{div, prelude::*, px, svg, App, Context, Div, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::input::TextInput;
use crate::ui::popover::{Align, Popover, Side};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const MORE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#;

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
pub struct Sidebar06 {
    collapsed: bool,
    /// The section whose menu is open.
    menu: Option<usize>,
}

impl Render for Sidebar06 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (accent, muted_fg) = (theme.accent, theme.muted_foreground);

        // Each section opens its pages in a menu beside the sidebar instead of under it.
        let mut sections = SidebarGroup::new();
        for (section_ix, (section, pages)) in NAV.iter().enumerate() {
            let row = div()
                .id(("section", section_ix))
                .flex()
                .items_center()
                .gap_2()
                .h(px(32.0))
                .px_2()
                .rounded(px(6.0))
                .text_sm()
                .cursor_pointer()
                .when(self.menu == Some(section_ix), |this| this.bg(accent))
                .hover(move |style| style.bg(accent))
                .child(div().flex_1().truncate().child(*section))
                .child(svg().data(MORE).size(px(16.0)).text_color(muted_fg));
            let items = pages.iter().map(|page| {
                div()
                    .flex()
                    .items_center()
                    .h(px(32.0))
                    .px_2()
                    .rounded(px(4.0))
                    .text_sm()
                    .when(*page == CURRENT, |this| this.bg(accent).font_weight(FontWeight::MEDIUM))
                    .hover(move |style| style.bg(accent))
                    .child(*page)
            });
            sections = sections.child(
                Popover::new(("menu", section_ix), self.menu == Some(section_ix))
                    .side(Side::Right)
                    .align(Align::Start)
                    .padded(false)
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

        // An opt-in card pinned to the foot of the sidebar.
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("Email"));
        let newsletter = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded(px(8.0))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .shadow_sm()
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("Subscribe to our newsletter"))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("Opt-in to receive updates and news about the sidebar."),
            )
            .child(email)
            .child(Button::new("subscribe", "Subscribe").size(ButtonSize::Sm));

        let sidebar = Sidebar::new("sidebar", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header(
                SidebarMenuButton::new("docs", "Documentation")
                    .icon(GALLERY)
                    .description("v1.0.0")
                    .size(SidebarMenuButtonSize::Lg),
            )
            .group(sections)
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
            .child(page(trigger, &["Building Your Application", CURRENT], cx))
    }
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
