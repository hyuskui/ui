use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// Which shadcn style a field is laid out in.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum FieldStyle {
    /// base-nova, shadcn's current docs: 8px between the label, control and help text.
    #[default]
    Nova,
    /// new-york-v4, which shadcn's blocks still render: 12px between them (`gap-3`), and 6px
    /// between the label and help text of a horizontal field. Pair it with
    /// `InputStyle::NewYork` on the control.
    NewYork,
}

/// Lays out a label, a control, helper text and an error message, like shadcn/ui's Field.
///
/// The label is plain text rather than a separate Label component so the file stands alone.
/// Setting an error turns the label and message destructive; mark the control itself
/// invalid too (for example `TextInput::set_invalid`) so its border matches.
#[derive(IntoElement)]
pub struct Field {
    label: Option<SharedString>,
    description: Option<SharedString>,
    errors: Vec<SharedString>,
    disabled: bool,
    required: bool,
    invalid: bool,
    horizontal: bool,
    description_first: bool,
    style: FieldStyle,
    control: Option<AnyElement>,
}

impl Field {
    pub fn new() -> Self {
        Self {
            label: None,
            description: None,
            errors: Vec::new(),
            disabled: false,
            required: false,
            invalid: false,
            horizontal: false,
            description_first: false,
            style: FieldStyle::Nova,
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
        self.errors = vec![error.into()];
        self
    }

    /// Several errors at once, such as every rule a password fails. More than one shows as a
    /// bulleted list, like shadcn/ui's FieldError with an `errors` array.
    pub fn errors(mut self, errors: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.errors = errors.into_iter().map(Into::into).collect();
        self
    }

    /// Dims the label to match a disabled control; help text stays as it is, like shadcn.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the label with a destructive asterisk. Display only: validate in your view.
    /// Turns the label destructive without an error message, like shadcn's
    /// `<Field data-invalid>`. Mark the control invalid too, e.g. `TextInput::invalid`. An
    /// error does this on its own.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Puts the label and helper text on the left and the control on the right, like a
    /// settings row with a `Switch`.
    /// Puts the description between the label and the control, tucked 4px closer to the
    /// label, as when shadcn's `FieldDescription` follows the `FieldLabel`.
    pub fn description_first(mut self, description_first: bool) -> Self {
        self.description_first = description_first;
        self
    }

    /// Lay the field out in another shadcn style, such as [`FieldStyle::NewYork`] for blocks.
    pub fn style(mut self, style: FieldStyle) -> Self {
        self.style = style;
        self
    }

    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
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
        let invalid = self.invalid || !self.errors.is_empty();
        let label_color = if invalid { theme.destructive } else { theme.foreground };
        let text = |content: SharedString| div().text_sm().line_height(px(20.)).child(content);
        let new_york = self.style == FieldStyle::NewYork;
        let gap = if new_york { px(12.) } else { px(8.) };

        // shadcn's nova field: a 14px medium label on a `leading-snug` line, 8px between the
        // label, the control and the help text.
        let label = self.label.map(|label| {
            div()
                .flex()
                .gap_2()
                .text_sm()
                .line_height(px(19.25))
                .font_weight(FontWeight::MEDIUM)
                .text_color(label_color)
                .when(self.disabled, |this| this.opacity(0.5))
                .child(label)
                .when(self.required, |this| {
                    this.child(div().text_color(theme.destructive).child("*"))
                })
        });
        // `FieldDescription` sets `leading-normal`: 21px lines.
        let description = self.description.map(|description| {
            div()
                .text_sm()
                .line_height(px(21.))
                .child(description)
                .text_color(theme.muted_foreground)
        });
        let destructive = theme.destructive;
        let error = match self.errors.len() {
            0 => None,
            1 => self.errors.into_iter().next().map(|error| text(error).text_color(destructive)),
            _ => Some(self.errors.into_iter().fold(div().flex().flex_col().gap_1(), |list, error| {
                list.child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .text_color(destructive)
                        // A drawn bullet, centered on the first 20px line.
                        .child(div().mt(px(8.)).ml_1().size(px(4.)).flex_none().rounded_full().bg(destructive))
                        .child(text(error)),
                )
            })),
        };

        if self.horizontal {
            // A row: `FieldContent` (label and help text, 2px apart) takes the free space and
            // the control sits 8px after it. With help text the control lines up with the label.
            let has_content = description.is_some() || error.is_some();
            return div()
                .w_full()
                .flex()
                .when(has_content, |this| this.items_start())
                .when(!has_content, |this| this.items_center())
                .gap(gap)
                .child(
                    div()
                        .flex_1()
                        // Lets long helper text wrap instead of pushing the control out.
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(if new_york { px(6.) } else { px(2.) })
                        .children(label)
                        .children(description)
                        .children(error),
                )
                .children(self.control);
        }

        if self.description_first {
            return div()
                .w_full()
                .flex()
                .flex_col()
                .gap(gap)
                .children(label)
                .children(description.map(|description| description.mt(px(-4.))))
                .children(self.control)
                .children(error);
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(gap)
            .children(label)
            .children(self.control)
            .children(description)
            .children(error)
    }
}

/// Groups related fields under a legend and optional description, like a `<fieldset>`
/// (shadcn/ui's FieldSet and FieldLegend). Add each field or control with `child`.
#[derive(IntoElement)]
pub struct FieldSet {
    legend: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    label_legend: bool,
    children: Vec<AnyElement>,
}

impl FieldSet {
    /// An empty fieldset; add a legend, a description and children.
    pub fn new() -> Self {
        Self {
            legend: None,
            description: None,
            disabled: false,
            label_legend: false,
            children: Vec::new(),
        }
    }

    /// The group's heading.
    pub fn legend(mut self, legend: impl Into<SharedString>) -> Self {
        self.legend = Some(legend.into());
        self
    }

    /// Muted text under the legend.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Dims the legend and description to match disabled controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws the legend at label size, like shadcn/ui's `FieldLegend variant="label"`, for a
    /// group that sits among other fields rather than heading a section.
    pub fn label_legend(mut self, label_legend: bool) -> Self {
        self.label_legend = label_legend;
        self
    }

    /// Appends a field or control; children stack with a gap between them.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for FieldSet {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for FieldSet {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_heading = self.legend.is_some() || self.description.is_some();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .when(has_heading, |this| {
                // shadcn's legend has a 6px bottom margin that a description right after it
                // cancels (`-mt-1.5`), so the two sit flush.
                let legend_only = self.description.is_none();
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .when(legend_only, |this| this.pb(px(6.)))
                        .when(self.disabled, |this| this.opacity(0.5))
                        .when_some(self.legend, |this, legend| {
                            this.child(
                                div()
                                    .when(self.label_legend, |this| this.text_sm().line_height(px(20.)))
                                    .when(!self.label_legend, |this| this.text_base().line_height(px(24.)))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.foreground)
                                    .child(legend),
                            )
                        })
                        .when_some(self.description, |this, description| {
                            this.child(
                                div()
                                    .text_sm()
                                    .line_height(px(21.))
                                    .text_color(theme.muted_foreground)
                                    .child(description),
                            )
                        }),
                )
            })
            .children(self.children)
    }
}
