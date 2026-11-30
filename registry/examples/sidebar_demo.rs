use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const LOGO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const INBOX: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"#;
const CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"#;
const USER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>"#;

const PAGES: [(&str, &[u8]); 3] = [("Home", HOME), ("Inbox", INBOX), ("Calendar", CALENDAR)];

#[derive(Default)]
pub struct AppShell {
    collapsed: bool,
    page: usize,
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, muted) = (theme.border, theme.muted);

        let mut pages = SidebarGroup::new().label("Application");
        for (ix, (label, icon)) in PAGES.into_iter().enumerate() {
            pages = pages.button(
                SidebarMenuButton::new(("page", ix), label)
                    .icon(icon)
                    .active(ix == self.page)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = ix;
                        cx.notify();
                    })),
            );
        }

        let sidebar = Sidebar::new("app-sidebar", self.collapsed)
            .header(
                SidebarMenuButton::new("team", "Acme Inc")
                    .icon(LOGO)
                    .description("Enterprise")
                    .size(SidebarMenuButtonSize::Lg),
            )
            .group(pages)
            .footer(
                SidebarMenuButton::new("account", "Ada Lovelace")
                    .icon(USER)
                    .description("ada@hyuskui.com")
                    .size(SidebarMenuButtonSize::Lg),
            );

        let placeholder = || div().rounded(px(12.0)).bg(muted.opacity(0.5));
        let main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(48.0))
                    .px_4()
                    .border_b_1()
                    .border_color(border)
                    .child(SidebarTrigger::new("toggle-sidebar").on_click(cx.listener(|this, _, _, cx| {
                        this.collapsed = !this.collapsed;
                        cx.notify();
                    })))
                    .child(div().h(px(16.0)).child(Separator::vertical()))
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(PAGES[self.page].0)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_4()
                    .child(div().flex().gap_4().h(px(88.0)).children((0..3).map(|_| placeholder().flex_1())))
                    .child(placeholder().flex_1()),
            );

        div()
            .flex()
            .w(px(672.0))
            .h(px(312.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .child(sidebar)
            .child(main)
    }
}
