use std::sync::Arc;

use gpui::{
    div, prelude::*, px, svg, AnyElement, App, ElementId, Pixels, Point, Refineable, ScrollHandle,
    SharedString, StyleRefinement, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::scroll_area::ScrollArea;

const ARROW_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/><path d="m19 12-7 7-7-7"/></svg>"#;

/// How close to the end still counts as "at the latest message", so sub-pixel layout
/// differences don't drop the reader off the live edge.
const LIVE_EDGE: Pixels = px(4.0);

/// Following the live edge is pointer state the app has no reason to own (shadcn's scroller
/// tracks it imperatively too), and only the scroll offset after layout says whether the
/// reader is at the end, so it lives here.
struct ScrollerState {
    handle: ScrollHandle,
    /// Keep the newest message in view as content arrives.
    follow: bool,
    /// The offset after the last layout. A different offset at the next render means the
    /// reader scrolled (wheel, touch or scrollbar drag) since.
    settled: Point<Pixels>,
    overflowing: bool,
    jump_key: Option<usize>,
}

/// A chat transcript that sticks to the newest message while it streams in. Scrolling up
/// releases it and shows a "Jump to latest" button; scrolling back down or pressing the
/// button follows again. Give it a height (or `flex_1()` in a column) and add the messages
/// as children, oldest first.
#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    jump_label: SharedString,
    jump_key: Option<usize>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl MessageScroller {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            jump_label: "Jump to latest".into(),
            jump_key: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Jumps to the newest message and follows again whenever `key` changes. Pass e.g. the
    /// number of messages the reader has sent, so sending one brings them to the end even if
    /// they had scrolled up.
    pub fn jump_on_change(mut self, key: usize) -> Self {
        self.jump_key = Some(key);
        self
    }

    /// The text of the button that returns to the newest message.
    pub fn jump_label(mut self, label: impl Into<SharedString>) -> Self {
        self.jump_label = label.into();
        self
    }
}

impl Styled for MessageScroller {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for MessageScroller {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageScroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollerState {
            handle: ScrollHandle::new(),
            follow: true,
            settled: Point::default(),
            overflowing: false,
            jump_key: self.jump_key,
        });
        let jump_key = self.jump_key;
        let jumped = state.update(cx, |state, _| {
            let changed = state.jump_key != jump_key;
            if changed {
                state.jump_key = jump_key;
                state.follow = true;
            }
            changed
        });
        let (handle, follow, settled, overflowing) = {
            let state = state.read(cx);
            (
                state.handle.clone(),
                state.follow,
                state.settled,
                state.overflowing,
            )
        };
        // Sticking is decided from the whole state, not from scroll events: new content
        // moves the end without moving the offset, while the reader's scrolling moves the
        // offset. Only the first keeps us at the end.
        let reader_scrolled = handle.offset() != settled;
        if jumped || (follow && !reader_scrolled) {
            // Applied during this frame's layout, against the new content height.
            handle.scroll_to_bottom();
        }

        let theme = cx.theme();
        let (fg, bg) = (theme.foreground, theme.background);
        let jump = (!follow && overflowing).then(|| {
            let state = state.clone();
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_4()
                .flex()
                .justify_center()
                .child(
                    // The shadow is painted under the whole wrapper, so it gets the button's
                    // shape and an opaque fill.
                    div().rounded_full().bg(bg).shadow_md().child(
                        Button::new("jump-to-latest", self.jump_label)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .rounded_full()
                            .leading(svg().data(ARROW_DOWN).size(px(16.0)).text_color(fg))
                            .on_click(move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    state.follow = true;
                                    state.handle.scroll_to_bottom();
                                    cx.notify();
                                });
                            }),
                    ),
                )
        });

        let mut root = div().relative().flex().flex_col().overflow_hidden();
        root.style().refine(&self.style);
        root.on_children_prepainted(move |_, window, cx| {
            let changed = state.update(cx, |state, _| {
                let offset = state.handle.offset();
                let max = state.handle.max_offset();
                let follow = if offset != state.settled {
                    -offset.y >= max.y - LIVE_EDGE
                } else {
                    state.follow
                };
                let overflowing = max.y > px(0.0);
                let changed = follow != state.follow || overflowing != state.overflowing;
                state.follow = follow;
                state.settled = offset;
                state.overflowing = overflowing;
                changed
            });
            // A notify while the frame is being drawn is dropped, so ask for the next frame
            // to show or hide the jump button.
            if changed {
                window.request_animation_frame();
            }
        })
        .child(
            ScrollArea::new(ElementId::NamedChild(Arc::new(self.id), "viewport".into()))
                .track_scroll(&handle)
                .size_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .p_4()
                        .children(self.children),
                ),
        )
        .children(jump)
    }
}
