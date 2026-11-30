use gpui::{div, prelude::*, px, App, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::collapsible::Collapsible;

#[derive(Default)]
pub struct StarredRepos {
    open: bool,
}

impl Render for StarredRepos {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .px_4()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("@hyuskui starred 3 repositories"),
            )
            .child(
                Button::new("toggle", if self.open { "Hide" } else { "Show all" })
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm),
            );

        div().w(px(350.0)).child(
            Collapsible::new("starred", self.open)
                .trigger(header)
                .child(repo("zed-industries/zed", cx))
                .content(repo("hyuskui/ui", cx))
                .content(repo("rust-lang/rust", cx))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                })),
        )
    }
}

fn repo(name: &'static str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .mt_2()
        .px_4()
        .py_2()
        .rounded(theme.radius)
        .border_1()
        .border_color(theme.border)
        .font_family("Geist Mono")
        .text_sm()
        .child(name)
}
