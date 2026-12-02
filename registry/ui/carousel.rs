use std::rc::Rc;

use std::time::Duration;

use gpui::{
    div, prelude::*, px, svg, AnimationExt, AnyElement, App, ElementId, KeyDownEvent, Pixels, ScrollEvent,
    ScrollSource, SpringAnimation, SpringConfig, TouchPhase, Window,
};

use crate::icons::{CHEVRON_LEFT, CHEVRON_RIGHT};
use crate::theme::ActiveTheme;
use crate::touch::{clock, is_touch, Motion, SPRING};

/// On touch the track follows a finger: its position in slides, and the pan moving it.
struct TouchTrack {
    position: Motion,
    /// Slides moved by the current pan, its start, and the last sample for the release speed.
    pan: Option<Pan>,
    /// The current pan turned out to run across the carousel: leave it to the page.
    ignored: bool,
}

#[derive(Clone, Copy)]
struct Pan {
    from: f32,
    moved: f32,
    last: Duration,
    velocity: f32,
}

/// Critically damped (damping = 2 * sqrt(stiffness)), so the track settles in ~300ms without
/// overshooting past the first or last slide.
const SLIDE_SPRING: SpringConfig = SpringConfig::new(300.0, 34.64, 1.0);

/// shadcn's `icon-sm` button: 28px.
const NAV_BUTTON: Pixels = px(28.0);
/// The buttons sit outside the track: `-left-12` / `-right-12`.
const NAV_OFFSET: Pixels = px(48.0);
/// On touch the buttons sit this far inside the viewport's edges.
const TOUCH_NAV_INSET: Pixels = px(8.0);
/// The default gap between slides (`pl-4` on each item, `-ml-4` on the track).
const SPACING: Pixels = px(16.0);

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A track of slides with previous and next buttons outside it, like shadcn's Embla carousel.
/// The parent view owns `index`, the first visible slide, and updates it in `on_change`.
/// Arrow keys move between slides while the carousel has focus.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    index: usize,
    slides: Vec<AnyElement>,
    size: Pixels,
    cross_size: Option<Pixels>,
    per_view: usize,
    spacing: Pixels,
    orientation: CarouselOrientation,
    dots: bool,
    on_change: Option<ChangeHandler>,
}

impl Carousel {
    pub fn new(id: impl Into<ElementId>, index: usize) -> Self {
        Self {
            id: id.into(),
            index,
            slides: Vec::new(),
            size: px(320.0),
            cross_size: None,
            per_view: 1,
            spacing: SPACING,
            orientation: CarouselOrientation::default(),
            dots: false,
            on_change: None,
        }
    }

    pub fn slide(mut self, slide: impl IntoElement) -> Self {
        self.slides.push(slide.into_any_element());
        self
    }

    pub fn slides(mut self, slides: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.slides.extend(slides.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// The length of the visible area along the scroll direction: its width, or its height
    /// when vertical.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// The width of the visible area; kept for horizontal carousels.
    pub fn slide_width(self, width: impl Into<Pixels>) -> Self {
        self.size(width)
    }

    /// The width of a vertical carousel.
    pub fn cross_size(mut self, size: impl Into<Pixels>) -> Self {
        self.cross_size = Some(size.into());
        self
    }

    /// How many slides fit in view at once, like shadcn's `basis-1/2` or `basis-1/3` items.
    pub fn per_view(mut self, count: usize) -> Self {
        self.per_view = count.max(1);
        self
    }

    /// The gap between slides, 16px by default (`pl-4`).
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into();
        self
    }

    pub fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Shows a dot per position below the track. Clicking a dot jumps to it.
    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
        self
    }

    /// Receives the index of the slide to show next.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let count = self.slides.len();
        // Embla trims its snaps so the last view is full: with two in view, the last position
        // shows the last two slides.
        let last = count.saturating_sub(self.per_view);
        let index = self.index.min(last);
        let vertical = self.orientation == CarouselOrientation::Vertical;
        let handler = self.on_change;
        let spacing = self.spacing;
        // Each item takes an equal share of the track plus its leading gap, which the track's
        // negative margin hides on the first.
        let step = (self.size + spacing) / self.per_view as f32;

        let nav_button = |id: &'static str, icon: &'static [u8], target: Option<usize>| {
            let enabled = target.is_some();
            // shadcn's outline `icon-sm` button, `rounded-full`.
            let button = div()
                .id(id)
                .absolute()
                .flex()
                .items_center()
                .justify_center()
                .size(NAV_BUTTON)
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .when(!enabled, |this| this.opacity(0.5))
                .when(enabled, |this| this.cursor_pointer().hover(|style| style.bg(theme.muted)))
                .when_some(target.zip(handler.clone()), |this, (target, handler)| {
                    this.on_click(move |_, window, cx| handler(&target, window, cx))
                })
                .child(
                    svg()
                        .data(icon)
                        .flex_none()
                        .size(px(16.0))
                        .text_color(theme.foreground)
                        // The vertical buttons are the horizontal ones turned a quarter.
                        .when(vertical, |this| {
                            this.with_transformation(gpui::Transformation::rotate(gpui::radians(
                                std::f32::consts::FRAC_PI_2,
                            )))
                        }),
                );
            button
        };

        let touch = is_touch(cx);
        // On touch the track follows a finger; the buttons move inside the viewport and the dots
        // always show.
        let touch_track = touch.then(|| {
            window.use_keyed_state((self.id.clone(), "touch-track"), cx, |_, _| TouchTrack {
                position: {
                    let mut motion = Motion::new(index as f32);
                    motion.animate_with(index as f32, SPRING);
                    motion
                },
                pan: None,
                ignored: false,
            })
        });
        let touch_position = touch_track.as_ref().map(|track| {
            let now = clock(cx);
            let (position, moving) = track.update(cx, |track, _| {
                if track.pan.is_none() && (track.position.target() - index as f32).abs() > f32::EPSILON {
                    track.position.animate_to(index as f32);
                }
                let moving = track.position.tick(now);
                (track.position.value(), moving)
            });
            if moving {
                window.request_animation_frame();
            }
            position
        });

        let previous = nav_button("previous", CHEVRON_LEFT, index.checked_sub(1));
        let next = nav_button("next", CHEVRON_RIGHT, (index < last).then_some(index + 1));

        // The spring keeps its velocity when the index changes mid-slide, and a freshly mounted
        // spring starts at its target, so the first render doesn't scroll in from slide 0.
        let items = self.slides.into_iter().map(move |slide| {
            let item = div().flex_none().min_w_0();
            if vertical {
                item.h(step).pt(spacing).child(slide)
            } else {
                item.w(step).pl(spacing).child(slide)
            }
        });
        let track = div()
            .relative()
            .flex()
            .when(vertical, |this| this.flex_col())
            .children(items);
        let track = match touch_position {
            Some(position) => track
                .map(|this| {
                    if vertical {
                        this.top(-spacing - step * position)
                    } else {
                        this.left(-spacing - step * position)
                    }
                })
                .into_any_element(),
            None => track.with_spring(
                "track",
                SpringAnimation::new(SLIDE_SPRING).to(index as f32),
                move |this, position| {
                    if vertical {
                        this.top(-spacing - step * position)
                    } else {
                        this.left(-spacing - step * position)
                    }
                },
            )
            .into_any_element(),
        };

        let pan_handler = handler.clone();
        let size = self.size;
        let viewport = div()
            .id("carousel-viewport")
            .overflow_hidden()
            .when_some(touch_track, |this, track| {
                this.on_scroll(move |event: &ScrollEvent, window, cx| {
                    let delta = event.delta.pixel_delta(px(20.0));
                    let (along, across) = if vertical {
                        (delta.y.as_f32(), delta.x.as_f32())
                    } else {
                        (delta.x.as_f32(), delta.y.as_f32())
                    };
                    let now = clock(cx);
                    let step = step.as_f32().max(1.0);
                    let mut settle_on = None;
                    let handled = track.update(cx, |track, _| {
                        if event.touch_phase == TouchPhase::Started {
                            track.pan = None;
                            track.ignored = false;
                        }
                        if track.ignored {
                            return false;
                        }
                        let pan = match track.pan {
                            Some(pan) => pan,
                            None => {
                                // Only a finger's pan, and only along the carousel, moves it.
                                let phased = event.source == ScrollSource::Touch || event.touch_phase == TouchPhase::Started;
                                if !phased || along.abs() + across.abs() < 0.5 {
                                    return false;
                                }
                                if across.abs() > along.abs() {
                                    track.ignored = true;
                                    return false;
                                }
                                Pan { from: track.position.value(), moved: 0.0, last: now, velocity: 0.0 }
                            }
                        };
                        let dt = now.saturating_sub(pan.last).as_secs_f32();
                        let velocity = if dt > 0.004 { -along / step / dt } else { pan.velocity };
                        let pan = Pan { moved: pan.moved - along / step, last: now, velocity, ..pan };
                        let position = (pan.from + pan.moved).clamp(-0.3, last as f32 + 0.3);
                        if matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                            // Land on the slide the throw points at, at most one away.
                            let projected = position + pan.velocity * 0.15;
                            let target = projected.round().clamp(pan.from.round() - 1.0, pan.from.round() + 1.0);
                            let target = target.clamp(0.0, last as f32);
                            track.position.release(target, pan.velocity);
                            track.pan = None;
                            track.ignored = true;
                            settle_on = Some(target as usize);
                        } else {
                            track.position.follow(position, pan.velocity);
                            track.pan = Some(pan);
                        }
                        true
                    });
                    if handled {
                        cx.stop_propagation();
                        if let (Some(target), Some(handler)) = (settle_on, &pan_handler) {
                            if target != index {
                                handler(&target, window, cx);
                            }
                        }
                        window.refresh();
                    }
                })
            })
            .map(|this| {
                if vertical {
                    this.h(self.size).when_some(self.cross_size, |this, width| this.w(width))
                } else {
                    this.w(self.size)
                }
            })
            .child(track);

        // On touch the dots always show, like iOS's page control, so it's clear there is more
        // to swipe to.
        let dots = (self.dots || touch).then(|| {
            div().flex().justify_center().gap_2().children((0..=last).map(|ix| {
                let active = ix == index;
                div()
                    .id(("dot", ix))
                    .size(px(8.0))
                    .rounded_full()
                    .bg(if active { theme.primary } else { theme.muted_foreground.opacity(0.3) })
                    .when(!active, |this| {
                        this.cursor_pointer().hover(|style| style.bg(theme.muted_foreground))
                    })
                    .when_some(handler.clone().filter(|_| !active), |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
            }))
        });

        // The buttons hang outside the viewport: 48px before and after it, centered across it.
        // On touch there is no room outside on a phone, so they sit just inside its edges.
        let offset = if touch { -TOUCH_NAV_INSET } else { NAV_OFFSET };
        let (previous, next) = if vertical {
            (
                previous.top(-offset).left_0().right_0().mx_auto(),
                next.bottom(-offset).left_0().right_0().mx_auto(),
            )
        } else {
            (
                previous.left(-offset).top_0().bottom_0().my_auto(),
                next.right(-offset).top_0().bottom_0().my_auto(),
            )
        };

        let key_handler = handler.clone();
        let focus = window
            .use_keyed_state(
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "focus".into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        div()
            .id(self.id)
            .track_focus(&focus)
            .flex()
            .flex_col()
            .gap_4()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let target = match event.keystroke.key.as_str() {
                    "left" | "up" => index.checked_sub(1),
                    "right" | "down" => (index < last).then_some(index + 1),
                    _ => return,
                };
                if let (Some(target), Some(handler)) = (target, &key_handler) {
                    handler(&target, window, cx);
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .relative()
                    // As wide as the viewport, so buttons placed inside it land on its edges.
                    .when(!vertical, |this| this.w(size))
                    .child(viewport)
                    .child(previous)
                    .child(next),
            )
            .children(dots)
    }
}
