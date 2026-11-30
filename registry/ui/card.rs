use gpui::{div, prelude::*, px, AnyElement, App, FontWeight, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;

/// How roomy a card is: the gap between its sections and the inset of their content.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardSize {
    /// 24px gaps and inset.
    #[default]
    Default,
    /// 16px gaps and inset, for dense layouts.
    Sm,
}

/// A bordered surface. Add any elements with `.child(...)`.
#[derive(IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    cover: Option<AnyElement>,
    size: CardSize,
    spacing: Option<Pixels>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            children: Vec::new(),
            footer: None,
            cover: None,
            size: CardSize::default(),
            spacing: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Content shown edge to edge above the header, such as a cover image. The card does not
    /// clip it, so round its top corners to match the card.
    pub fn cover(mut self, cover: impl IntoElement) -> Self {
        self.cover = Some(cover.into_any_element());
        self
    }

    /// Picks a preset gap and inset. See [`CardSize`].
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the gap between sections and the inset of their content directly, overriding `size`.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = Some(spacing);
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_header = self.title.is_some() || self.description.is_some();
        let inset = self.spacing.unwrap_or(match self.size {
            CardSize::Default => px(24.0),
            CardSize::Sm => px(16.0),
        });
        let has_cover = self.cover.is_some();

        div()
            .flex()
            .flex_col()
            .gap(inset)
            .pb(inset)
            .when(!has_cover, |this| this.pt(inset))
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .shadow_sm()
            .children(self.cover)
            .when(has_header, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .px(inset)
                        .when_some(self.title, |this, title| {
                            this.child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                        })
                        .when_some(self.description, |this, description| {
                            this.child(
                                div()
                                    .text_sm()
                                    .text_color(theme.muted_foreground)
                                    .child(description),
                            )
                        }),
                )
            })
            .child(div().px(inset).children(self.children))
            .when_some(self.footer, |this, footer| {
                this.child(div().flex().items_center().px(inset).child(footer))
            })
    }
}
