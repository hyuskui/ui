use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarMenuButtonSize, SidebarTrigger};
use crate::icons::{CALENDAR, GALLERY_VERTICAL_END, HOUSE, INBOX, USER};

const PAGES: [(&str, &[u8]); 3] = [("Home", HOUSE), ("Inbox", INBOX), ("Calendar", CALENDAR)];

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
                    .icon(GALLERY_VERTICAL_END)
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
