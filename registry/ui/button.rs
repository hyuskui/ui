use gpui::{
    div, prelude::*, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    /// Text in the primary color with no background, underlined on hover.
    Link,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ButtonSize {
    /// 24px tall, for dense toolbars and inline actions.
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    icon_only: bool,
    rounded_full: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            icon_only: false,
            rounded_full: false,
            leading: None,
            trailing: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An element before the label, such as an icon or a `Spinner`. SVG icons don't inherit
    /// the text color, so give them the color of the variant's text.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// An element after the label, such as an arrow icon or a `Kbd` shortcut hint.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Makes the button a square as wide as it is tall, for a lone icon. Pass an empty label
    /// and the icon through `leading`.
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    /// Fully rounded ends, for a pill-shaped button.
    pub fn rounded_full(mut self) -> Self {
        self.rounded_full = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let disabled = self.disabled;
        let link = self.variant == ButtonVariant::Link;

        let (bg, fg, hover_bg, border) = match self.variant {
            ButtonVariant::Default => (
                theme.primary,
                theme.primary_foreground,
                theme.primary.opacity(0.9),
                None,
            ),
            ButtonVariant::Secondary => (
                theme.secondary,
                theme.secondary_foreground,
                theme.secondary.opacity(0.8),
                None,
            ),
            ButtonVariant::Outline => (
                theme.background,
                theme.foreground,
                theme.accent,
                Some(theme.input),
            ),
            ButtonVariant::Ghost => (
                gpui::transparent_black(),
                theme.foreground,
                theme.accent,
                None,
            ),
            ButtonVariant::Destructive => (
                theme.destructive,
                theme.destructive_foreground,
                theme.destructive.opacity(0.9),
                None,
            ),
            ButtonVariant::Link => (
                gpui::transparent_black(),
                theme.primary,
                gpui::transparent_black(),
                None,
            ),
        };

        let (height, pad_x) = match self.size {
            ButtonSize::Xs => (px(24.0), px(8.0)),
            ButtonSize::Sm => (px(32.0), px(12.0)),
            ButtonSize::Md => (px(36.0), px(16.0)),
            ButtonSize::Lg => (px(40.0), px(24.0)),
        };
        let pad_x = if self.icon_only { px(0.0) } else { pad_x };

        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(height)
            .px(pad_x)
            .when(self.icon_only, |this| this.w(height))
            .map(|this| {
                if self.rounded_full {
                    this.rounded_full()
                } else {
                    this.rounded(theme.radius)
                }
            })
            .bg(bg)
            .text_color(fg)
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .when_some(border, |this, color| this.border_1().border_color(color))
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| {
                this.cursor_pointer()
                    .hover(move |style| {
                        if link {
                            style.underline()
                        } else {
                            style.bg(hover_bg)
                        }
                    })
                    // Pressed buttons sink 1px, like shadcn's `active:translate-y-px`. Offsetting
                    // a relative element doesn't move its neighbours.
                    .when(!link, |this| this.active(|style| style.top(px(1.0))))
            })
            .when_some(self.on_click.filter(|_| !disabled), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(self.leading)
            // An empty label would still take a gap, pushing a lone icon off center.
            .when(!self.label.is_empty(), |this| this.child(self.label))
            .children(self.trailing)
    }
}
