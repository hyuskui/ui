use std::rc::Rc;

use gpui::{div, prelude::*, px, App, ElementId, Window};

use crate::icons::{icon, MINUS, PLUS};
use crate::ios::kit::{is_dark, pressed};
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&i64, &mut Window, &mut App) + 'static>;

/// UIStepper: − and + in a gray capsule that step a whole number between `min` and `max`. Show the
/// value next to it yourself, as iOS does. The parent owns `value` and updates it in `on_change`.
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    value: i64,
    min: i64,
    max: i64,
    step: i64,
    haptics: bool,
    on_change: Option<ChangeHandler>,
}

impl Stepper {
    pub fn new(id: impl Into<ElementId>, value: i64) -> Self {
        Self { id: id.into(), value, min: 0, max: 100, step: 1, haptics: true, on_change: None }
    }

    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }

    pub fn step(mut self, step: i64) -> Self {
        self.step = step.max(1);
        self
    }

    /// Plays a selection tick on each step, through `crate::ui::haptics`. On by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Stepper {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let fill = theme.foreground.opacity(if is_dark(theme) { 0.16 } else { 0.07 });
        let press = pressed(theme);
        let (value, min, max, step) = (self.value, self.min, self.max, self.step);
        let haptics = self.haptics;
        let half = |id: &'static str, data: &'static [u8], next: Option<i64>| {
            let enabled = next.is_some() && self.on_change.is_some();
            let handler = self.on_change.clone();
            div()
                .id(id)
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .when(!enabled, |this| this.opacity(0.3))
                .when(enabled, |this| this.cursor_pointer().active(move |style| style.bg(press)))
                .child(icon(data).size(px(16.0)).text_color(theme.foreground))
                .when_some(next.zip(handler).filter(|_| enabled), |this, (next, handler)| {
                    this.on_click(move |_, window, cx| {
                        if haptics {
                            crate::ui::haptics::selection(cx);
                        }
                        handler(&next, window, cx)
                    })
                })
        };

        div()
            .id(self.id)
            .flex_none()
            .w(px(94.0))
            .h(px(32.0))
            .flex()
            .items_center()
            .rounded(px(8.0))
            .overflow_hidden()
            .bg(fill)
            .child(half("decrement", MINUS, (value > min).then(|| (value - step).max(min))))
            .child(div().w(px(1.0)).h(px(18.0)).bg(theme.foreground.opacity(0.15)))
            .child(half("increment", PLUS, (value < max).then(|| (value + step).min(max))))
    }
}
