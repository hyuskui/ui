use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::tabs::Tabs;

const PANELS: [(&str, &str, &str); 4] = [
    (
        "Overview",
        "View your key metrics and recent project activity. Track progress across all your active projects.",
        "You have 12 active projects and 3 pending tasks.",
    ),
    (
        "Analytics",
        "Track performance and user engagement metrics. Monitor trends and identify growth opportunities.",
        "Page views are up 25% compared to last month.",
    ),
    (
        "Reports",
        "Generate and download your detailed reports. Export data in multiple formats for analysis.",
        "You have 5 reports ready and available to export.",
    ),
    (
        "Settings",
        "Manage your account preferences and options. Customize your experience to fit your needs.",
        "Configure notifications, security, and themes.",
    ),
];

#[derive(Default)]
pub struct AccountView {
    tab: usize,
}

impl Render for AccountView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (title, description, content) = PANELS[self.tab];
        div()
            .w(px(400.0))
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .child(
                PANELS
                    .iter()
                    .fold(Tabs::new("tabs-demo", self.tab), |tabs, (label, _, _)| tabs.tab(*label))
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.tab = *ix;
                        cx.notify();
                    })),
            )
            .child(
                div().w_full().child(
                    Card::new()
                        .title(title)
                        .description(description)
                        .child(div().text_sm().text_color(theme.muted_foreground).child(content)),
                ),
            )
    }
}
