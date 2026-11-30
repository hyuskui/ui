use gpui::{div, prelude::*, px, App, ElementId, SharedString, Window};

use crate::theme::ActiveTheme;

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_toggle: Option<ToggleHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            label: None,
            disabled: false,
            on_toggle: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let on = self.on;
        let disabled = self.disabled;

        let track = div()
            .w(px(32.0))
            .h(px(18.0))
            .flex()
            .items_center()
            .px(px(2.0))
            .rounded_full()
            .bg(if on { theme.primary } else { theme.input })
            .when(on, |this| this.justify_end())
            .child(
                div()
                    .size(px(14.0))
                    .rounded_full()
                    .bg(if on { theme.primary_foreground } else { theme.background })
                    .shadow_sm(),
            );

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .text_color(theme.foreground)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| this.cursor_pointer())
            .child(track)
            .when_some(self.label, |this, label| this.child(label))
            .when_some(self.on_toggle.filter(|_| !disabled), |this, handler| {
                this.on_click(move |_, window, cx| handler(&!on, window, cx))
            })
    }
}
