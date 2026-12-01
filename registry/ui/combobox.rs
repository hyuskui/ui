use std::{rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, point, prelude::*, px, svg, AnyElement, App, Bounds, BoxShadow, ElementId, Entity,
    EntityInputHandler, Focusable, FontWeight, Hsla, KeyDownEvent, MouseButton, Pixels, ScrollHandle, SharedString,
    Subscription, Window,
};

use crate::icons::{CHECK, CHEVRON_DOWN, X};
use crate::theme::ActiveTheme;
use crate::ui::input::{focus_ring, InputEvent, TextInput};
use crate::ui::popover::{animate_overlay, ease, placement, Align, Presence, Side, Transition, SLIDE_IN};

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// shadcn's combobox content animates in and out over 100ms (`duration-100`).
const TRANSITION: Transition = Transition {
    enter: Duration::from_millis(100),
    exit: Duration::from_millis(100),
    easing: ease,
};
/// The list scrolls past 252px, shadcn's `max-h-[calc(--spacing(72)-...-(9))]`.
const LIST_MAX_HEIGHT: Pixels = px(252.0);
/// The popup opens 6px below the field (`sideOffset={6}`).
const SIDE_OFFSET: Pixels = px(6.0);
const WINDOW_MARGIN: Pixels = px(8.0);

struct ComboboxOption {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

enum Entry {
    Option(ComboboxOption),
    Label(SharedString),
    Separator,
}

/// A text field that filters a list as you type, like shadcn/ui's Base UI `Combobox`. The
/// parent owns the value and `open`; typing, the arrow keys or the chevron open the list, Enter
/// or a click picks the highlighted option, Escape closes it.
///
/// - [`multiple`](Self::multiple) turns the field into chips, one per chosen value.
/// - [`popup`](Self::popup) shows the value on a button and puts the search field in the list.
/// - Labels start groups and separators end them.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    value: Option<SharedString>,
    values: Option<Vec<SharedString>>,
    open: bool,
    entries: Vec<Entry>,
    placeholder: SharedString,
    empty: SharedString,
    width: Option<Pixels>,
    content_width: Option<Pixels>,
    show_clear: bool,
    show_trigger: bool,
    popup: bool,
    leading: Option<AnyElement>,
    auto_highlight: bool,
    disabled: bool,
    invalid: bool,
    on_change: Option<ChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

/// The search field is a `TextInput` entity and the highlight is transient, so both live here.
struct ComboboxState {
    input: Entity<TextInput>,
    /// The text last written into the field by the combobox itself. Anything else is a search.
    synced: SharedString,
    /// The search the highlight was last placed for.
    last_query: SharedString,
    /// Index into the visible options.
    highlighted: Option<usize>,
    /// The highlight last moved by the keyboard, so the list scrolls to keep it in view.
    keyboard: bool,
    scroll: ScrollHandle,
    was_open: bool,
    anchor: Option<Bounds<Pixels>>,
    presence: Presence,
    /// While a host (the docs previews) grows its frame for the list: the window size and time
    /// at opening. The list waits, unplaced, until the window changes or `HOST_WAIT` passes.
    opened: Option<(gpui::Size<Pixels>, Duration)>,
    visible: bool,
    _changes: Subscription,
}

/// How long an opening list waits for a host to grow the frame, as Popover does.
const HOST_WAIT: Duration = Duration::from_millis(150);

impl Combobox {
    pub fn new(id: impl Into<ElementId>, value: Option<SharedString>, open: bool) -> Self {
        Self {
            id: id.into(),
            value,
            values: None,
            open,
            entries: Vec::new(),
            placeholder: SharedString::default(),
            empty: "No items found.".into(),
            width: None,
            content_width: None,
            show_clear: false,
            show_trigger: true,
            popup: false,
            leading: None,
            auto_highlight: false,
            disabled: false,
            invalid: false,
            on_change: None,
            on_open_change: None,
        }
    }

    /// `value` is what `on_change` receives; `label` is what the user sees and searches.
    pub fn option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Option(ComboboxOption {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }));
        self
    }

    /// An option drawn as a title over a line of muted text, like shadcn's custom items.
    pub fn option_with_description(
        mut self,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.entries.push(Entry::Option(ComboboxOption {
            value: value.into(),
            label: label.into(),
            description: Some(description.into()),
            disabled: false,
        }));
        self
    }

    /// A heading that starts a group of the options after it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }

    /// A line that ends the group above it.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Chips mode: one chip per value in `values`, removed with their x or Backspace. Picking an
    /// option sends its value to `on_change`, and the parent adds or removes it.
    pub fn multiple(mut self, values: Vec<SharedString>) -> Self {
        self.values = Some(values);
        self
    }

    /// Shows the value on a button and puts the search field at the top of the list.
    pub fn popup(mut self, popup: bool) -> Self {
        self.popup = popup;
        self
    }

    /// Shown in the empty field.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown when nothing matches the search.
    pub fn empty(mut self, empty: impl Into<SharedString>) -> Self {
        self.empty = empty.into();
        self
    }

    /// Width of the field. Without it the field is shadcn's auto width: 215px (235px with a
    /// leading addon), 320px for chips and 256px for a popup button.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Width of the list, when it should differ from the field's.
    pub fn content_width(mut self, width: impl Into<Pixels>) -> Self {
        self.content_width = Some(width.into());
        self
    }

    /// An x in place of the chevron while there is a value; it clears the value.
    pub fn show_clear(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// The chevron button at the end of the field; on by default.
    pub fn show_trigger(mut self, show: bool) -> Self {
        self.show_trigger = show;
        self
    }

    /// An addon before the text, such as a 16px icon in muted color.
    pub fn leading(mut self, addon: impl IntoElement) -> Self {
        self.leading = Some(addon.into_any_element());
        self
    }

    /// Highlights the first match while typing, so Enter picks it.
    pub fn auto_highlight(mut self, auto_highlight: bool) -> Self {
        self.auto_highlight = auto_highlight;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a destructive border and ring, like `aria-invalid` on shadcn/ui's field.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Receives the picked option's value, or an empty value when the field is cleared.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

/// A box shadow with no blur, used for shadcn's `ring-*` outlines.
fn ring(color: Hsla, width: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: width,
        inset: false,
    }
}

/// shadcn's popup surface: `ring-1 ring-foreground/10 shadow-md`.
fn popup_shadow(foreground: Hsla) -> Vec<BoxShadow> {
    let shadow = |y: f32, blur: f32, spread: f32| BoxShadow {
        color: gpui::black().opacity(0.1),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    vec![
        ring(foreground.opacity(0.1), px(1.0)),
        shadow(4.0, 6.0, -1.0),
        shadow(2.0, 4.0, -2.0),
    ]
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let open = self.open && !disabled;
        let multiple = self.values.is_some();
        let chosen: Vec<SharedString> = match &self.values {
            Some(values) => values.clone(),
            None => self.value.iter().cloned().collect(),
        };
        let labels: Vec<(SharedString, SharedString)> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Option(option) => Some((option.value.clone(), option.label.clone())),
                _ => None,
            })
            .collect();
        let label_of = |value: &SharedString| labels.iter().find(|(v, _)| v == value).map(|(_, label)| label.clone());
        // What the field shows when nobody is typing: the chosen label, or nothing.
        let resting: SharedString = if multiple || self.popup {
            SharedString::default()
        } else {
            chosen.first().and_then(label_of).unwrap_or_default()
        };

        let placeholder = self.placeholder.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| {
            let input = cx.new(|cx| TextInput::new(cx).bare().placeholder(placeholder));
            let changes = cx.subscribe(&input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change(_)) {
                    cx.notify();
                }
            });
            ComboboxState {
                input,
                synced: SharedString::default(),
                last_query: SharedString::default(),
                highlighted: None,
                keyboard: false,
                scroll: ScrollHandle::new(),
                was_open: false,
                anchor: None,
                presence: Presence::default(),
                opened: None,
                visible: false,
                _changes: changes,
            }
        });
        let input = state.read(cx).input.clone();
        input.update(cx, |input, cx| input.set_disabled(disabled, cx));

        // A closed field shows its value again, as Base UI resets the input on close.
        let text = input.read(cx).text();
        if !open && text != resting {
            input.update(cx, |input, cx| input.set_text(resting.clone(), window, cx));
        }
        if !open || text == resting {
            state.update(cx, |state, _| state.synced = resting.clone());
        }
        let text = input.read(cx).text();
        let synced = state.read(cx).synced.clone();
        let query: SharedString = if text != synced {
            text.clone()
        } else {
            SharedString::default()
        };
        let needle = query.trim().to_lowercase();

        // The visible rows: matching options, and the labels and separators of groups that still
        // have one.
        struct Visible {
            option_ix: Option<usize>,
            row: VisibleRow,
        }
        enum VisibleRow {
            Option(ComboboxOption),
            Label(SharedString),
            Separator,
        }
        let mut groups: Vec<(Option<SharedString>, Vec<ComboboxOption>)> = vec![(None, Vec::new())];
        let mut separated: Vec<bool> = vec![false];
        for entry in self.entries {
            match entry {
                Entry::Label(label) => {
                    groups.push((Some(label), Vec::new()));
                    separated.push(false);
                }
                Entry::Separator => {
                    if let Some(last) = separated.last_mut() {
                        *last = true;
                    }
                    groups.push((None, Vec::new()));
                    separated.push(false);
                }
                Entry::Option(option) => {
                    if needle.is_empty() || option.label.to_lowercase().contains(&needle) {
                        if let Some((_, options)) = groups.last_mut() {
                            options.push(option);
                        }
                    }
                }
            }
        }
        let shown: Vec<usize> = (0..groups.len()).filter(|&ix| !groups[ix].1.is_empty()).collect();
        let mut rows: Vec<Visible> = Vec::new();
        let mut option_count = 0;
        for (n, &ix) in shown.iter().enumerate() {
            let (label, options) = std::mem::take(&mut groups[ix]);
            if let Some(label) = label {
                rows.push(Visible {
                    option_ix: None,
                    row: VisibleRow::Label(label),
                });
            }
            for option in options {
                rows.push(Visible {
                    option_ix: Some(option_count),
                    row: VisibleRow::Option(option),
                });
                option_count += 1;
            }
            if separated[ix] && n + 1 < shown.len() {
                rows.push(Visible {
                    option_ix: None,
                    row: VisibleRow::Separator,
                });
            }
        }
        // Per visible option: its value, whether it can be picked, and where its row starts.
        let mut options: Vec<(SharedString, bool, Pixels, Pixels)> = Vec::new();
        let mut y = px(4.0);
        for row in &rows {
            match &row.row {
                VisibleRow::Label(_) => y += px(28.0),
                VisibleRow::Separator => y += px(9.0),
                VisibleRow::Option(option) => {
                    let height = if option.description.is_some() {
                        px(47.25)
                    } else {
                        px(28.0)
                    };
                    options.push((option.value.clone(), !option.disabled, y, height));
                    y += height;
                }
            }
        }
        let content_height = if options.is_empty() { px(36.0) } else { y + px(4.0) };
        let first_enabled = options.iter().position(|(_, enabled, _, _)| *enabled);
        let selected_ix = options
            .iter()
            .position(|(value, _, _, _)| !multiple && chosen.contains(value));

        let auto_highlight = self.auto_highlight;
        let (highlighted, keyboard, scroll, anchor, frame, just_opened) = state.update(cx, |state, cx| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            if just_opened {
                state.highlighted = selected_ix;
                state.keyboard = false;
                state.scroll.set_offset(point(px(0.0), px(0.0)));
                state.last_query = query.clone();
            }
            if state.last_query != query {
                state.last_query = query.clone();
                state.highlighted = if auto_highlight && !query.is_empty() {
                    first_enabled
                } else {
                    None
                };
                state.scroll.set_offset(point(px(0.0), px(0.0)));
            }
            if state.highlighted.is_some_and(|ix| ix >= options.len()) {
                state.highlighted = None;
            }
            // Like Popover: in a host that grows its frame while an overlay is up, the list
            // waits for the frame to grow before placing itself, so it doesn't jump.
            let hosted = cx.has_global::<crate::theme::OverlayHost>();
            let now = crate::ui::popover::animation_clock(cx);
            let viewport = window.viewport_size();
            if !open {
                state.opened = None;
            } else if state.opened.is_none() && !state.visible {
                state.opened = Some((viewport, now));
            }
            let waiting = open
                && hosted
                && state.opened.is_some_and(|(size, at)| size == viewport && now.saturating_sub(at) < HOST_WAIT);
            if waiting {
                window.request_animation_frame();
            } else {
                state.opened = None;
            }
            let frame = state.presence.update(open && !waiting, TRANSITION, window, cx);
            state.visible = frame.visible();
            if state.anchor.is_some() && (frame.visible() || waiting) {
                crate::theme::mark_overlay(cx);
            }
            (
                state.highlighted,
                state.keyboard,
                state.scroll.clone(),
                state.anchor,
                frame,
                just_opened,
            )
        });

        let theme = cx.theme();
        let dark = theme.background.l < 0.5;
        let (fg, muted_fg, muted, border, accent, accent_fg, input_color) = (
            theme.foreground,
            theme.muted_foreground,
            theme.muted,
            theme.border,
            theme.accent,
            theme.accent_foreground,
            theme.input,
        );
        let (on_change, on_open_change) = (self.on_change, self.on_open_change);
        let input_focus = input.focus_handle(cx);
        let set_open = move |open: bool, window: &mut Window, cx: &mut App| {
            if let Some(handler) = &on_open_change {
                handler(&open, window, cx);
            }
        };
        let set_open = Rc::new(set_open);

        // Picking an option: single choice closes and shows its label; chips stay open and the
        // search clears.
        let choose: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let (on_change, set_open, input, input_focus) =
                (on_change.clone(), set_open.clone(), input.clone(), input_focus.clone());
            Rc::new(move |value, window, cx| {
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
                if multiple {
                    input.update(cx, |input, cx| input.set_text("", window, cx));
                } else {
                    set_open(false, window, cx);
                }
                window.focus(&input_focus, cx);
            })
        };

        let options = Rc::new(options);
        let on_key = {
            let (state, input, options, choose, set_open) = (
                state.clone(),
                input.clone(),
                options.clone(),
                choose.clone(),
                set_open.clone(),
            );
            let (on_change, chosen) = (on_change.clone(), chosen.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                // Keys typed mid-composition belong to the IME.
                if input
                    .update(cx, |input, cx| input.marked_text_range(window, cx))
                    .is_some()
                {
                    return;
                }
                let key = event.keystroke.key.as_str();
                let current = state.read(cx).highlighted;
                match key {
                    "up" | "down" => {
                        if !open {
                            set_open(true, window, cx);
                        } else {
                            let enabled = options.iter().enumerate().filter(|(_, o)| o.1).map(|(ix, _)| ix);
                            let next = if key == "down" {
                                enabled.clone().find(|ix| current.is_none_or(|c| *ix > c))
                            } else {
                                enabled.clone().rev().find(|ix| current.is_none_or(|c| *ix < c))
                            };
                            if let Some(next) = next {
                                state.update(cx, |state, cx| {
                                    state.highlighted = Some(next);
                                    state.keyboard = true;
                                    cx.notify();
                                });
                            }
                        }
                    }
                    "enter" if open => {
                        let value = current
                            .and_then(|ix| options.get(ix))
                            .filter(|o| o.1)
                            .map(|o| o.0.clone());
                        if let Some(value) = value {
                            choose(&value, window, cx);
                        }
                    }
                    "escape" if open => set_open(false, window, cx),
                    "backspace" if multiple && input.read(cx).text().is_empty() => {
                        // An empty field's Backspace removes the last chip.
                        if let (Some(last), Some(on_change)) = (chosen.last(), &on_change) {
                            on_change(last, window, cx);
                        }
                        return;
                    }
                    _ => {
                        // Typing opens the list; the key still reaches the field.
                        if !open && event.keystroke.key_char.is_some() {
                            set_open(true, window, cx);
                        }
                        return;
                    }
                }
                cx.stop_propagation();
            }
        };

        let focused = input_focus.contains_focused(window, cx) || input_focus.is_focused(window);
        let ring_color = if self.invalid {
            Some(theme.destructive.opacity(if dark { 0.4 } else { 0.2 }))
        } else {
            focused.then(|| theme.ring.opacity(0.5))
        };
        let border_color = if self.invalid {
            if dark {
                theme.destructive.opacity(0.5)
            } else {
                theme.destructive
            }
        } else if focused {
            theme.ring
        } else {
            input_color
        };
        let radius = theme.radius_lg();

        // shadcn's ghost icon-xs `InputGroupButton`: 24px, 7px corners, a 16px icon.
        let icon_button = move |id: &'static str, data: &'static [u8]| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded(px(7.0))
                .when(!disabled, |this| this.hover(move |style| style.bg(muted)))
                .child(svg().data(data).size(px(16.0)).text_color(muted_fg))
        };

        let has_value = chosen.iter().any(|value| !value.is_empty());
        let clear = (self.show_clear && has_value && !multiple).then(|| {
            let (on_change, input) = (on_change.clone(), input.clone());
            icon_button("combobox-clear", X)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(&SharedString::default(), window, cx);
                    }
                    input.update(cx, |input, cx| input.set_text("", window, cx));
                })
        });
        let chevron = (self.show_trigger && clear.is_none()).then(|| {
            let set_open = set_open.clone();
            icon_button("combobox-trigger", CHEVRON_DOWN)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| set_open(!open, window, cx))
        });

        // The field the list hangs from: an input group, chips, or (popup mode) a button.
        let has_leading = self.leading.is_some();
        let width = self.width.unwrap_or(if multiple {
            px(320.0)
        } else if self.popup {
            px(256.0)
        } else if has_leading {
            px(235.0)
        } else {
            px(215.0)
        });
        let field_input = div()
            .flex_1()
            .min_w(px(64.0))
            .on_mouse_down(MouseButton::Left, {
                let set_open = set_open.clone();
                move |_, window, cx| {
                    if !open && !multiple {
                        set_open(true, window, cx);
                    }
                }
            })
            .child(input.clone());
        let field = if self.popup {
            let current = chosen
                .first()
                .and_then(label_of)
                .unwrap_or_else(|| self.placeholder.clone());
            let set_open = set_open.clone();
            // An outline button (`justify-between font-normal`) with the value and a chevron.
            div()
                .id("combobox-button")
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .w(width)
                .h(px(32.0))
                .px(px(10.0))
                .rounded(radius)
                .border_1()
                .border_color(if dark { input_color } else { border })
                .bg(if dark {
                    input_color.opacity(0.3)
                } else {
                    theme.background
                })
                .text_sm()
                .text_color(fg)
                .when(disabled, |this| this.opacity(0.5))
                .when(!disabled, |this| {
                    this.hover(move |style| style.bg(muted))
                        .on_click(move |_, window, cx| set_open(!open, window, cx))
                })
                .child(div().truncate().child(current))
                .child(svg().data(CHEVRON_DOWN).flex_none().size(px(16.0)).text_color(muted_fg))
                .into_any_element()
        } else if multiple {
            let chips = chosen.iter().map(|value| {
                let label = label_of(value).unwrap_or_else(|| value.clone());
                let (on_change, value) = (on_change.clone(), value.clone());
                // shadcn's chip: 21px, `rounded-sm`, muted, 12px medium text, an x at 50%.
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .h(px(21.0))
                    .pl(px(6.0))
                    .rounded(theme.radius_sm())
                    .bg(muted)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(label)
                    .child(
                        div()
                            .id(SharedString::from(format!("remove-{value}")))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(24.0))
                            .ml(px(-4.0))
                            .rounded(theme.radius_md())
                            .opacity(0.5)
                            .hover(|style| style.opacity(1.0))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, window, cx| {
                                if let Some(on_change) = &on_change {
                                    on_change(&value, window, cx);
                                }
                            })
                            .child(svg().data(X).size(px(12.0)).text_color(fg)),
                    )
            });
            let set_open = set_open.clone();
            div()
                .id("combobox-chips")
                .relative()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .w(width)
                .min_h(px(32.0))
                .px(if has_value { px(4.0) } else { px(10.0) })
                .py_1()
                .rounded(radius)
                .border_1()
                .border_color(border_color)
                .when(dark, |this| this.bg(input_color.opacity(0.3)))
                .text_sm()
                .when(disabled, |this| this.opacity(0.5))
                .on_click(move |_, window, cx| {
                    if !open {
                        set_open(true, window, cx);
                    }
                })
                .children(chips)
                .child(field_input)
                .when_some(ring_color, |this, color| this.child(focus_ring(radius, color)))
                .into_any_element()
        } else {
            div()
                .relative()
                .flex()
                .items_center()
                .w(width)
                .h(px(32.0))
                .rounded(radius)
                .border_1()
                .border_color(border_color)
                .when(dark, |this| this.bg(input_color.opacity(0.3)))
                .when(disabled, |this| this.opacity(0.5))
                .when_some(self.leading, |this, leading| {
                    this.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .pl_2()
                            .text_color(muted_fg)
                            .child(leading),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pl(if has_leading { px(6.0) } else { px(10.0) })
                        .pr(px(6.0))
                        .text_sm()
                        .child(field_input),
                )
                .when(chevron.is_some() || clear.is_some(), |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .pr_2()
                            .children(clear)
                            .children(chevron),
                    )
                })
                .when_some(ring_color, |this, color| this.child(focus_ring(radius, color)))
                .into_any_element()
        };

        // The list rows.
        let mut option_ix = 0;
        let row_elements: Vec<AnyElement> = rows
            .into_iter()
            .map(|row| match row.row {
                VisibleRow::Label(label) => div()
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .px_2()
                    .text_xs()
                    .text_color(muted_fg)
                    .child(label)
                    .into_any_element(),
                VisibleRow::Separator => div().mx(px(-4.0)).my_1().h(px(1.0)).bg(border).into_any_element(),
                VisibleRow::Option(option) => {
                    let ix = row.option_ix.unwrap_or(option_ix);
                    option_ix = ix + 1;
                    let active = highlighted == Some(ix) && !option.disabled;
                    let is_chosen = chosen.contains(&option.value);
                    let (hover_state, choose, value) = (state.clone(), choose.clone(), option.value.clone());
                    div()
                        .id(("combobox-option", ix))
                        .relative()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_h(px(28.0))
                        .py_1()
                        .pl(px(6.0))
                        .pr(px(32.0))
                        .rounded(theme.radius_md())
                        .text_sm()
                        .text_color(fg)
                        .when(active, |this| this.bg(accent).text_color(accent_fg))
                        .when(option.disabled, |this| this.opacity(0.5))
                        .when(!option.disabled, |this| {
                            this.on_mouse_move(move |_, _, cx| {
                                if hover_state.read(cx).highlighted != Some(ix) {
                                    hover_state.update(cx, |state, cx| {
                                        state.highlighted = Some(ix);
                                        state.keyboard = false;
                                        cx.notify();
                                    });
                                }
                            })
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, window, cx| choose(&value, window, cx))
                        })
                        .map(|this| match option.description {
                            // A title over a muted line (`Item size="xs"`), with the item's 1px
                            // transparent border.
                            Some(description) => this.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .p(px(1.0))
                                    .child(
                                        div()
                                            .line_height(px(19.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap()
                                            .child(option.label),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .line_height(px(18.0))
                                            .text_color(muted_fg)
                                            .child(description),
                                    ),
                            ),
                            None => this.child(div().flex_1().whitespace_nowrap().child(option.label)),
                        })
                        .when(is_chosen, |this| {
                            this.child(
                                svg()
                                    .data(CHECK)
                                    .absolute()
                                    .right_2()
                                    .size(px(16.0))
                                    .text_color(if active { accent_fg } else { fg }),
                            )
                        })
                        .into_any_element()
                }
            })
            .collect();

        let popup_search = self.popup;
        let content = anchor.filter(|_| frame.visible()).map(|bounds| {
            let viewport = window.viewport_size();
            let list_height = (content_height).min(LIST_MAX_HEIGHT);
            if let Some(ix) = highlighted.filter(|_| keyboard) {
                let (top, height) = (options[ix].2, options[ix].3);
                let offset = -scroll.offset().y;
                if top - px(4.0) < offset {
                    scroll.set_offset(point(px(0.0), -(top - px(4.0))));
                } else if top + height + px(4.0) > offset + list_height {
                    scroll.set_offset(point(px(0.0), -(top + height + px(4.0) - list_height)));
                }
            }
            let close = set_open.clone();
            // `min-w-[calc(var(--anchor-width)+--spacing(7))]` against the input itself, which
            // makes the list as wide as a plain field and 28px wider than a popup button.
            let content_width = self
                .content_width
                .unwrap_or(if popup_search { width + px(28.0) } else { width });
            let list = div()
                .id("combobox-list")
                .h(list_height)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .when(!options.is_empty(), |this| this.p_1())
                .when(options.is_empty(), |this| {
                    this.child(
                        div()
                            .flex()
                            .justify_center()
                            .py_2()
                            .text_sm()
                            .text_color(muted_fg)
                            .child(self.empty.clone()),
                    )
                })
                .children(row_elements);
            let panel = div()
                .occlude()
                .w(content_width)
                .max_h(viewport.height - WINDOW_MARGIN * 2.0)
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(radius)
                .bg(theme.background)
                .text_color(fg)
                .text_sm()
                .line_height(px(20.0))
                .shadow(popup_shadow(fg))
                .when(open, |this| {
                    this.on_mouse_down_out(move |event, window, cx| {
                        if !bounds.contains(&event.position) {
                            close(false, window, cx);
                        }
                    })
                })
                .when(popup_search, |this| {
                    // The search field inside the list: input/30, 32px, 4px from the edges.
                    this.child(
                        div().p_1().pb_0().child(
                            div()
                                .relative()
                                .flex()
                                .items_center()
                                .h(px(32.0))
                                .rounded(radius)
                                .border_1()
                                .border_color(if focused { theme.ring } else { input_color.opacity(0.3) })
                                .bg(input_color.opacity(0.3))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .pl(px(10.0))
                                        .pr(px(6.0))
                                        .text_sm()
                                        .child(input.clone()),
                                )
                                .when(focused, |this| this.child(focus_ring(radius, theme.ring.opacity(0.5)))),
                        ),
                    )
                })
                .child(list);
            let (anchor_corner, corner, _) = placement(Side::Bottom, Align::Start);
            deferred(
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor_corner)
                    .offset(point(px(0.0), SIDE_OFFSET))
                    // Without room below, the list opens above the field, as Base UI flips it.
                    .snap_to_window_with_margin(WINDOW_MARGIN)
                    .child(animate_overlay(panel, Side::Bottom, frame, SLIDE_IN)),
            )
            .with_priority(1)
        });

        // In popup mode the search field is in the list; it focuses when the list opens.
        if self.popup && just_opened {
            let focus = input_focus.clone();
            window.on_next_frame(move |window, cx| window.focus(&focus, cx));
        }

        let measure = state.clone();
        div()
            .flex()
            .capture_key_down(on_key)
            .on_children_prepainted(move |bounds, _, cx| {
                measure.update(cx, |state, cx| {
                    let first = bounds.first().copied();
                    if state.anchor != first {
                        state.anchor = first;
                        cx.notify();
                    }
                });
            })
            .child(field)
            .children(content)
    }
}
