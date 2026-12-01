use gpui::{div, prelude::*, px, svg, AnyElement, App, FontWeight, Hsla, Pixels, SharedString, Window};

use crate::theme::ActiveTheme;

/// A placeholder for a view with nothing to show yet: optional media, a title, a description
/// and content added with `.child(...)`, such as actions.
#[derive(IntoElement)]
pub struct Empty {
    title: SharedString,
    description: Option<SharedString>,
    media: Option<Media>,
    outline: bool,
    background: Option<Hsla>,
    row: bool,
    description_width: Option<Pixels>,
    pretty: bool,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

enum Media {
    Icon(&'static [u8]),
    Element(AnyElement),
}

impl Empty {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            outline: false,
            background: None,
            row: false,
            description_width: None,
            pretty: false,
            children: Vec::new(),
            footer: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Narrows the description below the 384px column, e.g. `px(320.0)` for shadcn's `max-w-xs`.
    pub fn description_width(mut self, width: Pixels) -> Self {
        self.description_width = Some(width);
        self
    }

    /// Wraps the description like CSS `text-wrap: pretty`, filling each line in turn, instead of
    /// balancing its lines.
    pub fn description_pretty(mut self) -> Self {
        self.pretty = true;
        self
    }

    /// An avatar, image or any element shown above the title as it is.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(Media::Element(media.into_any_element()));
        self
    }

    /// An icon in a small muted tile above the title, shadcn's `EmptyMedia variant="icon"`.
    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.media = Some(Media::Icon(icon));
        self
    }

    /// Draws a dashed border around the area, for drop zones and empty panels.
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    /// Fills the area, e.g. `theme.muted.opacity(0.3)` to set it apart from the page.
    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    /// Lays the content out in a centered row 8px apart, for a pair of buttons, instead of a
    /// column.
    pub fn row(mut self) -> Self {
        self.row = true;
        self
    }

    /// An element below the content, such as a "Learn More" link.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for Empty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Empty {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_content = !self.children.is_empty();
        // max-w-sm
        let column = px(384.0);

        let media = self.media.map(|media| match media {
            Media::Icon(data) => div()
                .size(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.radius_lg())
                .bg(theme.muted)
                .child(svg().data(data).size(px(16.0)).text_color(theme.foreground))
                .into_any_element(),
            Media::Element(element) => element,
        });

        div()
            .w_full()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .p_6()
            .rounded(theme.radius_xl())
            .text_center()
            .when(self.outline, |this| {
                this.border_1().border_dashed().border_color(theme.border)
            })
            .when_some(self.background, |this, color| this.bg(color))
            .child(
                div()
                    .max_w(column)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .when_some(media, |this, media| this.child(div().mb_2().child(media)))
                    .child(
                        // tracking-tight (-0.35px) is left out: GPUI has no letter spacing.
                        div()
                            .text_sm()
                            .line_height(px(20.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(self.title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(
                            balanced(description, px(14.0), self.description_width.unwrap_or(column), self.pretty, window)
                                .text_sm()
                                // leading-relaxed
                                .line_height(px(22.75))
                                .text_color(theme.muted_foreground),
                        )
                    }),
            )
            .when(has_content, |this| {
                this.child(
                    div()
                        .w_full()
                        .max_w(column)
                        .flex()
                        .items_center()
                        .text_sm()
                        .line_height(px(20.0))
                        .map(|this| {
                            if self.row {
                                this.justify_center().gap_2()
                            } else {
                                this.flex_col().gap(px(10.0))
                            }
                        })
                        .children(self.children),
                )
            })
            .children(self.footer)
    }
}

/// Centered text wrapped like CSS `text-wrap: balance`: as many lines as fit in `max`, with the
/// breaks that make them most even (least squared slack, as Chrome picks them). With `pretty`,
/// each line is filled before the next, like `text-wrap: pretty` on short text. Each word gets
/// its shaped width, as GPUI's own wrapping ignores kerning and would break a word early (see
/// `item.rs`).
fn balanced(text: SharedString, size: Pixels, max: Pixels, pretty: bool, window: &mut Window) -> gpui::Div {
    let style = window.text_style();
    let measure = |text: &str| {
        let run = style.to_run(text.len());
        window.text_system().shape_line(SharedString::from(text.to_string()), size, &[run], None).width
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    let n = words.len();
    let line = |from: usize, to: usize| words[from..to].join(" ");
    // best[i]: (cost, lines, previous break) for laying out words[..i].
    let mut best: Vec<Option<(f32, usize, usize)>> = vec![None; n + 1];
    best[0] = Some((0.0, 0, 0));
    for to in 1..=n {
        for from in (0..to).rev() {
            let width = measure(&line(from, to));
            if width > max && to - from > 1 {
                break;
            }
            let Some((cost, lines, _)) = best[from] else { continue };
            let slack = (max - width).max(px(0.0)).as_f32();
            // Pretty wrapping fills early lines first: only the last line's slack is free.
            let cost = if pretty { cost - width.as_f32() * (n - to + 1) as f32 } else { cost + slack * slack };
            let candidate = (cost, lines + 1, from);
            // Fewer lines first, then the evenest.
            if best[to].is_none_or(|(c, l, _)| (candidate.1, candidate.0) < (l, c)) {
                best[to] = Some(candidate);
            }
        }
    }
    let mut lines = Vec::new();
    let mut to = n;
    while to > 0 {
        let from = best[to].map_or(0, |(_, _, from)| from);
        lines.push(line(from, to));
        to = from;
    }
    lines.reverse();
    div()
        .flex()
        .flex_col()
        .items_center()
        .children(lines.into_iter().map(|line| div().whitespace_nowrap().child(line)))
}
