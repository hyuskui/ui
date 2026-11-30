use std::{future::Future, rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, ease_out_quint, point, prelude::*, px, svg, Anchor, Animation,
    AnimationExt, AnyElement, App, ClickEvent, FontWeight, Global, Hsla, SharedString,
    TimedTransformation, Transformation, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};

/// Sonner's default lifetime.
const DURATION: Duration = Duration::from_secs(4);
/// Older toasts are dropped from view once this many are on screen.
const MAX_VISIBLE: usize = 3;
/// One turn of the loading icon.
const TURN: Duration = Duration::from_millis(1000);

const CIRCLE_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/></svg>"#;
const INFO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#;
const TRIANGLE_ALERT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/></svg>"#;
const OCTAGON_X: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/></svg>"#;
const LOADER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"#;

type ActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The status a toast reports. Every kind but `Default` shows an icon before the title.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToastKind {
    /// Title and description only.
    #[default]
    Default,
    /// A check mark, for work that finished.
    Success,
    /// An "i" in a circle, for neutral news.
    Info,
    /// A warning triangle, for something to look at.
    Warning,
    /// A crossed octagon, for something that failed.
    Error,
    /// A spinning loader, for work still running. See [`toast_promise`].
    Loading,
}

impl ToastKind {
    fn icon(self, color: Hsla) -> Option<AnyElement> {
        let data = match self {
            ToastKind::Default => return None,
            ToastKind::Success => CIRCLE_CHECK,
            ToastKind::Info => INFO,
            ToastKind::Warning => TRIANGLE_ALERT,
            ToastKind::Error => OCTAGON_X,
            ToastKind::Loading => LOADER,
        };
        let icon = svg().data(data).flex_none().size(px(16.0)).text_color(color);
        Some(if self == ToastKind::Loading {
            // Spins the painted sprite each frame, so the toast itself isn't re-rendered.
            icon.with_timed_transformation(TimedTransformation::rotation(TURN, Transformation::default()))
                .into_any_element()
        } else {
            icon.into_any_element()
        })
    }
}

/// A message for [`toast`].
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    action: Option<(SharedString, ActionHandler)>,
    kind: ToastKind,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            action: None,
            kind: ToastKind::default(),
        }
    }

    /// Sets the status icon shown before the title.
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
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
    let id = push(toast, cx);
    dismiss_later(id, cx);
}

/// Shows `loading` until `task` finishes, then swaps in the toast it resolves to and dismisses
/// that after four seconds. `loading` shows a spinner unless it already has a kind; resolve to
/// a `Success` or `Error` toast to report how it went.
pub fn toast_promise(loading: Toast, task: impl Future<Output = Toast> + 'static, cx: &mut App) {
    let loading = if loading.kind == ToastKind::Default {
        loading.kind(ToastKind::Loading)
    } else {
        loading
    };
    let id = push(loading, cx);
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| {
            replace(id, result, cx);
            dismiss_later(id, cx);
        });
    })
    .detach();
}

fn push(toast: Toast, cx: &mut App) -> usize {
    let queue = cx.default_global::<ToastQueue>();
    let id = queue.next_id;
    queue.next_id += 1;
    queue.toasts.push((id, toast));
    // A Global has no observers, so redraw explicitly.
    cx.refresh_windows();
    id
}

/// Updates a toast in place. Does nothing if it was already dismissed.
fn replace(id: usize, toast: Toast, cx: &mut App) {
    if let Some(queue) = cx.try_global::<ToastQueue>()
        && queue.toasts.iter().any(|(toast_id, _)| *toast_id == id)
    {
        let queue = cx.global_mut::<ToastQueue>();
        if let Some(entry) = queue.toasts.iter_mut().find(|(toast_id, _)| *toast_id == id) {
            entry.1 = toast;
        }
        cx.refresh_windows();
    }
}

fn dismiss_later(id: usize, cx: &mut App) {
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
        if !toasts.is_empty() {
            crate::theme::mark_overlay(cx);
        }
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
                    .children(toast.kind.icon(theme.foreground))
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
