
use gpui::{
    div, prelude::*, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{ButtonSize, ButtonVariant};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One segment of a [`ButtonGroup`].
pub struct GroupButton {
    label: SharedString,
    disabled: bool,
    icon_only: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl GroupButton {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            icon_only: false,
            leading: None,
            trailing: None,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An element before the label, usually an icon. SVG icons don't inherit the text color,
    /// so give them the color of the group's text.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// An element after the label, such as a chevron on a menu trigger.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Makes the segment a square as wide as the group is tall, for a lone icon. Pass an empty
    /// label and the icon through `leading`.
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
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

/// Related actions joined into one control: inner corners are square and neighbours share
/// a border. Segments are drawn here rather than as `Button`s because a `Button` always
/// rounds all four corners, but they use the same variants, sizes and colors.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    vertical: bool,
    buttons: Vec<GroupButton>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::default(),
            vertical: false,
            buttons: Vec::new(),
        }
    }

    /// Defaults to `Outline`, the usual look for a toolbar of related actions.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Stacks the segments top to bottom instead of left to right. Segments stretch to the
    /// widest one.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn child(mut self, button: GroupButton) -> Self {
        self.buttons.push(button);
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let radius = theme.radius;
        let outline = self.variant == ButtonVariant::Outline;
        let vertical = self.vertical;

        // Same palette as `Button`, so a group sits naturally next to standalone buttons.
        let (bg, fg, hover_bg) = match self.variant {
            ButtonVariant::Default => {
                (theme.primary, theme.primary_foreground, theme.primary.opacity(0.9))
            }
            ButtonVariant::Secondary => {
                (theme.secondary, theme.secondary_foreground, theme.secondary.opacity(0.8))
            }
            ButtonVariant::Outline => (theme.background, theme.foreground, theme.accent),
            ButtonVariant::Ghost => (gpui::transparent_black(), theme.foreground, theme.accent),
            ButtonVariant::Destructive => (
                theme.destructive,
                theme.destructive_foreground,
                theme.destructive.opacity(0.9),
            ),
            // A link has no surface to join, so it reads like a row of ghost buttons in the
            // primary color.
            ButtonVariant::Link => (gpui::transparent_black(), theme.primary, theme.accent),
        };
        let (height, pad_x) = match self.size {
            ButtonSize::Xs => (px(24.0), px(8.0)),
            ButtonSize::Sm => (px(32.0), px(12.0)),
            ButtonSize::Md => (px(36.0), px(16.0)),
            ButtonSize::Lg => (px(40.0), px(24.0)),
        };

        let last = self.buttons.len().saturating_sub(1);
        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, button) in self.buttons.into_iter().enumerate() {
            // Filled variants have no border to share, so a hairline marks the seam instead.
            if ix > 0 && !outline {
                let seam = div().flex_none().bg(theme.input);
                let seam = if vertical { seam.h(px(1.0)).w_full() } else { seam.w(px(1.0)).h(height) };
                children.push(seam.into_any_element());
            }
            let disabled = button.disabled;
            let (first, end) = (ix == 0, ix == last);
            children.push(
                div()
                    .id(ix)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(height)
                    .map(|this| if button.icon_only { this.w(height) } else { this.px(pad_x) })
                    .bg(bg)
                    .text_color(fg)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .map(|this| {
                        if vertical {
                            this.when(first, |this| this.rounded_t(radius))
                                .when(end, |this| this.rounded_b(radius))
                        } else {
                            this.when(first, |this| this.rounded_l(radius))
                                .when(end, |this| this.rounded_r(radius))
                        }
                    })
                    // Only the first segment draws the leading edge, so neighbours share one
                    // 1px border.
                    .when(outline, |this| {
                        if vertical {
                            this.border_x_1()
                                .border_b_1()
                                .when(first, |this| this.border_t_1())
                                .border_color(theme.input)
                        } else {
                            this.border_y_1()
                                .border_r_1()
                                .when(first, |this| this.border_l_1())
                                .border_color(theme.input)
                        }
                    })
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| {
                        this.cursor_pointer()
                            .hover(move |style| style.bg(hover_bg))
                            // Sinks 1px while pressed, like a standalone Button.
                            .relative()
                            .active(|style| style.top(px(1.0)))
                    })
                    .when_some(button.on_click.filter(|_| !disabled), |this, handler| {
                        this.on_click(move |event, window, cx| handler(event, window, cx))
                    })
                    .children(button.leading)
                    .when(!button.label.is_empty(), |this| this.child(button.label))
                    .children(button.trailing)
                    .into_any_element(),
            );
        }

        div()
            .id(self.id)
            .flex()
            .map(|this| if vertical { this.flex_col().items_stretch() } else { this.items_center() })
            .rounded(radius)
            .when(outline, |this| this.shadow_xs())
            .children(children)
    }
}
