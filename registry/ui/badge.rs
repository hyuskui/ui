use gpui::{div, prelude::*, px, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Destructive,
}

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();

        let (bg, fg) = match self.variant {
            BadgeVariant::Default => (theme.primary, theme.primary_foreground),
            BadgeVariant::Secondary => (theme.secondary, theme.secondary_foreground),
            BadgeVariant::Outline => (gpui::transparent_black(), theme.foreground),
            BadgeVariant::Destructive => (theme.destructive, theme.destructive_foreground),
        };

        div()
            .flex()
            .items_center()
            .px(px(8.0))
            .py(px(2.0))
            .rounded_md()
            .border_1()
            .border_color(match self.variant {
                BadgeVariant::Outline => theme.border,
                _ => gpui::transparent_black(),
            })
            .bg(bg)
            .text_color(fg)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.label)
    }
}
