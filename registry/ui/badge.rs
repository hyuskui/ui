use gpui::{
    div, prelude::*, px, AnyElement, App, FontWeight, Refineable, SharedString, StyleRefinement,
    Window,
};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Destructive,
    /// No background or border until hovered.
    Ghost,
}

/// A small status label. It is `Styled`, so `.bg(...)` and `.text_color(...)` override the
/// variant's colors for custom badges.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    style: StyleRefinement,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
            leading: None,
            trailing: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// An element before the label, such as a 12px icon or a small `Spinner`. SVG icons don't
    /// inherit the text color, so give them the badge's text color.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// An element after the label, such as a 12px icon.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();

        let (bg, fg) = match self.variant {
            BadgeVariant::Default => (theme.primary, theme.primary_foreground),
            BadgeVariant::Secondary => (theme.secondary, theme.secondary_foreground),
            BadgeVariant::Outline | BadgeVariant::Ghost => {
                (gpui::transparent_black(), theme.foreground)
            }
            BadgeVariant::Destructive => (theme.destructive, theme.destructive_foreground),
        };
        let hover_bg = theme.accent;

        let mut badge = div()
            .flex()
            .items_center()
            .gap_1()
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
            .when(self.variant == BadgeVariant::Ghost, |this| {
                this.hover(move |style| style.bg(hover_bg))
            });
        // Caller styles go on top of the variant, so a custom `.bg()` wins.
        badge.style().refine(&self.style);

        badge
            .children(self.leading)
            .child(self.label)
            .children(self.trailing)
    }
}
