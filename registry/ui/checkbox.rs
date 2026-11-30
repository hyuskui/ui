use gpui::{
    div, point, prelude::*, px, svg, AnimationExt, App, BoxShadow, ElementId, FontWeight, Hsla,
    Interpolate, SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;

/// Lucide's `check`. GPUI paints SVGs as a mask tinted with the text color.
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A quick (~150ms), critically damped spring for the fill, border and check mark.
const CHECK_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// A controlled checkbox: the parent view owns `checked` and updates it in `on_toggle`.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    on_toggle: Option<ToggleHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            description: None,
            disabled: false,
            invalid: false,
            on_toggle: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Muted helper text under the label. Clicking it toggles the checkbox too.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a destructive border, ring and label, like `aria-invalid` in shadcn/ui.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Receives the *next* checked value.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;
        let invalid = self.invalid;
        let has_description = self.description.is_some();

        let (idle_border, checked_border) = if invalid {
            (theme.destructive, theme.destructive)
        } else {
            (theme.input, theme.primary)
        };
        let fill = if invalid { theme.destructive } else { theme.primary };
        let mark = theme.primary_foreground;

        let box_el = div()
            .size(px(16.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .border_1()
            // Keeps the box 16px tall next to the label's 20px line when it starts at the top.
            .when(has_description, |this| this.mt(px(2.0)))
            .when(invalid, |this| {
                this.shadow(vec![BoxShadow {
                    color: theme.destructive.opacity(0.2),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(3.),
                    inset: false,
                }])
            })
            // The fill and border fade and the check grows in, and back out when unchecked.
            .with_spring(
                "checked",
                SpringAnimation::new(CHECK_SPRING).to(checked),
                move |this, phase| {
                    let t = phase.interpolate_clamped(0.0, 1.0);
                    this.border_color(Hsla::interpolate(idle_border, checked_border, t))
                        .bg(fill.opacity(t))
                        .when(t > 0.01, |this| {
                            this.child(
                                svg()
                                    .data(CHECK)
                                    .flex_none()
                                    .size(px(14.0) * (0.6 + 0.4 * t))
                                    .text_color(mark.opacity(t)),
                            )
                        })
                },
            );

        let label = self.label.map(|label| {
            div()
                .when(has_description, |this| this.font_weight(FontWeight::MEDIUM))
                .when(invalid, |this| this.text_color(theme.destructive))
                .child(label)
        });

        div()
            .id(self.id)
            .flex()
            .when(has_description, |this| this.items_start().gap_3())
            .when(!has_description, |this| this.items_center().gap_2())
            .text_sm()
            .text_color(theme.foreground)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| this.cursor_pointer())
            .child(box_el)
            .map(|this| match self.description {
                Some(description) => this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .line_height(px(20.0))
                        .children(label)
                        .child(div().text_color(theme.muted_foreground).child(description)),
                ),
                None => this.children(label),
            })
            .when_some(self.on_toggle.filter(|_| !disabled), |this, handler| {
                this.on_click(move |_, window, cx| handler(&!checked, window, cx))
            })
    }
}
