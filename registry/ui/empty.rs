use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// A placeholder for a view with nothing to show yet: optional media, a title, a description
/// and actions added with `.child(...)`.
#[derive(IntoElement)]
pub struct Empty {
    title: SharedString,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    outline: bool,
    children: Vec<AnyElement>,
}

impl Empty {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            outline: false,
            children: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon, avatar or image shown above the title.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// Draws a dashed border around the area, for drop zones and empty panels.
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }
}

impl ParentElement for Empty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Empty {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_actions = !self.children.is_empty();

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .p(px(32.0))
            .rounded(theme.radius * 1.5)
            .when(self.outline, |this| {
                this.border_1().border_dashed().border_color(theme.border)
            })
            .child(
                div()
                    .max_w(px(384.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .when_some(self.media, |this, media| this.child(div().mb_2().child(media)))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(self.title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .text_sm()
                                .text_center()
                                .text_color(theme.muted_foreground)
                                .child(description),
                        )
                    }),
            )
            .when(has_actions, |this| {
                this.child(div().flex().items_center().gap_2().children(self.children))
            })
    }
}
