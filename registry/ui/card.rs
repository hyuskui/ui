use gpui::{div, prelude::*, px, relative, AnyElement, App, FontWeight, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;

/// How roomy a card is: the gap between its sections and the inset of their content.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardSize {
    /// 16px gaps and inset (24px in [`CardStyle::NewYork`]).
    #[default]
    Default,
    /// 12px gaps and inset and a 14px title, for dense layouts (16px in [`CardStyle::NewYork`]).
    Sm,
}

/// Which shadcn style the card is drawn in.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum CardStyle {
    /// base-nova, shadcn's current docs: a hairline ring instead of a border, a medium title,
    /// and a muted footer bar.
    #[default]
    Nova,
    /// new-york-v4, which shadcn's charts and blocks still render: a bordered card with a soft
    /// shadow, 24px spacing, a semibold title and a plain footer.
    NewYork,
}

/// A bordered surface. Add any elements with `.child(...)`.
#[derive(IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    cover: Option<AnyElement>,
    size: CardSize,
    style: CardStyle,
    spacing: Option<Pixels>,
    footer_fill: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            action: None,
            children: Vec::new(),
            footer: None,
            cover: None,
            size: CardSize::default(),
            style: CardStyle::default(),
            spacing: None,
            footer_fill: true,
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

    /// An element in the header's top-right corner, beside the title and description, such as
    /// a link button or a badge.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Whether nova's footer bar has its muted fill (on by default). Off, the footer keeps its
    /// top border on the card's own background, like shadcn's `CardFooter className="bg-card"`.
    pub fn footer_fill(mut self, fill: bool) -> Self {
        self.footer_fill = fill;
        self
    }

    /// Content shown edge to edge above the header, such as a cover image. The card does not
    /// clip it, so round its top corners to match the card (`theme.radius_xl()`).
    pub fn cover(mut self, cover: impl IntoElement) -> Self {
        self.cover = Some(cover.into_any_element());
        self
    }

    /// Picks a preset gap and inset. See [`CardSize`].
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Picks the look. See [`CardStyle`].
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the gap between sections and the inset of their content directly, overriding `size`
    /// (shadcn's `--card-spacing`).
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = Some(spacing);
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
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
        let nova = self.style == CardStyle::Nova;
        let sm = self.size == CardSize::Sm;
        let inset = self.spacing.unwrap_or(match (self.style, self.size) {
            (CardStyle::Nova, CardSize::Default) => px(16.0),
            (CardStyle::Nova, CardSize::Sm) => px(12.0),
            (CardStyle::NewYork, CardSize::Default) => px(24.0),
            (CardStyle::NewYork, CardSize::Sm) => px(16.0),
        });
        let radius = theme.radius_xl();
        let has_header = self.title.is_some() || self.description.is_some() || self.action.is_some();
        let has_cover = self.cover.is_some();
        // Nova's footer is a full-bleed bar, so it closes the card without bottom padding.
        let footer_bar = nova && self.footer.is_some();

        let header = has_header.then(|| {
            let (title_size, title_leading, title_weight) = match (self.style, sm) {
                (CardStyle::Nova, false) => (px(16.0), relative(1.375), FontWeight::MEDIUM),
                (CardStyle::Nova, true) => (px(14.0), relative(1.375), FontWeight::MEDIUM),
                (CardStyle::NewYork, _) => (px(16.0), relative(1.0), FontWeight::SEMIBOLD),
            };
            div()
                .flex()
                .items_start()
                .gap(px(8.0))
                .px(inset)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(if nova { px(4.0) } else { px(8.0) })
                        .when_some(self.title, |this, title| {
                            this.child(
                                div()
                                    .text_size(title_size)
                                    .line_height(title_leading)
                                    .font_weight(title_weight)
                                    .child(title),
                            )
                        })
                        .when_some(self.description, |this, description| {
                            this.child(
                                div()
                                    .text_sm()
                                    .line_height(px(20.0))
                                    .text_color(theme.muted_foreground)
                                    .child(description),
                            )
                        }),
                )
                .when_some(self.action, |this, action| this.child(div().flex_none().child(action)))
        });

        let footer = self.footer.map(|footer| {
            div()
                .flex()
                .items_center()
                .map(|this| {
                    if nova {
                        this.p(inset)
                            .when(self.footer_fill, |this| this.bg(theme.muted.opacity(0.5)))
                            .border_t_1()
                            .border_color(theme.border)
                            .rounded_b(radius)
                    } else {
                        this.px(inset)
                    }
                })
                .child(footer)
        });

        div()
            .relative()
            .flex()
            .flex_col()
            .gap(inset)
            .when(!has_cover, |this| this.pt(inset))
            .when(!footer_bar, |this| this.pb(inset))
            .rounded(radius)
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .when(nova, |this| this.text_sm().line_height(px(20.0)))
            .when(!nova, |this| this.border_1().border_color(theme.border).shadow_sm())
            .children(self.cover)
            .children(header)
            .when(!self.children.is_empty(), |this| this.child(div().px(inset).children(self.children)))
            .children(footer)
            // Nova's ring-1 is a 1px box-shadow just outside the card, so it takes no room: drawn
            // as an overlay 1px beyond each edge, it leaves the content where the browser puts it
            // and the card measures as shadcn's does, ring included.
            .when(nova, |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(-1.0))
                        .left(px(-1.0))
                        .right(px(-1.0))
                        .bottom(px(-1.0))
                        .rounded(radius + px(1.0))
                        .border_1()
                        .border_color(theme.foreground.opacity(0.1)),
                )
            })
    }
}
