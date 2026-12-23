use std::rc::Rc;

use gpui::{
    anchored, deferred, div, point, prelude::*, px, Anchor, AnyElement, App, Bounds, ElementId, FontWeight, Pixels,
    SharedString, Window,
};

use crate::android::kit::{
    clock, colors, elevation_2, modal_focus, on_back, text, Motion, TypeScale, SPRING,
};
use crate::icons::icon;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// One choice in a [`Menu`]: a label, an optional leading icon and trailing text (such as a
/// keyboard shortcut), and what it does.
pub struct MenuItem {
    label: SharedString,
    icon: Option<&'static [u8]>,
    trailing: Option<SharedString>,
    disabled: bool,
    selected: bool,
    handler: Option<Handler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), icon: None, trailing: None, disabled: false, selected: false, handler: None }
    }

    /// A 20dp icon before the label, such as `symbols::SHARE`.
    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Text at the end of the row, such as "Ctrl+A".
    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Greyed out and not tappable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Filled, for the current choice in a menu that picks one (such as a sort order).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Runs when the item is tapped, after the menu starts closing.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.handler = Some(Rc::new(handler));
        self
    }
}

enum Entry {
    Item(MenuItem),
    Divider,
}

struct MenuState {
    shown: Motion,
    was_open: bool,
    trigger: Option<Bounds<Pixels>>,
}

/// A short list of choices on a floating surface, opened by the button it belongs to, such as an
/// app bar's "more" button. It wraps that button: tapping the button calls `on_open_change` with
/// the new state, as do choosing an item, tapping outside and Back. The parent owns `open`.
///
/// It opens below the button, aligned with whichever of its edges is nearer the screen's side,
/// and moves above it when there's no room below.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    open: bool,
    trigger: AnyElement,
    entries: Vec<Entry>,
    on_open_change: Option<OpenHandler>,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>, open: bool, trigger: impl IntoElement) -> Self {
        Self { id: id.into(), open, trigger: trigger.into_any_element(), entries: Vec::new(), on_open_change: None }
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// A line between groups of items.
    pub fn divider(mut self) -> Self {
        self.entries.push(Entry::Divider);
        self
    }

    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| MenuState {
            shown: Motion::new(0.0),
            was_open: false,
            trigger: None,
        });
        let now = clock(cx);
        let open = self.open;
        let (shown, moving, trigger_bounds) = state.update(cx, |state, _| {
            if open != state.was_open {
                state.shown.animate_with(if open { 100.0 } else { 0.0 }, SPRING);
            }
            state.was_open = open;
            let moving = state.shown.tick(now);
            (state.shown.value().clamp(0.0, 100.0) / 100.0, moving, state.trigger)
        });
        if moving {
            window.request_animation_frame();
        }

        let on_open_change = self.on_open_change;
        let trigger = div()
            .id("menu-trigger")
            .flex_none()
            .when_some(on_open_change.clone(), |this, handler| {
                this.on_click(move |_, window, cx| handler(&!open, window, cx))
            })
            .child(self.trigger);

        let focus = modal_focus((self.id.clone(), "focus"), open, window, cx);
        let visible = open || shown > 0.01 || moving;
        let popup = trigger_bounds.filter(|_| visible).map(|bounds| {
            let c = colors(cx);
            let close: Option<Handler> = on_open_change.clone().map(|handler| {
                Rc::new(move |window: &mut Window, cx: &mut App| handler(&false, window, cx)) as Handler
            });
            let mut index: usize = 0;
            let rows = self.entries.into_iter().map(|entry| match entry {
                Entry::Divider => div().my(px(8.0)).h(px(1.0)).bg(c.outline_variant).into_any_element(),
                Entry::Item(item) => {
                    index += 1;
                    let close = close.clone();
                    let enabled = !item.disabled && open;
                    let (fg, fill) = if item.selected {
                        (c.on_secondary_container, Some(c.secondary_container))
                    } else {
                        (c.on_surface, None)
                    };
                    let dim = if item.disabled { 0.38 } else { 1.0 };
                    let group: SharedString = format!("android-menu-item-{index}").into();
                    div()
                        .id(("menu-item", index))
                        .group(group.clone())
                        .h(px(48.0))
                        .py(px(2.0))
                        .px(px(4.0))
                        .when(enabled, |this| this.cursor_pointer())
                        .child(
                            div()
                                .id("layer")
                                .size_full()
                                .px(px(12.0))
                                .rounded(px(12.0))
                                .when_some(fill, |this, fill| this.bg(fill))
                                .when(enabled, |this| {
                                    this.group_hover(group.clone(), |s| s.bg(fg.opacity(0.08)))
                                        .group_active(group, |s| s.bg(fg.opacity(0.10)))
                                })
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .opacity(dim)
                                .children(item.icon.map(|data| {
                                    icon(data).size(px(20.0)).text_color(if item.selected { fg } else { c.on_surface_variant })
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .type_scale(text::LABEL_LARGE)
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(fg)
                                        .truncate()
                                        .child(item.label),
                                )
                                .children(item.trailing.map(|trailing| {
                                    div().type_scale(text::LABEL_LARGE).text_color(c.on_surface_variant).child(trailing)
                                })),
                        )
                        .when(enabled, |this| {
                            let handler = item.handler;
                            this.on_click(move |_, window, cx| {
                                if let Some(close) = &close {
                                    close(window, cx);
                                }
                                if let Some(handler) = &handler {
                                    handler(window, cx);
                                }
                            })
                        })
                        .into_any_element()
                }
            });

            let outside = close.clone();
            let panel = div()
                .id("menu-panel")
                .track_focus(&focus)
                .when(open, |this| this.occlude())
                .min_w(px(112.0))
                .max_w(px(280.0))
                .py(px(2.0))
                .rounded(px(16.0))
                .bg(c.surface_container)
                .shadow(elevation_2())
                .font_family(text::FONT)
                .flex()
                .flex_col()
                // Grows down out of the button as it fades in.
                .opacity(shown)
                .mt(px((shown - 1.0) * 8.0))
                .children(rows)
                .when(open, |this| {
                    this.on_mouse_down_out(move |event, window, cx| {
                        // A tap on the button is left to its click handler, which closes the menu.
                        if !bounds.contains(&event.position) {
                            if let Some(close) = &outside {
                                close(window, cx);
                            }
                        }
                    })
                });
            let panel = on_back(panel, close.filter(|_| open));

            let start_side = bounds.center().x < window.viewport_size().width / 2.0;
            let (anchor, corner) =
                if start_side { (Anchor::TopLeft, Anchor::BottomLeft) } else { (Anchor::TopRight, Anchor::BottomRight) };
            deferred(
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor)
                    .offset(point(px(0.0), px(0.0)))
                    .snap_to_window_with_margin(px(8.0))
                    .child(panel),
            )
            .with_priority(2)
        });

        div()
            .flex_none()
            .on_children_prepainted(move |bounds, _, cx| {
                let first = bounds.first().copied();
                state.update(cx, |state, cx| {
                    if state.trigger != first {
                        state.trigger = first;
                        cx.notify();
                    }
                });
            })
            .id(self.id)
            .child(trigger)
            .children(popup)
    }
}
