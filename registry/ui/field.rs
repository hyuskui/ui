use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// Lays out a label, a control, helper text and an error message, like shadcn/ui's Field.
///
/// The label is plain text rather than a separate Label component so the file stands alone.
/// Setting an error turns the label and message destructive; mark the control itself
/// invalid too (for example `TextInput::set_invalid`) so its border matches.
#[derive(IntoElement)]
pub struct Field {
    label: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    control: Option<AnyElement>,
}

impl Field {
    pub fn new() -> Self {
        Self {
            label: None,
            description: None,
            error: None,
            disabled: false,
            control: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shown under the control; pair with `.when(...)` to show it conditionally.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Dims the label and helper text to match a disabled control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn child(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Field {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let invalid = self.error.is_some();
        let label_color = if invalid { theme.destructive } else { theme.foreground };
        let text = |content: SharedString| div().text_sm().line_height(px(20.)).child(content);

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .when_some(self.label, |this, label| {
                this.child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(label_color)
                        .when(self.disabled, |this| this.opacity(0.5))
                        .child(label),
                )
            })
            .children(self.control)
            .when_some(self.description, |this, description| {
                this.child(
                    text(description)
                        .text_color(theme.muted_foreground)
                        .when(self.disabled, |this| this.opacity(0.5)),
                )
            })
            .when_some(self.error, |this, error| {
                this.child(text(error).text_color(theme.destructive))
            })
    }
}
