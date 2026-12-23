use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, SharedString, Window};

use crate::android::kit::{colors, text, TypeScale};

/// A small mark on an icon: a 6dp dot for something new, or a 16dp pill with a count or a short
/// label. Put it on an icon with [`BadgedBox`].
#[derive(IntoElement, Clone)]
pub struct Badge {
    label: Option<SharedString>,
}

impl Badge {
    /// A 6dp dot: something is new, without saying how much.
    pub fn dot() -> Self {
        Self { label: None }
    }

    /// A count. Above `max`, it reads "999+" (for a `max` of 999): Material keeps badges to four
    /// characters.
    pub fn count(count: usize, max: usize) -> Self {
        let label = if count > max { format!("{max}+") } else { count.to_string() };
        Self { label: Some(label.into()) }
    }

    /// A short label, such as "New". Keep it to four characters.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self { label: Some(label.into()) }
    }

    fn is_dot(&self) -> bool {
        self.label.is_none()
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(cx);
        match self.label {
            None => div().flex_none().size(px(6.0)).rounded_full().bg(c.error),
            Some(label) => div()
                .flex_none()
                .min_w(px(16.0))
                .h(px(16.0))
                .px(px(4.0))
                .rounded_full()
                .bg(c.error)
                .flex()
                .items_center()
                .justify_center()
                .font_family(text::FONT)
                .type_scale(text::LABEL_SMALL)
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.on_error)
                .whitespace_nowrap()
                .child(label),
        }
    }
}

/// An icon (or anything 24dp) with a [`Badge`] on its top end corner, where Material puts it: a
/// dot sits on the corner, a count starts 12dp in so it reads over the icon's edge. Leave the
/// badge out (`None`) and only the icon is drawn.
#[derive(IntoElement)]
pub struct BadgedBox {
    content: AnyElement,
    badge: Option<Badge>,
}

impl BadgedBox {
    pub fn new(content: impl IntoElement, badge: Option<Badge>) -> Self {
        Self { content: content.into_any_element(), badge }
    }
}

impl RenderOnce for BadgedBox {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().relative().flex_none().child(self.content).children(self.badge.map(|badge| {
            let (left, top) = if badge.is_dot() { (18.0, 0.0) } else { (12.0, -2.0) };
            div().absolute().left(px(left)).top(px(top)).child(badge)
        }))
    }
}
