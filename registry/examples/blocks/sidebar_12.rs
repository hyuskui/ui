//! sidebar-12
//!
//! A sidebar with a calendar
//! @order 12

use gpui::{div, img, prelude::*, px, svg, App, Context, Div, FontWeight, Stateful, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::calendar::{Calendar, CivilDate};
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{CHECK, CHEVRONS_UP_DOWN, PLUS};

/// Fixed so the preview looks the same every day; pass your app's real date instead.
const TODAY: CivilDate = CivilDate { year: 2026, month: 11, day: 12 };
const CALENDARS: [(&str, &[&str]); 3] = [
    ("My Calendars", &["Personal", "Work", "Family"]),
    ("Favorites", &["Holidays", "Birthdays"]),
    ("Other", &["Travel", "Reminders", "Deadlines"]),
];

pub struct Sidebar12 {
    collapsed: bool,
    month: CivilDate,
    date: Option<CivilDate>,
    checked: [bool; 8],
}

impl Default for Sidebar12 {
    fn default() -> Self {
        Self { collapsed: false, month: TODAY, date: Some(TODAY), checked: [true, true, false, true, true, true, true, false] }
    }
}

impl Render for Sidebar12 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A month calendar, then the calendars to show, each group folding away.
        let calendar = div().flex().justify_center().child(
            Calendar::new("calendar", self.month)
                // new-york-v4's calendar: 12px padding, and the block widens its cells to 33px.
                .cell_size(px(33.0))
                .padding(px(12.0))
                .today(Some(TODAY))
                .selected(self.date)
                .on_select(cx.listener(|this, date: &CivilDate, _, cx| {
                    this.date = Some(*date);
                    cx.notify();
                }))
                .on_month_change(cx.listener(|this, month: &CivilDate, _, cx| {
                    this.month = *month;
                    cx.notify();
                })),
        );
        let theme = cx.theme().clone();
        let mut flat = 0;
        let mut sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
            .collapsible(SidebarCollapsible::Offcanvas)
            .header_border(true)
            .header_child(account(cx))
            .group(SidebarGroup::new().child(calendar))
            .group(SidebarGroup::separator());
        // The calendars to show, each group folding away; the first two of each are on.
        for (group_ix, (name, calendars)) in CALENDARS.iter().enumerate() {
            let mut group = SidebarGroup::new().label(*name).collapsible(group_ix == 0).compact();
            for calendar in calendars.iter() {
                let n = flat;
                flat += 1;
                let on = self.checked[n];
                let check = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(16.0))
                    .rounded(theme.radius - px(4.0))
                    .border_1()
                    .border_color(if on { theme.primary } else { theme.border })
                    .when(on, |this| this.bg(theme.primary))
                    .when(on, |this| this.child(svg().data(CHECK).size(px(12.0)).text_color(theme.primary_foreground)));
                let accent = theme.accent;
                group = group.child(
                    div()
                        .id(("calendar", n))
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.0))
                        .p_2()
                        .rounded(theme.radius - px(2.0))
                        .text_sm()
                        .cursor_pointer()
                        .hover(move |style| style.bg(accent))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.checked[n] = !this.checked[n];
                            cx.notify();
                        }))
                        .child(check)
                        .child(*calendar),
                );
            }
            sidebar = sidebar.group(group).group(SidebarGroup::separator());
        }
        let sidebar = sidebar.footer(SidebarMenuButton::new("new-calendar", "New Calendar").icon(PLUS));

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

/// shadcn's sample user; its GitHub avatar stands in for `/avatars/shadcn.jpg`.
const USER: (&str, &str, &str) = ("shadcn", "m@example.com", "https://avatars.githubusercontent.com/u/124599?v=4");

/// The signed-in account in the header: a large menu button with a `rounded-lg` avatar, two
/// lines of `text-sm leading-tight` and a chevrons-up-down.
fn account(cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, fg, muted, radius) = (theme.accent, theme.foreground, theme.muted, theme.radius);
    div()
        .id("account")
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .w_full()
        .h(px(48.0))
        .p_2()
        .rounded(radius - px(2.0))
        .text_sm()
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
                .bg(muted)
                .child(img(USER.2).size_full().rounded(radius).with_fallback(|| div().child("CN").into_any_element())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .line_height(px(17.5))
                .child(div().truncate().font_weight(FontWeight::MEDIUM).child(USER.0))
                .child(div().truncate().text_xs().line_height(px(15.0)).child(USER.1)),
        )
        .child(svg().data(CHEVRONS_UP_DOWN).flex_none().size(px(16.0)).text_color(fg))
}

/// The page beside the sidebar: a bordered header naming the month, over a five-column grid
/// of square placeholders.
fn page(trigger: impl IntoElement, cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border, radius) = (theme.muted, theme.border, theme.radius);
    let tile = move || div().aspect_ratio(1.0).rounded(radius + px(4.0)).bg(muted.opacity(0.5));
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
                .child(Breadcrumb::new("trail").item("October 2024")),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .children((0..4).map(move |_| {
                    div().flex().gap_4().children((0..5).map(move |_| div().flex_1().child(tile().w_full())))
                })),
        )
}
