use std::sync::Arc;

use gpui::{
    div, point, prelude::*, px, svg, AnimationExt, App, BoxShadow, ClickEvent, ElementId,
    FocusHandle, FontWeight, Hsla, Interpolate, KeyboardButton, SharedString, SpringAnimation,
    SpringConfig, Window,
};

use crate::theme::{focus_visible, ActiveTheme, FocusRing};
use crate::icons::CHECK;

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A quick (~150ms), critically damped spring for the fill, border and check mark.
const CHECK_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// A controlled checkbox: the parent view owns `checked` and updates it in `on_toggle`.
/// It is a tab stop; Space toggles it once focused, and a focus ring shows for keyboard use.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    focus_handle: Option<FocusHandle>,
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
            focus_handle: None,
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

    /// Focus the checkbox through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Receives the *next* checked value.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let disabled = self.disabled;
        let invalid = self.invalid;
        let has_description = self.description.is_some();
        let focus = control_focus(&self.id, self.focus_handle, disabled, window, cx);
        // Like CSS `:focus-visible`: the ring shows for keyboard use and after the form moves focus
        // here, not after a click.
        let focus_visible = focus_visible(&focus, window, cx);

        let theme = cx.theme();
        let (idle_border, checked_border) = if invalid {
            (theme.destructive, theme.destructive)
        } else if focus_visible {
            (theme.ring, theme.ring)
        } else {
            (theme.input, theme.primary)
        };
        let ring = if invalid {
            Some(theme.destructive.opacity(0.2))
        } else {
            focus_visible.then(|| theme.ring.opacity(0.5))
        };
        // GPUI paints a shadow's whole shape, so a ringed box needs an opaque fill.
        let base = if ring.is_some() { theme.background } else { theme.background.opacity(0.0) };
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
            .when_some(ring, |this, color| {
                this.shadow(vec![BoxShadow {
                    color,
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
                    let bg = if base.a > 0.0 { Hsla::interpolate(base, fill, t) } else { fill.opacity(t) };
                    this.border_color(Hsla::interpolate(idle_border, checked_border, t))
                        .bg(bg)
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
            .when(!disabled, |this| this.track_focus(&focus).end_visible_focus_on_press(&focus, cx))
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
                this.on_click(move |event, window, cx| {
                    // GPUI clicks a focused element on Space and Enter; a native checkbox only
                    // toggles on Space.
                    if !is_enter(event) {
                        handler(&!checked, window, cx)
                    }
                })
            })
    }
}

/// The handle the caller gave, or one kept across frames under the control's id: a RenderOnce
/// control is rebuilt every frame, but focus has to stay on the same handle. Disabled controls
/// drop out of the Tab order.
fn control_focus(
    id: &ElementId,
    handle: Option<FocusHandle>,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let handle = handle.unwrap_or_else(|| {
        let key = ElementId::NamedChild(Arc::new(id.clone()), "focus".into());
        window
            .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    });
    handle.tab_stop(!disabled)
}

fn is_enter(event: &ClickEvent) -> bool {
    matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
}
