use std::{rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, ease_out_quint, point, prelude::*, px, Anchor, Animation,
    AnimationExt, App, ClickEvent, FontWeight, Global, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};

/// Sonner's default lifetime.
const DURATION: Duration = Duration::from_secs(4);
/// Older toasts are dropped from view once this many are on screen.
const MAX_VISIBLE: usize = 3;

type ActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A message for [`toast`].
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    action: Option<(SharedString, ActionHandler)>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A button on the toast, such as "Undo". Clicking it also dismisses the toast.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }
}

/// Every live toast, shared by whoever calls [`toast`] and the one [`Toaster`] that draws them.
#[derive(Default)]
struct ToastQueue {
    toasts: Vec<(usize, Toast)>,
    next_id: usize,
}

impl Global for ToastQueue {}

/// Shows `toast` in the app's [`Toaster`] and dismisses it after four seconds.
pub fn toast(toast: Toast, cx: &mut App) {
    let queue = cx.default_global::<ToastQueue>();
    let id = queue.next_id;
    queue.next_id += 1;
    queue.toasts.push((id, toast));
    // A Global has no observers, so redraw explicitly.
    cx.refresh_windows();

    cx.spawn(async move |cx| {
        cx.background_executor().timer(DURATION).await;
        cx.update(|cx| dismiss(id, cx));
    })
    .detach();
}

/// Removes a toast before its timer runs out.
pub fn dismiss(id: usize, cx: &mut App) {
    if let Some(queue) = cx.try_global::<ToastQueue>()
        && queue.toasts.iter().any(|(toast_id, _)| *toast_id == id)
    {
        cx.global_mut::<ToastQueue>().toasts.retain(|(toast_id, _)| *toast_id != id);
        cx.refresh_windows();
    }
}

/// Draws the toasts in the bottom-right corner of the window. Render it once, anywhere.
#[derive(IntoElement, Default)]
pub struct Toaster;

impl Toaster {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let toasts: Vec<(usize, Toast)> = cx
            .try_global::<ToastQueue>()
            .map(|queue| {
                let skip = queue.toasts.len().saturating_sub(MAX_VISIBLE);
                queue.toasts[skip..].to_vec()
            })
            .unwrap_or_default();
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let margin = px(16.0);

        let stack = div()
            .flex()
            .flex_col()
            .gap_2()
            .children(toasts.into_iter().map(|(id, toast)| {
                let action = toast.action.map(|(label, handler)| {
                    Button::new(("toast-action", id), label)
                        .size(ButtonSize::Sm)
                        .on_click(move |event, window, cx| {
                            handler(event, window, cx);
                            dismiss(id, cx);
                        })
                });
                div()
                    .id(("toast", id))
                    .occlude()
                    .w(px(356.0))
                    .flex()
                    .items_center()
                    .gap_4()
                    .p_4()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .text_color(theme.foreground)
                    .text_sm()
                    .shadow_lg()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(toast.title))
                            .when_some(toast.description, |this, description| {
                                this.child(div().text_color(theme.muted_foreground).child(description))
                            }),
                    )
                    .children(action)
                    .with_animation(
                        ("toast-enter", id),
                        Animation::new(Duration::from_millis(250)).with_easing(ease_out_quint()),
                        |toast, t| toast.opacity(t).top(px(16.0) * (1.0 - t)),
                    )
            }));

        deferred(
            anchored()
                .anchor(Anchor::BottomRight)
                .position(point(viewport.width - margin, viewport.height - margin))
                .child(stack),
        )
        .with_priority(4)
    }
}
