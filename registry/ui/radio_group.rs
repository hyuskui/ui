use std::rc::Rc;

use gpui::{div, prelude::*, px, App, ElementId, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// Hovering the label highlights the circle too.
const GROUP: &str = "radio-option";

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// A set of mutually exclusive options. The parent view owns `selected` (an option index,
/// or `None` before the first pick) and updates it in `on_change`.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    selected: Option<usize>,
    options: Vec<(SharedString, bool)>,
    horizontal: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>, selected: Option<usize>) -> Self {
        Self {
            id: id.into(),
            selected,
            options: Vec::new(),
            horizontal: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push((label.into(), false));
        self
    }

    pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push((label.into(), true));
        self
    }

    /// Lay the options out in a row instead of a column.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let group_disabled = self.disabled;

        div()
            .id(self.id)
            .flex()
            .when(self.horizontal, |this| this.flex_row().gap_6())
            .when(!self.horizontal, |this| this.flex_col().gap_3())
            .children(self.options.into_iter().enumerate().map(|(ix, (label, option_disabled))| {
                let checked = self.selected == Some(ix);
                let disabled = group_disabled || option_disabled;
                let handler = self.on_change.clone().filter(|_| !disabled && !checked);

                let circle = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(16.0))
                    .rounded_full()
                    .border_1()
                    .border_color(theme.input)
                    .bg(theme.background)
                    .shadow_xs()
                    .when(!disabled, |this| {
                        this.group_hover(GROUP, |style| style.border_color(theme.muted_foreground))
                    })
                    .when(checked, |this| {
                        this.child(div().size(px(8.0)).rounded_full().bg(theme.primary))
                    });

                div()
                    .id(ix)
                    .group(GROUP)
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                    .when(!disabled, |this| this.cursor_pointer())
                    .child(circle)
                    .child(label)
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
            }))
    }
}
