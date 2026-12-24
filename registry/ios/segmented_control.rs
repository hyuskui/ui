use std::rc::Rc;

use gpui::{div, point, prelude::*, px, relative, App, BoxShadow, ElementId, FontWeight, SharedString, Window};

use crate::ios::kit::{clock, is_dark, Motion};
use crate::theme::ActiveTheme;

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// UISegmentedControl: a few mutually exclusive choices in a gray track, the chosen one raised on
/// a pill that slides to the next choice. The parent owns `selected` and changes it in
/// `on_select`.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    segments: Vec<SharedString>,
    selected: usize,
    haptics: bool,
    on_select: Option<SelectHandler>,
}

impl SegmentedControl {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), segments: Vec::new(), selected: 0, haptics: true, on_select: None }
    }

    pub fn segment(mut self, label: impl Into<SharedString>) -> Self {
        self.segments.push(label.into());
        self
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Plays a selection tick when the choice changes, as UISegmentedControl does, through
    /// `crate::ui::haptics`. On by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let theme = &theme;
        let count = self.segments.len().max(1);
        let selected = self.selected.min(count - 1);
        let dark = is_dark(theme);
        let track = theme.foreground.opacity(if dark { 0.16 } else { 0.07 });
        let pill = if dark { theme.foreground.opacity(0.28) } else { theme.background };

        // The pill's position, in segments, springs to the selection.
        let motion = window.use_keyed_state(self.id.clone(), cx, |_, _| Motion::new(selected as f32));
        let now = clock(cx);
        let (position, moving) = motion.update(cx, |motion, _| {
            if (motion.target() - selected as f32).abs() > f32::EPSILON {
                motion.animate_to(selected as f32);
            }
            let moving = motion.tick(now);
            (motion.value(), moving)
        });
        if moving {
            window.request_animation_frame();
        }

        let share = 1.0 / count as f32;
        let haptics = self.haptics;
        div()
            .id(self.id)
            .relative()
            .w_full()
            .h(px(32.0))
            .p(px(2.0))
            .rounded(px(9.0))
            .bg(track)
            .child(
                // The pill, under the labels.
                div().absolute().top(px(2.0)).bottom(px(2.0)).left(px(2.0)).right(px(2.0)).child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(position * share))
                        .w(relative(share))
                        .rounded(px(7.0))
                        .bg(pill)
                        .shadow(vec![
                            BoxShadow {
                                color: gpui::black().opacity(0.12),
                                offset: point(px(0.0), px(3.0)),
                                blur_radius: px(8.0),
                                spread_radius: px(0.0),
                                inset: false,
                            },
                            BoxShadow {
                                color: gpui::black().opacity(0.04),
                                offset: point(px(0.0), px(3.0)),
                                blur_radius: px(1.0),
                                spread_radius: px(0.0),
                                inset: false,
                            },
                        ]),
                ),
            )
            .child(div().relative().size_full().flex().children(self.segments.into_iter().enumerate().map(
                |(ix, label)| {
                    let handler = self.on_select.clone();
                    // Hairlines between unselected neighbours, as UIKit draws them.
                    let divider = ix > 0 && ix != selected && ix != selected + 1;
                    div()
                        .id(ix)
                        .relative()
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.0))
                        .font_weight(if ix == selected { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                        .text_color(theme.foreground)
                        .cursor_pointer()
                        .when(divider, |this| {
                            this.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top(px(7.0))
                                    .bottom(px(7.0))
                                    .w(px(1.0))
                                    .bg(theme.foreground.opacity(0.12)),
                            )
                        })
                        .child(label)
                        .when_some(handler, |this, handler| {
                            this.on_click(move |_, window, cx| {
                                if haptics && ix != selected {
                                    crate::ui::haptics::selection(cx);
                                }
                                handler(&ix, window, cx)
                            })
                        })
                },
            )))
    }
}

