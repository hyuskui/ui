use gpui::{div, prelude::*, px, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    variant: AlertVariant,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::default(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, body) = match self.variant {
            AlertVariant::Default => (theme.card_foreground, theme.muted_foreground),
            AlertVariant::Destructive => (theme.destructive, theme.destructive.opacity(0.9)),
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .text_sm()
            .child(
                div()
                    .text_color(fg)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            )
            .when_some(self.description, |this, description| {
                this.child(div().text_color(body).child(description))
            })
    }
}
