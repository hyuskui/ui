use std::time::Duration;

use gpui::{
    anchored, canvas, deferred, div, prelude::*, px, AnyElement, App, Bounds, Context,
    DispatchPhase, ElementId, HitboxBehavior, MouseDownEvent, MouseExitEvent, MouseMoveEvent, Pixels, Point,
    ScrollEvent, Size, Task, TouchDragEvent, TouchPhase, Window,
};

use crate::theme::{ActiveTheme, OverlayHost};
use crate::ui::popover::{
    animate_overlay, animation_clock, box_shadow, content_shadow, fade_shadow, placement, placement_with, Align,
    Presence, Side, Transition, SLIDE_IN,
};

/// Base UI's preview card defaults: a deliberate hover opens the card, a brief exit doesn't
/// close it.
const OPEN_DELAY: Duration = Duration::from_millis(600);
const CLOSE_DELAY: Duration = Duration::from_millis(300);
/// shadcn's `HoverCardContent` defaults: 4px from the trigger, and shifted 4px along it.
const SIDE_OFFSET: Pixels = px(4.0);
const ALIGN_OFFSET: Pixels = px(4.0);
/// How long an opening card waits for a host to grow the frame before showing anyway.
const HOST_WAIT: Duration = Duration::from_millis(150);

/// How the card itself looks.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum HoverCardVariant {
    /// shadcn's base-nova style: `rounded-lg` corners, 10px padding, the popover background, a
    /// faint ring in place of a border, and a medium shadow.
    #[default]
    Default,
    /// shadcn's Rhea style: 22px corners, a faint ring in place of the border, and a large
    /// shadow, for cards that float over chat.
    Rhea,
}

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
    variant: HoverCardVariant,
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
    /// Whether the card was mounted last frame.
    visible: bool,
    /// Where the pointer was when the view last scrolled, to re-check the trigger's hover once
    /// the scrolled layout is in place.
    scrolled_at: Option<Point<Pixels>>,
    /// The window size and time when the card last opened, while it waits for the host to
    /// grow the frame.
    opened: Option<(Size<Pixels>, Duration)>,
    /// A finger touched down; the press that follows is a tap, not a mouse click.
    finger_down: bool,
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
            variant: HoverCardVariant::Default,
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

    pub fn variant(mut self, variant: HoverCardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How long the pointer must rest on the trigger before the card opens. Defaults to 600ms.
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
        let (trigger_bounds, frame, marked) = state.update(cx, |state, cx| {
            state.open_delay = self.open_delay;
            state.close_delay = self.close_delay;

            // A host that shows the view in a smaller frame, like the docs previews, grows the
            // frame to the page while an overlay is up.
            let hosted = cx.has_global::<OverlayHost>();

            // The frame grows a few frames after the card asks for it. Placed before that, the
            // card would flip away from the small frame's edge and then jump back, so an opening
            // card waits, unplaced and unpainted, until the window has grown (or briefly, in
            // case it never does).
            let now = animation_clock(cx);
            let viewport = window.viewport_size();
            if !state.open {
                state.opened = None;
            } else if state.opened.is_none() && !state.visible {
                state.opened = Some((viewport, now));
            }
            let waiting = state.open
                && hosted
                && state.opened.is_some_and(|(size, at)| size == viewport && now.saturating_sub(at) < HOST_WAIT);
            if !waiting {
                state.opened = None;
            } else {
                window.request_animation_frame();
            }

            let frame = state.presence.update(state.open && !waiting, Transition::CONTENT, window, cx);
            state.visible = frame.visible();
            // Counts as an overlay while waiting too, since that is what grows the frame.
            let marked = state.trigger_bounds.is_some() && (frame.visible() || waiting);
            (state.trigger_bounds, frame, marked)
        });
        if marked {
            crate::theme::mark_overlay(cx);
        }
        let theme = cx.theme();
        let rhea = self.variant == HoverCardVariant::Rhea;
        // Rhea's `ring-1 ring-foreground/5` (10% in dark mode) and `shadow-lg`. A ring is a
        // spread-only shadow, painted under the card's opaque fill.
        // The default style's `ring-1 ring-foreground/10` and `shadow-md`.
        let shadows = if rhea {
            let ring = theme.foreground.opacity(if theme.background.l > 0.5 { 0.05 } else { 0.1 });
            vec![
                box_shadow(ring, 0.0, 0.0, 1.0),
                box_shadow(gpui::black().opacity(0.1), 10.0, 15.0, -3.0),
                box_shadow(gpui::black().opacity(0.1), 4.0, 6.0, -4.0),
            ]
        } else {
            fade_shadow(content_shadow(theme), frame.value)
        };

        let side = self.side;
        let card = trigger_bounds.filter(|_| frame.visible()).map(|bounds| {
            let (anchor, corner, offset) = if rhea {
                placement(self.side, self.align)
            } else {
                placement_with(self.side, self.align, SIDE_OFFSET, ALIGN_OFFSET)
            };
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
                            .when(frame.opening, |this| this.occlude())
                            .w(self.width)
                            .text_sm()
                            .map(|this| {
                                if rhea {
                                    this.bg(theme.background).text_color(theme.foreground).p_4().rounded(px(22.0))
                                } else {
                                    this.bg(theme.card)
                                        .text_color(theme.card_foreground)
                                        .p(px(10.0))
                                        .line_height(px(20.0))
                                        .rounded(theme.radius_lg())
                                }
                            })
                            .shadow(shadows)
                            // A card animating out would never report the pointer leaving it
                            // once unmounted, so only an open card tracks hover.
                            .when(frame.opening, |this| {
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

        // The trigger's hover follows the pointer's moves rather than GPUI's hover, which is
        // also re-checked when the layout changes. The docs preview grows its frame to the
        // whole page while the card is up, and until the pointer moves again GPUI still has
        // its position in the small frame's coordinates, which no longer land on the trigger:
        // hover would drop, the card close and the frame shrink, over and over.
        let move_state = state.clone();
        let exit_state = state.clone();
        let scroll_state = state.clone();
        let tap_state = state.clone();
        // A hitbox over the trigger that blocks nothing, so another open card on top of the
        // trigger still hides it from the pointer.
        let pointer = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, cx| {
                // Scrolling can carry the trigger out from under (or into) a still pointer. The
                // wheel event arrives before the scrolled layout, so it only notes where the
                // pointer was, and this frame, laid out after the scroll, re-checks.
                let scrolled_at = scroll_state.update(cx, |state, _| state.scrolled_at.take());
                if let Some(position) = scrolled_at {
                    let hovered = hitbox.bounds.contains(&position);
                    scroll_state.update(cx, |state, cx| {
                        if hovered != state.trigger_hovered {
                            state.trigger_hovered = hovered;
                            state.sync(cx);
                        }
                    });
                }
                // A finger has no hover (on iOS, or in a phone's browser): a tap on the trigger
                // toggles the card at once, and a tap anywhere else closes it. Every touch first
                // offers a touch drag, which marks the press that follows as a finger's; the
                // mouse keeps hovering as before.
                let trigger = hitbox.bounds;
                {
                    let tap_state = tap_state.clone();
                    window.on_mouse_event(move |event: &TouchDragEvent, phase, _, cx| {
                        if phase == DispatchPhase::Bubble && event.phase == TouchPhase::Started {
                            tap_state.update(cx, |state, _| state.finger_down = true);
                        }
                    });
                }
                {
                    let tap_state = tap_state.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                        if phase != DispatchPhase::Bubble || !tap_state.read(cx).finger_down {
                            return;
                        }
                        let inside = trigger.contains(&event.position);
                        tap_state.update(cx, |state, cx| {
                            state.finger_down = false;
                            state.pending = None;
                            state.open = inside && !state.open;
                            state.trigger_hovered = state.open;
                            cx.notify();
                        });
                    });
                }
                let scroll_state = scroll_state.clone();
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    // A scroll that moves content already redraws the window, so only an open
                    // card asks for a frame here, and a closed one just notes the position.
                    let showing = scroll_state.update(cx, |state, _| {
                        state.scrolled_at = Some(event.position);
                        state.open || state.visible || state.pending.is_some()
                    });
                    if showing {
                        window.refresh();
                    }
                });
                let move_state = move_state.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    let hovered = hitbox.is_hovered_at(event.position, window);
                    move_state.update(cx, |state, cx| {
                        // A scroll waiting for its re-check re-checks here instead: a scroll that
                        // moved nothing draws no frame, and its position would go stale, then
                        // un-hover the trigger on the frame this hover draws.
                        if state.scrolled_at.is_some() {
                            state.scrolled_at = Some(event.position);
                        }
                        if hovered != state.trigger_hovered {
                            state.trigger_hovered = hovered;
                            state.sync(cx);
                        }
                    });
                });
                let exit_state = exit_state.clone();
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    exit_state.update(cx, |state, cx| {
                        if state.trigger_hovered {
                            state.trigger_hovered = false;
                            state.sync(cx);
                        }
                    });
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let trigger = div().id("hover-card-trigger").children(self.trigger);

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
            .child(pointer)
            .children(card)
    }
}
