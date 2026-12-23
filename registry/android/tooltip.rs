use std::{rc::Rc, time::Duration};

use gpui::{
    anchored, canvas, deferred, div, point, prelude::*, px, Anchor, AnyElement, App, Bounds, ElementId, FontWeight,
    Pixels, SharedString, Task, Window,
};

use crate::android::kit::{
    clock, colors, elevation_2, listen_for_touch_long_press, modal_focus, on_back, safe_area, text, text_button, Motion, TypeScale, SPRING,
};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// How long a pointer rests on the trigger before the tooltip shows.
const HOVER_DELAY: Duration = Duration::from_millis(500);
/// How long a plain tooltip stays after a long press.
const PLAIN_SHOWN: Duration = Duration::from_millis(1500);
/// The gap between the tooltip and its trigger.
const GAP: f32 = 4.0;

enum Content {
    Plain(SharedString),
    Rich { subhead: Option<SharedString>, body: SharedString, action: Option<(SharedString, Handler)> },
}

struct TooltipState {
    open: bool,
    /// 0 hidden, 100 shown.
    shown: Motion,
    bounds: Option<Bounds<Pixels>>,
    /// Shows the tooltip after a hover, or hides a plain one after a while.
    timer: Option<Task<()>>,
}

/// A label for an icon or other control that has no text of its own, shown when the control is
/// long-pressed (or hovered with a mouse). A plain tooltip is a few words and goes away by itself;
/// a rich one adds a subhead and an action, and stays until a tap elsewhere or Back.
///
/// It wraps the control: `Tooltip::plain("search-tip", "Search mail", icon_button(...))`. It sits
/// above the control, or below it when there's no room above.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    content: Content,
    trigger: AnyElement,
}

impl Tooltip {
    /// A few words in a small dark label, such as "Search mail".
    pub fn plain(id: impl Into<ElementId>, label: impl Into<SharedString>, trigger: impl IntoElement) -> Self {
        Self { id: id.into(), content: Content::Plain(label.into()), trigger: trigger.into_any_element() }
    }

    /// A card with `body` text. Add a subhead and an action with [`Tooltip::subhead`] and
    /// [`Tooltip::action`].
    pub fn rich(id: impl Into<ElementId>, body: impl Into<SharedString>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            content: Content::Rich { subhead: None, body: body.into(), action: None },
            trigger: trigger.into_any_element(),
        }
    }

    /// A title above a rich tooltip's text.
    pub fn subhead(mut self, subhead: impl Into<SharedString>) -> Self {
        if let Content::Rich { subhead: slot, .. } = &mut self.content {
            *slot = Some(subhead.into());
        }
        self
    }

    /// A text button under a rich tooltip's text, such as "Learn more". It closes the tooltip.
    pub fn action(mut self, label: impl Into<SharedString>, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        if let Content::Rich { action, .. } = &mut self.content {
            *action = Some((label.into(), Rc::new(handler)));
        }
        self
    }
}

fn set_open(state: &gpui::Entity<TooltipState>, open: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        if state.open != open {
            state.open = open;
            state.shown.animate_with(if open { 100.0 } else { 0.0 }, SPRING);
            cx.notify();
        }
    });
}

/// Runs `then` after `delay`, replacing any timer already waiting.
fn after(state: &gpui::Entity<TooltipState>, delay: Duration, then: fn(&mut TooltipState) -> bool, cx: &mut App) {
    let entity = state.clone();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(delay).await;
        let changed = entity.update(cx, |state, cx| {
            state.timer = None;
            let changed = then(state);
            if changed {
                cx.notify();
            }
            changed
        });
        // Nothing else may be drawing, so ask for a frame to start the fade.
        if changed {
            cx.refresh();
        }
    });
    state.update(cx, |state, _| state.timer = Some(task));
}

fn show(state: &mut TooltipState) -> bool {
    if state.open {
        return false;
    }
    state.open = true;
    state.shown.animate_with(100.0, SPRING);
    true
}

fn hide(state: &mut TooltipState) -> bool {
    if !state.open {
        return false;
    }
    state.open = false;
    state.shown.animate_with(0.0, SPRING);
    true
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TooltipState {
            open: false,
            shown: Motion::new(0.0),
            bounds: None,
            timer: None,
        });
        let now = clock(cx);
        let (open, shown, moving, bounds) = state.update(cx, |state, _| {
            let moving = state.shown.tick(now);
            (state.open, state.shown.value().clamp(0.0, 100.0) / 100.0, moving, state.bounds)
        });
        if moving {
            window.request_animation_frame();
        }
        let plain = matches!(self.content, Content::Plain(_));

        // Where the trigger is, for placing the tooltip, and the long press that opens it.
        let measure = {
            let state = state.clone();
            canvas(|_, _, _| {}, move |bounds, _, window, cx| {
                state.update(cx, |state, _| state.bounds = Some(bounds));
                let state = state.clone();
                listen_for_touch_long_press(
                    bounds,
                    move |_, window, cx| {
                        set_open(&state, true, cx);
                        if plain {
                            after(&state, PLAIN_SHOWN, hide, cx);
                        }
                        window.refresh();
                    },
                    window,
                );
            })
            .absolute()
            .inset_0()
        };

        let hover = state.clone();
        let trigger = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .child(self.trigger)
            .child(measure)
            .on_hover(move |hovered, _, cx| {
                if *hovered {
                    // A touch reports a hover too: leave a tooltip a long press opened on its own timer.
                    if !hover.read(cx).open {
                        after(&hover, HOVER_DELAY, show, cx);
                    }
                } else if plain {
                    hover.update(cx, |state, cx| {
                        state.timer = None;
                        if hide(state) {
                            cx.notify();
                        }
                    });
                } else {
                    hover.update(cx, |state, _| state.timer = None);
                }
            });

        // A rich tooltip takes focus while open, so Back closes it instead of leaving the screen.
        let focus = (!plain).then(|| modal_focus((self.id.clone(), "focus"), open, window, cx));
        let visible = open || shown > 0.01 || moving;
        let popup = bounds.filter(|_| visible).map(|bounds| {
            let c = colors(cx);
            let close = state.clone();
            let body = match self.content {
                Content::Plain(label) => div()
                    .id("plain-tooltip")
                    .min_w(px(40.0))
                    .max_w(px(200.0))
                    .min_h(px(24.0))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(4.0))
                    .bg(c.inverse_surface)
                    .type_scale(text::BODY_SMALL)
                    .text_color(c.inverse_on_surface)
                    .child(label),
                Content::Rich { subhead, body, action } => div()
                    .id("rich-tooltip")
                    .when(open, |this| this.occlude())
                    .w(px(312.0))
                    .max_w(window.viewport_size().width - px(16.0))
                    .pt(px(12.0))
                    .px(px(16.0))
                    .pb(px(if action.is_some() { 2.0 } else { 12.0 }))
                    .rounded(px(12.0))
                    .bg(c.surface_container)
                    .shadow(elevation_2())
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(subhead.map(|subhead| {
                        div()
                            .type_scale(text::TITLE_SMALL)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.on_surface_variant)
                            .child(subhead)
                    }))
                    .child(div().type_scale(text::BODY_MEDIUM).text_color(c.on_surface_variant).child(body))
                    .children(action.map(|(label, handler)| {
                        let close = close.clone();
                        div().ml(px(-12.0)).child(text_button("rich-tooltip-action", label, c.primary, move |window, cx| {
                            set_open(&close, false, cx);
                            handler(window, cx);
                        }))
                    }))
                    .on_mouse_down_out({
                        let close = close.clone();
                        move |_, window, cx| {
                            set_open(&close, false, cx);
                            window.refresh();
                        }
                    })
                    .when_some(focus, |this, focus| this.track_focus(&focus)),
            };
            let back = state.clone();
            let body = on_back(body, Some(Rc::new(move |_: &mut Window, cx: &mut App| set_open(&back, false, cx))));
            // Above the trigger, centered for a plain tooltip and start-aligned for a rich one. Under
            // the status bar there's no room above, so it goes below; `attach` also flips it below
            // when it runs off the window.
            let room = if plain { 32.0 } else { 120.0 };
            let below = bounds.top() - px(GAP + room) < safe_area(window, cx).top;
            let (anchor, corner) = match (plain, below) {
                (true, false) => (Anchor::BottomCenter, Anchor::TopCenter),
                (true, true) => (Anchor::TopCenter, Anchor::BottomCenter),
                (false, false) => (Anchor::BottomLeft, Anchor::TopLeft),
                (false, true) => (Anchor::TopLeft, Anchor::BottomLeft),
            };
            deferred(
                anchored()
                    .attach(bounds, corner)
                    .anchor(anchor)
                    .offset(point(px(0.0), px(if below { GAP } else { -GAP })))
                    .snap_to_window_with_margin(px(8.0))
                    .child(div().font_family(text::FONT).opacity(shown).child(body)),
            )
            .with_priority(3)
        });

        trigger.children(popup)
    }
}
