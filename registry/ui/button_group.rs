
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
    on_click: Option<ClickHandler>,
}

impl GroupButton {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
    buttons: Vec<GroupButton>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::default(),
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
        };
        let (height, pad_x) = match self.size {
            ButtonSize::Sm => (px(32.0), px(12.0)),
            ButtonSize::Md => (px(36.0), px(16.0)),
            ButtonSize::Lg => (px(40.0), px(24.0)),
        };

        let last = self.buttons.len().saturating_sub(1);
        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, button) in self.buttons.into_iter().enumerate() {
            // Filled variants have no border to share, so a hairline marks the seam instead.
            if ix > 0 && !outline {
                children.push(div().w(px(1.0)).h(height).bg(theme.input).into_any_element());
            }
            let disabled = button.disabled;
            children.push(
                div()
                    .id(ix)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(height)
                    .px(pad_x)
                    .bg(bg)
                    .text_color(fg)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .when(ix == 0, |this| this.rounded_l(radius))
                    .when(ix == last, |this| this.rounded_r(radius))
                    // Only the first segment draws a left edge, so neighbours share one 1px border.
                    .when(outline, |this| {
                        this.border_y_1()
                            .border_r_1()
                            .when(ix == 0, |this| this.border_l_1())
                            .border_color(theme.input)
                    })
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| {
                        this.cursor_pointer().hover(move |style| style.bg(hover_bg))
                    })
                    .when_some(button.on_click.filter(|_| !disabled), |this, handler| {
                        this.on_click(move |event, window, cx| handler(event, window, cx))
                    })
                    .child(button.label)
                    .into_any_element(),
            );
        }

        div()
            .id(self.id)
            .flex()
            .items_center()
            .rounded(radius)
            .when(outline, |this| this.shadow_xs())
            .children(children)
    }
}
