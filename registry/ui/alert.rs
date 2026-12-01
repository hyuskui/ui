use gpui::{div, prelude::*, px, svg, AnyElement, App, FontWeight, Hsla, SharedString, Window};

use crate::icons::{CIRCLE_ALERT, CIRCLE_CHECK, INFO, TRIANGLE_ALERT};
use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// Lucide icons shadcn/ui pairs with alerts.
#[derive(Clone, Copy, PartialEq)]
pub enum AlertIcon {
    CircleCheck,
    CircleAlert,
    Info,
    TriangleAlert,
}

impl AlertIcon {
    fn data(self) -> &'static [u8] {
        match self {
            AlertIcon::CircleCheck => CIRCLE_CHECK,
            AlertIcon::CircleAlert => CIRCLE_ALERT,
            AlertIcon::Info => INFO,
            AlertIcon::TriangleAlert => TRIANGLE_ALERT,
        }
    }
}

enum Icon {
    Builtin(AlertIcon),
    Custom(AnyElement),
}

#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    description: Option<SharedString>,
    variant: AlertVariant,
    icon: Option<Icon>,
    action: Option<AnyElement>,
    colors: AlertColors,
}

/// Overrides for an alert's palette; unset fields keep the variant's colors.
#[derive(Clone, Copy, Default)]
struct AlertColors {
    background: Option<Hsla>,
    border: Option<Hsla>,
    foreground: Option<Hsla>,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: AlertVariant::default(),
            icon: None,
            action: None,
            colors: AlertColors::default(),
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

    /// A built-in icon, drawn in the alert's text color.
    pub fn icon(mut self, icon: AlertIcon) -> Self {
        self.icon = Some(Icon::Builtin(icon));
        self
    }

    /// Any 16x16 element in place of a built-in icon.
    pub fn custom_icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(Icon::Custom(icon.into_any_element()));
        self
    }

    /// An element, usually a small button, pinned to the alert's top-right corner.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Replaces the card background, for alerts tinted outside the theme such as a warning.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.background = Some(color.into());
        self
    }

    /// Replaces the border color.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.border = Some(color.into());
        self
    }

    /// Replaces the color of the title and icon; the description keeps its muted color.
    pub fn foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.foreground = Some(color.into());
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // A custom foreground tints the title and icon only; the description stays muted, as
        // with shadcn's `text-amber-900` alert. Only the destructive variant tints it too.
        let (fg, body) = match self.variant {
            AlertVariant::Default => (theme.card_foreground, theme.muted_foreground),
            AlertVariant::Destructive => (theme.destructive, theme.destructive.opacity(0.9)),
        };
        let fg = self.colors.foreground.unwrap_or(fg);
        let has_action = self.action.is_some();

        let text = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_color(fg)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.title),
            )
            .when_some(self.description, |this, description| {
                this.child(div().text_color(body).child(description))
            });

        div()
            .relative()
            .w_full()
            .flex()
            .items_start()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(8.0))
            // Room for the action pinned in the corner, shadcn's pr-18.
            .when(has_action, |this| this.pr(px(72.0)))
            .rounded(theme.radius_lg())
            .border_1()
            .border_color(self.colors.border.unwrap_or(theme.border))
            .bg(self.colors.background.unwrap_or(theme.card))
            .text_sm()
            .line_height(px(20.0))
            .when_some(self.icon, |this, icon| {
                // Nudged down 2px to sit on the title's first line, as shadcn's translate-y-0.5.
                this.child(div().flex_none().size(px(16.0)).mt(px(2.0)).child(match icon {
                    Icon::Builtin(icon) => svg().data(icon.data()).size_full().text_color(fg).into_any_element(),
                    Icon::Custom(element) => element,
                }))
            })
            .child(text)
            .when_some(self.action, |this, action| {
                this.child(div().absolute().top(px(8.0)).right(px(8.0)).child(action))
            })
    }
}
