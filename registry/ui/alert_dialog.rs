use std::{rc::Rc, time::Duration};

use gpui::{
    div, ease_out_quint, prelude::*, px, Animation, AnimationExt, AnyElement, App, ClickEvent,
    ElementId, FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Modal;

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type ActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A modal that asks the user to confirm or cancel. Unlike a dialog it has no close button and
/// ignores clicks outside, so it only closes through Cancel, the action, or Escape.
/// The parent owns `open`.
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    title: SharedString,
    description: Option<SharedString>,
    cancel_label: SharedString,
    action_label: SharedString,
    destructive: bool,
    on_action: Option<ActionHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl AlertDialog {
    pub fn new(id: impl Into<ElementId>, open: bool, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            title: title.into(),
            description: None,
            cancel_label: "Cancel".into(),
            action_label: "Continue".into(),
            destructive: false,
            on_action: None,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the dialog.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn action_label(mut self, label: impl Into<SharedString>) -> Self {
        self.action_label = label.into();
        self
    }

    /// Paints the action button red, for irreversible actions.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Runs when the action button is clicked, before the dialog asks to close.
    pub fn on_action(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let on_open_change = self.on_open_change;

        let cancel = on_open_change.clone();
        let confirm = on_open_change.clone();
        let on_action = self.on_action;

        let panel = div()
            .relative()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(448.0))
            .p_6()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .shadow_lg()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px(20.0))
                            .child(self.title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(div().text_sm().text_color(theme.muted_foreground).child(description))
                    }),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("alert-dialog-cancel", self.cancel_label)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_, window, cx| {
                                if let Some(cancel) = &cancel {
                                    cancel(&false, window, cx);
                                }
                            }),
                    )
                    .child(
                        Button::new("alert-dialog-action", self.action_label)
                            .variant(if self.destructive {
                                ButtonVariant::Destructive
                            } else {
                                ButtonVariant::Default
                            })
                            .on_click(move |event, window, cx| {
                                if let Some(on_action) = &on_action {
                                    on_action(event, window, cx);
                                }
                                if let Some(confirm) = &confirm {
                                    confirm(&false, window, cx);
                                }
                            }),
                    ),
            )
            .with_animation(
                "alert-dialog-fade",
                Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                |panel, t| panel.opacity(t).top(px(8.0) * (1.0 - t)),
            );

        Modal::new(self.id, self.open)
            .close_on_outside_click(false)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}
