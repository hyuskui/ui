use std::time::Duration;

use gpui::{
    anchored, deferred, div, prelude::*, px, AnyElement, App, Bounds, Context, ElementId, Pixels,
    Task, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::popover::{animate_overlay, placement, Align, Presence, Side, Transition, SLIDE_IN};

/// Radix's defaults: a deliberate hover opens the card, a brief exit doesn't close it.
const OPEN_DELAY: Duration = Duration::from_millis(700);
const CLOSE_DELAY: Duration = Duration::from_millis(300);

/// A preview card shown while the pointer rests on a link-like trigger.
/// It stays open while the pointer travels from the trigger onto the card.
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: Option<AnyElement>,
    children: Vec<AnyElement>,
    side: Side,
    align: Align,
    width: Pixels,
    open_delay: Duration,
    close_delay: Duration,
}

/// Hover intent with open/close delays needs a cancellable timer per trigger. That is pointer
/// state the app has no reason to own (shadcn leaves hover cards uncontrolled too), so it lives here.
#[derive(Default)]
struct HoverCardState {
    trigger_hovered: bool,
    card_hovered: bool,
    open: bool,
    trigger_bounds: Option<Bounds<Pixels>>,
    pending: Option<Task<()>>,
    /// Copied from the element on every render, so the latest builder values apply.
    open_delay: Duration,
    close_delay: Duration,
    /// Keeps the card up while it animates out.
    presence: Presence,
}

impl HoverCardState {
    /// Schedules the open state to follow the pointer after the matching delay.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let want = self.trigger_hovered || self.card_hovered;
        if want == self.open {
            self.pending = None;
            return;
        }
        let delay = if want { self.open_delay } else { self.close_delay };
        // Replacing the task drops, and so cancels, any earlier pending change.
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |state, cx| {
                state.open = want;
                cx.notify();
            })
            .ok();
        }));
    }
}

impl HoverCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            children: Vec::new(),
            side: Side::Bottom,
            align: Align::Center,
            width: px(256.0),
            open_delay: OPEN_DELAY,
            close_delay: CLOSE_DELAY,
        }
    }

    /// The element that opens the card on hover.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// How long the pointer must rest on the trigger before the card opens. Defaults to 700ms.
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.open_delay = delay;
        self
    }

    /// How long the card stays open after the pointer leaves it and the trigger. Defaults to
    /// 300ms; too short and the card closes while the pointer crosses the gap onto it.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = delay;
        self
    }
}

impl ParentElement for HoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| HoverCardState::default());
        let (open, trigger_bounds, frame) = state.update(cx, |state, cx| {
            state.open_delay = self.open_delay;
            state.close_delay = self.close_delay;
            let frame = state.presence.update(state.open, Transition::POPOVER, window, cx);
            (state.open, state.trigger_bounds, frame)
        });
        let theme = cx.theme();

        let side = self.side;
        let card = trigger_bounds.filter(|_| frame.visible()).map(|bounds| {
            let (anchor, corner, offset) = placement(self.side, self.align);
            let hover_state = state.clone();
            deferred(
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor)
                    .offset(offset)
                    .snap_to_window_with_margin(px(8.0))
                    .child(animate_overlay(
                        div()
                            .id("hover-card-content")
                            .when(open, |this| this.occlude())
                            .w(self.width)
                            .p_4()
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.background)
                            .text_color(theme.foreground)
                            .text_sm()
                            .shadow_md()
                            // A card animating out would never report the pointer leaving it
                            // once unmounted, so only an open card tracks hover.
                            .when(open, |this| {
                                this.on_hover(move |hovered, _, cx| {
                                    hover_state.update(cx, |state, cx| {
                                        state.card_hovered = *hovered;
                                        state.sync(cx);
                                    });
                                })
                            })
                            .children(self.children),
                        side,
                        frame,
                        SLIDE_IN,
                    )),
            )
            .with_priority(1)
        });

        let hover_state = state.clone();
        let trigger = div()
            .id("hover-card-trigger")
            .on_hover(move |hovered, _, cx| {
                hover_state.update(cx, |state, cx| {
                    state.trigger_hovered = *hovered;
                    state.sync(cx);
                });
            })
            .children(self.trigger);

        div()
            .flex()
            .on_children_prepainted(move |bounds, _, cx| {
                state.update(cx, |state, cx| {
                    let first = bounds.first().copied();
                    if state.trigger_bounds != first {
                        state.trigger_bounds = first;
                        cx.notify();
                    }
                });
            })
            .id(self.id)
            .child(trigger)
            .children(card)
    }
}
