use std::rc::Rc;

use gpui::{
    canvas, div, point, prelude::*, px, App, BoxShadow, DispatchPhase, ElementId, Hsla, MouseButton, MouseDownEvent,
    Window, HitboxBehavior
};

use crate::icons::icon;
use crate::ios::kit::{is_dark, listen_for_drag, system, DragInput, DragState};
use crate::theme::ActiveTheme;

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;

const THUMB: f32 = 28.0;

/// UISlider: a 4pt track tinted up to a white 28pt thumb. `value` runs from 0 to 1; the parent
/// owns it and updates it in `on_change`. Drag the thumb with a finger or the mouse, or tap the
/// track to jump there.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    tint: Option<Hsla>,
    min_icon: Option<&'static [u8]>,
    max_icon: Option<&'static [u8]>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self { id: id.into(), value, tint: None, min_icon: None, max_icon: None, disabled: false, on_change: None }
    }

    /// The filled part of the track. Defaults to iOS system blue.
    pub fn tint(mut self, color: impl Into<Hsla>) -> Self {
        self.tint = Some(color.into());
        self
    }

    /// Icons at each end, such as a quiet and a loud speaker for volume.
    pub fn icons(mut self, min: &'static [u8], max: &'static [u8]) -> Self {
        self.min_icon = Some(min);
        self.max_icon = Some(max);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let value = self.value.clamp(0.0, 1.0);
        let tint = self.tint.unwrap_or_else(system::blue);
        let rest = theme.foreground.opacity(if is_dark(theme) { 0.2 } else { 0.12 });
        let muted = theme.muted_foreground;
        let drag = window.use_keyed_state((self.id.clone(), "drag"), cx, |_, _| DragState::default());
        let handler = self.on_change.filter(|_| !self.disabled);

        // The value under a pointer at `x`, with the thumb's center kept on the track.
        let value_at = |x: f32, left: f32, width: f32| ((x - left - THUMB / 2.0) / (width - THUMB).max(1.0)).clamp(0.0, 1.0);

        let track = div()
            .id(self.id.clone())
            .relative()
            .flex_1()
            .h(px(44.0))
            .flex()
            .items_center()
            .child(
                // The track, inset by half the thumb so the thumb's center reaches both ends.
                div()
                    .absolute()
                    .left(px(THUMB / 2.0))
                    .right(px(THUMB / 2.0))
                    .h(px(4.0))
                    .rounded_full()
                    .bg(rest)
                    .child(div().h_full().w(gpui::relative(value)).rounded_full().bg(tint)),
            )
            .child(
                div()
                    .absolute()
                    .left(gpui::relative(0.0))
                    .w_full()
                    .h(px(THUMB))
                    .child(
                        div()
                            .absolute()
                            .left(gpui::relative(value))
                            .ml(px(-THUMB * value))
                            .size(px(THUMB))
                            .rounded_full()
                            .bg(gpui::white())
                            .shadow(vec![
                                BoxShadow {
                                    color: gpui::black().opacity(0.15),
                                    offset: point(px(0.0), px(3.0)),
                                    blur_radius: px(8.0),
                                    spread_radius: px(0.0),
                                    inset: false,
                                },
                                BoxShadow {
                                    color: gpui::black().opacity(0.06),
                                    offset: point(px(0.0), px(1.0)),
                                    blur_radius: px(1.0),
                                    spread_radius: px(0.0),
                                    inset: false,
                                },
                            ]),
                    ),
            )
            .when_some(handler, |this, handler| {
                let click = handler.clone();
                this.cursor_pointer()
                    .child(
                        canvas(
                            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                            move |bounds, hitbox, window, _| {
                                let (left, width) = (bounds.left().as_f32(), bounds.size.width.as_f32());
                                // A mouse click without a drag jumps there; a finger's tap is the
                                // start of its drag below.
                                let hit = hitbox.clone();
                                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                                    if phase == DispatchPhase::Bubble
                                        && event.button == MouseButton::Left
                                        && hit.bounds.contains(&event.position)
                                        && hit.is_hovered_at(event.position, window)
                                    {
                                        click(&value_at(event.position.x.as_f32(), left, width), window, cx);
                                    }
                                });
                                listen_for_drag(
                                    hitbox,
                                    Vec::new(),
                                    DragInput::TouchAndMouse,
                                    drag,
                                    move |update, window, cx| {
                                        handler(&value_at(update.position.x.as_f32(), left, width), window, cx);
                                    },
                                    window,
                                );
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
            });

        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.0))
            .when(self.disabled, |this| this.opacity(0.4))
            .children(self.min_icon.map(|data| icon(data).size(px(18.0)).text_color(muted)))
            .child(track)
            .children(self.max_icon.map(|data| icon(data).size(px(18.0)).text_color(muted)))
    }
}
