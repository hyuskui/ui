use gpui::{div, prelude::*, px, rems, App, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

/// The font used for inline code. Change it to a monospace family your app loads.
const MONO: &str = "Geist Mono";

#[derive(Clone, Copy, PartialEq)]
enum Style {
    H1,
    H2,
    H3,
    H4,
    P,
    Lead,
    Large,
    Small,
    Muted,
    Blockquote,
    InlineCode,
}

enum Content {
    Text(Style, SharedString),
    List(Vec<SharedString>),
}

/// Text styles for prose: `Typography::h1("Title")`, `Typography::p("Body")`,
/// `Typography::list(["One", "Two"])`, and so on.
#[derive(IntoElement)]
pub struct Typography {
    content: Content,
}

impl Typography {
    fn text(style: Style, text: impl Into<SharedString>) -> Self {
        Self {
            content: Content::Text(style, text.into()),
        }
    }

    pub fn h1(text: impl Into<SharedString>) -> Self {
        Self::text(Style::H1, text)
    }

    /// A section heading with a rule under it.
    pub fn h2(text: impl Into<SharedString>) -> Self {
        Self::text(Style::H2, text)
    }

    pub fn h3(text: impl Into<SharedString>) -> Self {
        Self::text(Style::H3, text)
    }

    pub fn h4(text: impl Into<SharedString>) -> Self {
        Self::text(Style::H4, text)
    }

    pub fn p(text: impl Into<SharedString>) -> Self {
        Self::text(Style::P, text)
    }

    /// A larger, muted intro paragraph.
    pub fn lead(text: impl Into<SharedString>) -> Self {
        Self::text(Style::Lead, text)
    }

    pub fn large(text: impl Into<SharedString>) -> Self {
        Self::text(Style::Large, text)
    }

    pub fn small(text: impl Into<SharedString>) -> Self {
        Self::text(Style::Small, text)
    }

    pub fn muted(text: impl Into<SharedString>) -> Self {
        Self::text(Style::Muted, text)
    }

    pub fn blockquote(text: impl Into<SharedString>) -> Self {
        Self::text(Style::Blockquote, text)
    }

    /// A short code span. GPUI lays out text runs per element, so it sits beside other text
    /// in a flex row rather than inside a paragraph.
    pub fn inline_code(text: impl Into<SharedString>) -> Self {
        Self::text(Style::InlineCode, text)
    }

    /// A bulleted list.
    pub fn list<S: Into<SharedString>>(items: impl IntoIterator<Item = S>) -> Self {
        Self {
            content: Content::List(items.into_iter().map(Into::into).collect()),
        }
    }
}

impl RenderOnce for Typography {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);

        let (style, text) = match self.content {
            Content::List(items) => {
                return div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pl(px(24.0))
                    .text_color(fg)
                    .line_height(rems(1.75))
                    .children(items.into_iter().map(|item| {
                        // The bullet is a dot rather than a glyph so it does not depend on the font.
                        div()
                            .flex()
                            .items_start()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex_none()
                                    .mt(px(12.0))
                                    .size(px(4.0))
                                    .rounded_full()
                                    .bg(fg),
                            )
                            .child(item)
                    }))
                    .into_any_element();
            }
            Content::Text(style, text) => (style, text),
        };

        let base = div().text_color(fg);
        match style {
            Style::H1 => base
                .text_size(rems(2.25))
                .line_height(rems(2.5))
                .font_weight(FontWeight::EXTRA_BOLD),
            Style::H2 => base
                .pb_2()
                .border_b_1()
                .border_color(theme.border)
                .text_size(rems(1.875))
                .line_height(rems(2.25))
                .font_weight(FontWeight::SEMIBOLD),
            Style::H3 => base
                .text_size(rems(1.5))
                .line_height(rems(2.0))
                .font_weight(FontWeight::SEMIBOLD),
            Style::H4 => base
                .text_size(rems(1.25))
                .line_height(rems(1.75))
                .font_weight(FontWeight::SEMIBOLD),
            Style::P => base.line_height(rems(1.75)),
            Style::Lead => base
                .text_size(rems(1.25))
                .line_height(rems(1.75))
                .text_color(muted),
            Style::Large => base
                .text_size(rems(1.125))
                .line_height(rems(1.75))
                .font_weight(FontWeight::SEMIBOLD),
            Style::Small => base
                .text_sm()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM),
            Style::Muted => base.text_sm().text_color(muted),
            Style::Blockquote => base.pl(px(24.0)).border_l_2().border_color(theme.border).italic(),
            Style::InlineCode => base
                .flex_none()
                .px(px(5.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .bg(theme.muted)
                .font_family(MONO)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD),
        }
        .child(text)
        .into_any_element()
    }
}
