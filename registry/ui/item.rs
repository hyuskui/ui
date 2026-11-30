use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemSize {
    #[default]
    Md,
    Sm,
    /// The most compact row, for dense lists and menus.
    Xs,
}

/// A list row: optional media on the left, a title and description, and actions on the right.
#[derive(IntoElement)]
pub struct Item {
    title: SharedString,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    actions: Option<AnyElement>,
    header: Option<AnyElement>,
    variant: ItemVariant,
    size: ItemSize,
}

impl Item {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            actions: None,
            header: None,
            variant: ItemVariant::default(),
            size: ItemSize::default(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon, avatar or image shown before the text.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// Buttons or other controls aligned to the end of the row.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Content spanning the full width above the row, such as a cover image.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn variant(mut self, variant: ItemVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ItemSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Item {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (pad_x, pad_y, gap) = match self.size {
            ItemSize::Md => (px(16.0), px(16.0), px(16.0)),
            ItemSize::Sm => (px(16.0), px(12.0), px(10.0)),
            ItemSize::Xs => (px(10.0), px(8.0), px(8.0)),
        };

        div()
            .w_full()
            .flex()
            .items_center()
            .gap(gap)
            .px(pad_x)
            .py(pad_y)
            .rounded(theme.radius)
            // Every variant keeps a 1px border so rows line up when variants are mixed.
            .border_1()
            .border_color(gpui::transparent_black())
            .text_sm()
            // A header wraps the row so it takes a line of its own above the rest.
            .when_some(self.header, |this, header| {
                this.flex_wrap().child(div().w_full().child(header))
            })
            .map(|this| match self.variant {
                ItemVariant::Default => this,
                ItemVariant::Outline => this.border_color(theme.border),
                ItemVariant::Muted => this.bg(theme.muted.opacity(0.5)),
            })
            .when_some(self.media, |this, media| {
                this.child(div().flex_none().flex().items_center().child(media))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(self.title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .text_color(theme.muted_foreground)
                                .line_clamp(2)
                                .child(description),
                        )
                    }),
            )
            .when_some(self.actions, |this, actions| {
                this.child(div().flex_none().flex().items_center().gap_2().child(actions))
            })
    }
}
