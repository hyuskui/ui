use gpui::{canvas, div, prelude::*, px, rems, App, Div, FontWeight, SharedString, TextAlign, Window};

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

/// One line of text that ends in "…" when it doesn't fit, cut where the browser cuts it. Use it
/// in place of `truncate()`.
///
/// GPUI's `truncate()` adds up each character's advance on its own, which ignores kerning and
/// overestimates Geist by about 10px over 50 characters, so it drops a character or two that
/// would fit. Here the full text, kept invisible, sizes the box, and the visible text is shaped
/// as a whole and cut to the longest prefix that fits with "…". Newlines become spaces.
pub fn ellipsized(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    // `shape_line` asserts its text is one line.
    let text: SharedString =
        if text.contains(['\n', '\r']) { text.replace(['\n', '\r'], " ").into() } else { text };
    let visible = text.clone();
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(div().invisible().child(text))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| {
                    let style = window.text_style();
                    let font_size = style.font_size.to_pixels(window.rem_size());
                    let line_height = style.line_height_in_pixels(window.rem_size());
                    let shape = |text: SharedString, window: &mut Window| {
                        let run = style.to_run(text.len());
                        window.text_system().shape_line(text, font_size, &[run], None)
                    };
                    let available = bounds.size.width;
                    let mut line = shape(visible.clone(), window);
                    if line.width > available {
                        // The longest prefix that fits with the ellipsis, found by bisection
                        // over the places a cut can't split a grapheme.
                        let ends = cut_points(&visible);
                        let (mut fit, mut over) = (0, ends.len());
                        while over - fit > 1 {
                            let mid = (fit + over) / 2;
                            let candidate: SharedString = format!("{}…", &visible[..ends[mid]]).into();
                            if shape(candidate, window).width <= available {
                                fit = mid;
                            } else {
                                over = mid;
                            }
                        }
                        line = shape(format!("{}…", &visible[..ends[fit]]).into(), window);
                    }
                    line.paint(bounds.origin, line_height, TextAlign::Left, None, window, cx).ok();
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}

/// Byte offsets where `text` can be cut without splitting a grapheme cluster, approximated
/// without a Unicode segmentation table: never before a combining mark, a zero-width joiner, a
/// variation selector, an emoji skin tone or tag, never right after a joiner, and never inside
/// a pair of regional indicators (a flag).
fn cut_points(text: &str) -> Vec<usize> {
    let extends = |c: char| {
        matches!(c as u32,
            0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
            | 0x200D | 0xFE00..=0xFE0F | 0xE0100..=0xE01EF | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
    };
    let regional = |c: char| (0x1F1E6..=0x1F1FF).contains(&(c as u32));
    let mut points = Vec::new();
    let mut previous: Option<char> = None;
    // Regional indicators seen in a row, so a flag's two halves stay together.
    let mut regional_run = 0;
    for (ix, c) in text.char_indices() {
        let joined = previous == Some('\u{200D}');
        let mid_flag = regional(c) && regional_run % 2 == 1;
        if ix == 0 || !(extends(c) || joined || mid_flag) {
            points.push(ix);
        }
        regional_run = if regional(c) { regional_run + 1 } else { 0 };
        previous = Some(c);
    }
    points
}
