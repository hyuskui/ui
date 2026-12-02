use std::{rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, point, prelude::*, px, svg, AnyElement, App, Bounds, BoxShadow, ElementId, FocusHandle,
    FontWeight, Hsla, Pixels, ScrollHandle, SharedString, Window,
};

use crate::icons::{CHECK, CHEVRON_DOWN, CHEVRON_UP};
use crate::theme::{focus_visible, ActiveTheme, FocusRing};
use crate::touch::{is_touch, safe_area, MIN_TAP};
use crate::ui::input::focus_ring;
use crate::ui::popover::{
    animate_overlay, ease, focus_when_mounted, placement, return_focus, Align, Presence, Side, Transition, SLIDE_IN,
};

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// shadcn's select content animates in and out over 100ms (`duration-100`).
const TRANSITION: Transition = Transition {
    enter: Duration::from_millis(100),
    exit: Duration::from_millis(100),
    easing: ease,
};
/// Rows of the list, as shadcn's nova style sizes them.
const ITEM_HEIGHT: Pixels = px(28.0);
const LABEL_HEIGHT: Pixels = px(24.0);
/// Each group pads its rows by 4px (`p-1`).
const GROUP_PADDING: Pixels = px(4.0);
/// A separator is 1px with 4px above and below (`my-1`).
const SEPARATOR_HEIGHT: Pixels = px(9.0);
/// The list never touches the window edge.
const WINDOW_MARGIN: Pixels = px(8.0);

/// One choice. `value` is what `on_change` receives; `label` is what the user sees.
pub struct SelectOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    /// Stands for "no value", like an item with `value={null}` in shadcn/ui.
    none: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            none: false,
        }
    }

    /// The choice that clears the select, such as "Select a fruit". It is checked while the
    /// value is `None`, the trigger shows its label in muted text, and picking it sends an
    /// empty value to `on_change`.
    pub fn none(label: impl Into<SharedString>) -> Self {
        Self {
            value: SharedString::default(),
            label: label.into(),
            disabled: false,
            none: true,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

enum SelectEntry {
    Option(SelectOption),
    Label(SharedString),
    Separator,
}

/// A trigger showing the chosen value and a list to pick from. The parent owns `value` and `open`.
/// The trigger is a tab stop; Enter, Space or the arrow keys open the list.
///
/// Like shadcn/ui's select, the list opens over the trigger with the chosen item lined up on
/// it; [`align_item_with_trigger(false)`](Self::align_item_with_trigger) opens it below
/// instead. Labels start groups, and separators end them.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    value: Option<SharedString>,
    open: bool,
    entries: Vec<SelectEntry>,
    placeholder: SharedString,
    width: Pixels,
    small: bool,
    align_item: bool,
    disabled: bool,
    invalid: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

/// The highlighted row is transient keyboard/pointer state, and both focus handles have to
/// outlive a frame for keys to reach them, so they live here rather than with the parent.
struct SelectState {
    trigger_focus: FocusHandle,
    list_focus: FocusHandle,
    /// Index into the entries.
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    was_open: bool,
    trigger_bounds: Option<Bounds<Pixels>>,
    presence: Presence,
    /// The highlight last moved by the keyboard, so the list scrolls to keep it in view.
    keyboard: bool,
    /// Set on opening: scroll the list so the row lined up on the trigger shows there.
    align_scroll: bool,
    /// While a host (the docs previews) grows its frame for the list: the window size and time
    /// at opening. The list waits, unplaced, until the window changes or `HOST_WAIT` passes.
    opened: Option<(gpui::Size<Pixels>, Duration)>,
    visible: bool,
}

/// How long an opening list waits for a host to grow the frame, as Popover does.
const HOST_WAIT: Duration = Duration::from_millis(150);

impl Select {
    pub fn new(id: impl Into<ElementId>, value: Option<SharedString>, open: bool) -> Self {
        Self {
            id: id.into(),
            value,
            open,
            entries: Vec::new(),
            placeholder: "Select an option".into(),
            width: px(180.0),
            small: false,
            align_item: true,
            disabled: false,
            invalid: false,
            focus_handle: None,
            on_change: None,
            on_open_change: None,
        }
    }

    pub fn option(mut self, option: SelectOption) -> Self {
        self.entries.push(SelectEntry::Option(option));
        self
    }

    /// A heading that starts a group of the options after it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(SelectEntry::Label(label.into()));
        self
    }

    /// A line that ends the group above it.
    pub fn separator(mut self) -> Self {
        self.entries.push(SelectEntry::Separator);
        self
    }

    /// Shown on the trigger, in muted text, while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Width of both the trigger and the list.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// The 28px trigger, shadcn's `size="sm"`; the default is 32px.
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Opens the list over the trigger with the chosen item on it (the default), or below the
    /// trigger when `false`.
    pub fn align_item_with_trigger(mut self, align: bool) -> Self {
        self.align_item = align;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a destructive border and ring, like `aria-invalid` on shadcn/ui's trigger.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Focus the trigger through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Receives the chosen option's value (empty for a [`SelectOption::none`]).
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

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let open = self.open && !disabled;
        let is_chosen = |option: &SelectOption| match &self.value {
            Some(value) if !value.is_empty() => !option.none && &option.value == value,
            _ => option.none,
        };
        let selected = self
            .entries
            .iter()
            .position(|entry| matches!(entry, SelectEntry::Option(option) if is_chosen(option)));
        // Entry index and value of each option the keyboard can land on.
        let enabled: Rc<Vec<(usize, SharedString)>> = Rc::new(
            self.entries
                .iter()
                .enumerate()
                .filter_map(|(ix, entry)| match entry {
                    SelectEntry::Option(option) if !option.disabled => Some((ix, option.value.clone())),
                    _ => None,
                })
                .collect(),
        );

        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| SelectState {
            trigger_focus: cx.focus_handle(),
            list_focus: cx.focus_handle(),
            highlighted: None,
            scroll: ScrollHandle::new(),
            was_open: false,
            trigger_bounds: None,
            presence: Presence::default(),
            keyboard: false,
            align_scroll: false,
            opened: None,
            visible: false,
        });
        let align_item = self.align_item;
        let (
            trigger_focus,
            list_focus,
            highlighted,
            scroll,
            just_opened,
            trigger_bounds,
            frame,
            keyboard,
            align_scroll,
        ) = state.update(cx, |state, cx| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            if just_opened {
                // Opening lands on the current choice, as Base UI does.
                state.highlighted = selected.or(enabled.first().map(|(ix, _)| *ix));
                state.scroll.set_offset(point(px(0.0), px(0.0)));
                state.keyboard = false;
                state.align_scroll = true;
            }
            // The app can change the options while the list is open; a highlight that no longer
            // names an enabled option moves to the first one instead of pointing past the end.
            if state.highlighted.is_some_and(|ix| !enabled.iter().any(|(e, _)| *e == ix)) {
                state.highlighted = enabled.first().map(|(ix, _)| *ix);
            }
            // Lined up on the trigger, the list appears and goes without animating
            // (`data-[align-trigger=true]:animate-none`).
            let transition = if align_item {
                Transition {
                    enter: Duration::ZERO,
                    exit: Duration::ZERO,
                    easing: ease,
                }
            } else {
                TRANSITION
            };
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
            let frame = state.presence.update(open && !waiting, transition, window, cx);
            state.visible = frame.visible();
            // Counts as an overlay while waiting too, since that is what grows the frame.
            if state.trigger_bounds.is_some() && (frame.visible() || waiting) {
                crate::theme::mark_overlay(cx);
            }
            (
                state.trigger_focus.clone(),
                state.list_focus.clone(),
                state.highlighted,
                state.scroll.clone(),
                just_opened,
                state.trigger_bounds,
                frame,
                state.keyboard,
                std::mem::take(&mut state.align_scroll),
            )
        });
        let trigger_focus = self.focus_handle.unwrap_or(trigger_focus).tab_stop(!disabled);
        if just_opened {
            focus_when_mounted(list_focus.clone(), window);
        }

        // Like CSS `:focus-visible`: the ring shows for keyboard use and after the form moves focus
        // here, not after a click.
        let trigger_focused = focus_visible(&trigger_focus, window, cx);
        // On touch the list opens as a bottom sheet with 44pt rows; see `crate::touch`.
        let touch = is_touch(cx);
        let item_height = if touch { px(MIN_TAP) } else { ITEM_HEIGHT };
        let theme = cx.theme();
        let dark = theme.background.l < 0.5;
        let (accent, accent_fg, muted_fg, border, foreground, input) = (
            theme.accent,
            theme.accent_foreground,
            theme.muted_foreground,
            theme.border,
            theme.foreground,
            theme.input,
        );
        let (on_change, on_open_change) = (self.on_change, self.on_open_change);

        // Picking an option hands focus back to the trigger, so the keyboard can reopen it.
        let choose: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let (on_change, on_open_change, trigger_focus) =
                (on_change.clone(), on_open_change.clone(), trigger_focus.clone());
            Rc::new(move |value, window, cx| {
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
                if let Some(on_open_change) = &on_open_change {
                    on_open_change(&false, window, cx);
                }
                window.focus(&trigger_focus, cx);
            })
        };

        // The none option shows on the trigger like a placeholder.
        let current = selected.and_then(|ix| match &self.entries[ix] {
            SelectEntry::Option(option) => Some((option.label.clone(), option.none)),
            _ => None,
        });
        let (label, placeholder) = match current {
            Some((label, none)) => (label, none),
            None => (self.placeholder.clone(), true),
        };
        // shadcn's nova trigger: 32px (28px small), 10px corners (8px small), no fill on light
        // themes and input/30 on dark ones.
        let trigger = div()
            .id("select-trigger")
            .flex()
            .items_center()
            .justify_between()
            .gap(px(6.0))
            .w(self.width)
            .h(if touch {
                px(MIN_TAP)
            } else if self.small {
                px(28.0)
            } else {
                px(32.0)
            })
            .pl(px(10.0))
            .pr_2()
            .rounded(if self.small {
                theme.radius_md().min(px(10.0))
            } else {
                theme.radius_lg()
            })
            .border_1()
            .border_color(match (self.invalid, trigger_focused) {
                (true, _) => theme.destructive,
                (false, true) => theme.ring,
                (false, false) => input,
            })
            .when(dark, |this| this.bg(input.opacity(0.3)))
            .text_sm()
            // `aria-invalid:ring-3` shows without focus; a focused trigger shows the ring color's.
            .relative()
            .map(|this| {
                let ring = match (self.invalid, trigger_focused) {
                    (true, _) => Some(theme.destructive.opacity(if dark { 0.4 } else { 0.2 })),
                    (false, true) => Some(theme.ring.opacity(0.5)),
                    (false, false) => None,
                };
                let radius = if self.small {
                    theme.radius_md().min(px(10.0))
                } else {
                    theme.radius_lg()
                };
                this.when_some(ring, |this, color| this.child(focus_ring(radius, color)))
            })
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| {
                this.cursor_pointer()
                    .when(dark, |this| this.hover(move |style| style.bg(input.opacity(0.5))))
            })
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .text_color(if placeholder { muted_fg } else { foreground })
                    .child(label),
            )
            .child(svg().data(CHEVRON_DOWN).flex_none().size(px(16.0)).text_color(muted_fg));

        // Rows grouped as shadcn renders them: each group pads its rows by 4px, a separator sits
        // between groups. Where each entry's row starts is kept to line the list up on the trigger.
        let mut tops: Vec<Pixels> = vec![px(0.0); self.entries.len()];
        let mut blocks: Vec<AnyElement> = Vec::new();
        let mut group: Vec<AnyElement> = Vec::new();
        let mut y = px(0.0);
        let mut in_group = false;
        let close_group =
            |group: &mut Vec<AnyElement>, blocks: &mut Vec<AnyElement>, y: &mut Pixels, in_group: &mut bool| {
                if *in_group {
                    blocks.push(
                        div()
                            .flex()
                            .flex_col()
                            .p(GROUP_PADDING)
                            .children(group.drain(..))
                            .into_any_element(),
                    );
                    *y += GROUP_PADDING;
                    *in_group = false;
                }
            };
        for (ix, entry) in self.entries.into_iter().enumerate() {
            match entry {
                SelectEntry::Separator => {
                    close_group(&mut group, &mut blocks, &mut y, &mut in_group);
                    blocks.push(div().my_1().h(px(1.0)).bg(border).into_any_element());
                    y += SEPARATOR_HEIGHT;
                }
                SelectEntry::Label(label) => {
                    close_group(&mut group, &mut blocks, &mut y, &mut in_group);
                    in_group = true;
                    y += GROUP_PADDING;
                    tops[ix] = y;
                    y += LABEL_HEIGHT;
                    group.push(
                        div()
                            .h(LABEL_HEIGHT)
                            .flex()
                            .items_center()
                            .px(px(6.0))
                            .text_xs()
                            .text_color(muted_fg)
                            .child(label)
                            .into_any_element(),
                    );
                }
                SelectEntry::Option(option) => {
                    if !in_group {
                        in_group = true;
                        y += GROUP_PADDING;
                    }
                    tops[ix] = y;
                    y += item_height;
                    let active = highlighted == Some(ix) && !option.disabled;
                    let is_selected = selected == Some(ix);
                    let hover_state = state.clone();
                    let choose = choose.clone();
                    let value = option.value.clone();
                    group.push(
                        div()
                            .id(("select-option", ix))
                            .relative()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .h(item_height)
                            .when(touch, |this| this.text_base())
                            .pl(px(6.0))
                            .pr(px(32.0))
                            .rounded(theme.radius_md())
                            .text_sm()
                            .text_color(foreground)
                            .when(active, |this| this.bg(accent).text_color(accent_fg))
                            .when(option.disabled, |this| this.opacity(0.5))
                            .when(!option.disabled, |this| {
                                // The pointer and the arrow keys share one highlight, as in Base UI.
                                this.on_mouse_move(move |_, _, cx| {
                                    if hover_state.read(cx).highlighted != Some(ix) {
                                        hover_state.update(cx, |state, cx| {
                                            state.highlighted = Some(ix);
                                            state.keyboard = false;
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_click(move |_, window, cx| choose(&value, window, cx))
                            })
                            .child(div().flex_1().whitespace_nowrap().child(option.label))
                            .when(is_selected, |this| {
                                this.child(
                                    svg()
                                        .data(CHECK)
                                        .absolute()
                                        .right_2()
                                        .size(px(16.0))
                                        .text_color(if active { accent_fg } else { foreground }),
                                )
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        close_group(&mut group, &mut blocks, &mut y, &mut in_group);
        let content_height = y;

        let list = {
            let (state, enabled, choose) = (state.clone(), enabled.clone(), choose.clone());
            div()
                .id("select-list")
                .track_focus(&list_focus)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .font_weight(FontWeight::NORMAL)
                .on_key_down(move |event, window, cx| {
                    let current = state.read(cx).highlighted;
                    match event.keystroke.key.as_str() {
                        "up" | "down" => {
                            let next = if event.keystroke.key == "down" {
                                enabled
                                    .iter()
                                    .map(|(ix, _)| *ix)
                                    .find(|ix| current.is_none_or(|c| *ix > c))
                            } else {
                                enabled
                                    .iter()
                                    .map(|(ix, _)| *ix)
                                    .rev()
                                    .find(|ix| current.is_none_or(|c| *ix < c))
                            };
                            if let Some(next) = next {
                                state.update(cx, |state, cx| {
                                    state.highlighted = Some(next);
                                    state.keyboard = true;
                                    cx.notify();
                                });
                            }
                        }
                        "enter" | "space" => {
                            let value = enabled
                                .iter()
                                .find(|(ix, _)| Some(*ix) == current)
                                .map(|(_, v)| v.clone());
                            if let Some(value) = value {
                                choose(&value, window, cx);
                            }
                        }
                        _ => return,
                    }
                    cx.stop_propagation();
                })
                .child(div().flex().flex_col().children(blocks))
        };

        // Asks the parent to open or close, and hands focus back to the trigger on closing
        // from inside the list.
        let set_open: Option<OpenChangeHandler> = on_open_change.clone().filter(|_| !disabled).map(|handler| {
            let focus = trigger_focus.clone();
            Rc::new(move |open: &bool, window: &mut Window, cx: &mut App| {
                handler(open, window, cx);
                return_focus(*open, &focus, window, cx);
            }) as OpenChangeHandler
        });

        let content = trigger_bounds.filter(|_| frame.visible()).map(|bounds| {
            let viewport = window.viewport_size();
            let room = viewport.height - WINDOW_MARGIN * 2.0;
            let height = content_height.min(room);
            // The chosen (else first) row is drawn over the trigger, 1px down so its text sits
            // where the trigger's does.
            let aligned_row = selected.or(enabled.first().map(|(ix, _)| *ix));
            let close = set_open.clone();
            let escape = set_open.clone();
            if let Some(top) = highlighted.filter(|_| keyboard).and_then(|ix| tops.get(ix).copied()) {
                let bottom = top + item_height;
                let offset = -scroll.offset().y;
                if top < offset {
                    scroll.set_offset(point(px(0.0), -top));
                } else if bottom > offset + height {
                    scroll.set_offset(point(px(0.0), -(bottom - height)));
                }
            }
            // Scroll arrows show where the list runs past its box.
            let offset = -scroll.offset().y;
            let max = scroll.max_offset().y;
            let arrow = |data: &'static [u8]| {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(px(24.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme.background)
                    .child(svg().data(data).size(px(16.0)).text_color(foreground))
            };
            // On touch the list goes in the sheet instead of the anchored panel.
            let (list, panel_list_touch) = if touch { (div().id("select-list-empty"), list) } else { (list, div().id("select-list-empty")) };
            let panel = div()
                .when(open, |this| this.occlude())
                .relative()
                .w(self.width)
                .h(height)
                .overflow_hidden()
                .rounded(theme.radius_lg())
                .bg(theme.background)
                .text_color(foreground)
                .text_sm()
                .line_height(px(20.0))
                // shadcn's `ring-1 ring-foreground/10 shadow-md`.
                .shadow(vec![
                    ring(foreground.opacity(0.1), px(1.0)),
                    BoxShadow {
                        color: gpui::black().opacity(0.1),
                        offset: point(px(0.), px(4.)),
                        blur_radius: px(6.),
                        spread_radius: px(-1.),
                        inset: false,
                    },
                    BoxShadow {
                        color: gpui::black().opacity(0.1),
                        offset: point(px(0.), px(2.)),
                        blur_radius: px(4.),
                        spread_radius: px(-2.),
                        inset: false,
                    },
                ])
                // Mousedown on the trigger is left to its click handler, or it would close
                // here and reopen on mouseup.
                .when(open, |this| {
                    this.on_mouse_down_out(move |event, window, cx| {
                        if !bounds.contains(&event.position) {
                            if let Some(close) = &close {
                                close(&false, window, cx);
                            }
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "escape" {
                            if let Some(escape) = &escape {
                                escape(&false, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                    .on_scroll(|_, window, _| window.refresh())
                })
                .child(list)
                .when(offset > px(0.5), |this| this.child(arrow(CHEVRON_UP).top_0()))
                .when(offset < max - px(0.5), |this| {
                    this.child(arrow(CHEVRON_DOWN).bottom_0())
                });

            if touch {
                // A bottom sheet over a dimmed page, like an iOS picker: tap outside to close.
                let close = set_open.clone();
                let chrome = px(20.0) + safe_area(window, cx).bottom.max(px(12.0));
                let sheet_height = (content_height + chrome).min(viewport.height * 0.6);
                let sheet = div()
                    .occlude()
                    .w_full()
                    .h(sheet_height)
                    .flex()
                    .flex_col()
                    .rounded_t(px(12.0))
                    .bg(theme.background)
                    .text_color(foreground)
                    .pb(chrome - px(20.0))
                    .child(
                        div()
                            .h(px(20.0))
                            .flex()
                            .justify_center()
                            .pt(px(6.0))
                            .child(div().w(px(36.0)).h(px(5.0)).rounded_full().bg(muted_fg.opacity(0.35))),
                    )
                    .child(div().flex_1().min_h_0().px_2().child(panel_list_touch));
                let layer = div()
                    .w(viewport.width)
                    .h(viewport.height)
                    .flex()
                    .flex_col()
                    .justify_end()
                    .child(
                        div()
                            .id("select-scrim")
                            .absolute()
                            .inset_0()
                            .occlude()
                            .bg(gpui::black().opacity(0.4))
                            .on_click(move |_, window, cx| {
                                if let Some(close) = &close {
                                    close(&false, window, cx);
                                }
                            }),
                    )
                    .child(animate_overlay(sheet, Side::Bottom, frame, SLIDE_IN));
                return deferred(anchored().position(point(px(0.0), px(0.0))).child(layer)).with_priority(1);
            }
            let anchored = if align_item {
                let row_top = aligned_row.and_then(|ix| tops.get(ix).copied()).unwrap_or(px(0.0));
                let wanted = bounds.top() + px(1.0) - row_top;
                let top = wanted.max(WINDOW_MARGIN).min(viewport.height - WINDOW_MARGIN - height);
                // Pushed down by the window edge, the list scrolls instead, so the row still
                // lands on the trigger, as Base UI does.
                if align_scroll && top > wanted {
                    scroll.set_offset(point(px(0.0), -(top - wanted)));
                }
                anchored().position(point(bounds.left(), top)).child(panel)
            } else {
                let (anchor, corner, offset) = placement(Side::Bottom, Align::Start);
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor)
                    .offset(offset)
                    .snap_to_window_with_margin(WINDOW_MARGIN)
                    .child(animate_overlay(panel, Side::Bottom, frame, SLIDE_IN))
            };
            deferred(anchored).with_priority(1)
        });

        let trigger = div()
            .id("select-trigger-hit")
            .when_some(set_open.clone(), |this, set_open| {
                this.on_click(move |_, window, cx| set_open(&!open, window, cx))
            })
            .child(trigger);

        // The trigger's focus is tracked around the whole select, which the list renders inside
        // even though it floats elsewhere: focus in the list still counts as in the select, so
        // a form doesn't see the select blur when it opens.
        let measure = state.clone();
        div()
            .flex()
            .on_children_prepainted(move |bounds, _, cx| {
                measure.update(cx, |state, cx| {
                    let first = bounds.first().copied();
                    if state.trigger_bounds != first {
                        state.trigger_bounds = first;
                        cx.notify();
                    }
                });
            })
            .when(!disabled, |this| {
                let open_handler = on_open_change.clone();
                this.track_focus(&trigger_focus)
                    .end_visible_focus_on_press(&trigger_focus, cx)
                    .on_key_down(move |event, window, cx| {
                        if !open && matches!(event.keystroke.key.as_str(), "down" | "up" | "enter" | "space") {
                            if let Some(handler) = &open_handler {
                                handler(&true, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
            })
            .child(trigger)
            .children(content)
    }
}
