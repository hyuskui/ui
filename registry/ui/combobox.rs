use std::rc::Rc;

use gpui::{div, prelude::*, px, svg, App, ElementId, FontWeight, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::command::{Command, CommandGroup, CommandItem};
use crate::ui::popover::{Align, Popover, Side};

/// Lucide's `chevrons-up-down`. GPUI paints SVGs as a mask tinted with the text color.
const CHEVRONS_UP_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/></svg>"#;

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A select whose list has a search box: a [`Popover`] holding a [`Command`].
/// The parent owns both `value` and `open`.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    value: Option<SharedString>,
    open: bool,
    options: Vec<(SharedString, SharedString)>,
    placeholder: SharedString,
    search_placeholder: SharedString,
    empty: SharedString,
    width: Pixels,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Combobox {
    pub fn new(id: impl Into<ElementId>, value: Option<SharedString>, open: bool) -> Self {
        Self {
            id: id.into(),
            value,
            open,
            options: Vec::new(),
            placeholder: "Select an option...".into(),
            search_placeholder: "Search...".into(),
            empty: "No results found.".into(),
            width: px(200.0),
            disabled: false,
            on_change: None,
            on_open_change: None,
        }
    }

    /// `value` is what `on_change` receives; `label` is what the user sees and searches.
    pub fn option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push((value.into(), label.into()));
        self
    }

    /// Shown on the trigger while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// Shown when nothing matches the search.
    pub fn empty(mut self, empty: impl Into<SharedString>) -> Self {
        self.empty = empty.into();
        self
    }

    /// Width of both the trigger and the list.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Receives the chosen option's value.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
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

impl RenderOnce for Combobox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let disabled = self.disabled;
        let current = self
            .value
            .as_ref()
            .and_then(|value| self.options.iter().find(|(v, _)| v == value))
            .map(|(_, label)| label.clone());

        let trigger = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .w(self.width)
            .h(px(36.0))
            .px_3()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .shadow_xs()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| {
                let hover_bg = theme.accent;
                this.cursor_pointer().hover(move |style| style.bg(hover_bg))
            })
            .child(div().truncate().child(current.unwrap_or(self.placeholder)))
            .child(
                svg()
                    .data(CHEVRONS_UP_DOWN)
                    .flex_none()
                    .size(px(16.0))
                    .text_color(theme.foreground)
                    .opacity(0.5),
            );

        let (on_change, on_open_change) = (self.on_change, self.on_open_change);
        let items = self.options.into_iter().map(|(value, label)| {
            let (on_change, on_open_change) = (on_change.clone(), on_open_change.clone());
            CommandItem::new(label)
                .checked(self.value.as_ref() == Some(&value))
                .value(value)
                .on_select(move |value, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(value, window, cx);
                    }
                    if let Some(on_open_change) = &on_open_change {
                        on_open_change(&false, window, cx);
                    }
                })
        });
        let command = Command::new("combobox-command")
            .placeholder(self.search_placeholder)
            .empty(self.empty)
            .auto_focus(true)
            .group(CommandGroup::untitled().items(items));

        Popover::new(self.id, self.open && !disabled)
            .side(Side::Bottom)
            .align(Align::Start)
            .width(self.width)
            .padded(false)
            .trigger(trigger)
            .when_some(on_open_change.filter(|_| !disabled), |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .child(command)
    }
}
