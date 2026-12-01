use gpui::{
    div, prelude::*, px, relative, AnyElement, App, ClickEvent, ElementId, FontWeight,
    HighlightStyle, Pixels, SharedString, StyledText, Window,
};

use crate::theme::ActiveTheme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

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
    /// The most compact row, for dense lists and menus: the description drops to 12px and sits
    /// right under the title.
    Xs,
    /// shadcn's rhea `sm`, used by the AI elements: 14px gap and side padding, 12px top and
    /// bottom, and a description on the 20px text line.
    Compact,
}

/// A list row: optional media on the left, a title and description, and actions on the right.
#[derive(IntoElement)]
pub struct Item {
    id: Option<ElementId>,
    title: SharedString,
    title_suffix: Option<SharedString>,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    actions: Option<AnyElement>,
    header: Option<AnyElement>,
    variant: ItemVariant,
    size: ItemSize,
    radius: Option<Pixels>,
    padding: Option<Pixels>,
    /// The description's line height as a multiple of its font size.
    description_leading: Option<f32>,
    on_click: Option<ClickHandler>,
}

impl Item {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            title: title.into(),
            title_suffix: None,
            description: None,
            media: None,
            actions: None,
            header: None,
            variant: ItemVariant::default(),
            size: ItemSize::default(),
            radius: None,
            padding: None,
            description_leading: None,
            on_click: None,
        }
    }

    /// Text after the title in the muted color, such as an album after a song.
    pub fn title_suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.title_suffix = Some(suffix.into());
        self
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

    /// Overrides the corner radius, which defaults to the theme's plus 2px (shadcn's rounded-lg).
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Overrides the size's padding on every side, e.g. `px(0.0)` inside a menu row that
    /// already pads its content.
    pub fn padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Overrides the description's line height as a multiple of its font size, e.g. `1.0` for
    /// shadcn's `leading-none` on a dense row.
    pub fn description_leading(mut self, leading: f32) -> Self {
        self.description_leading = Some(leading);
        self
    }

    /// The element id of a clickable item. Defaults to the title, so give each clickable item in
    /// a list a unique id when titles can repeat; items that share an id share hover state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Makes the whole row a link: pointer cursor and a muted background on hover. Its element id
    /// comes from [`Item::id`], or the title when none is set: give each item in a list a unique
    /// `.id()` if any titles repeat.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Item {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (pad_x, pad_y, gap) = match self.size {
            // shadcn's docs give `default` and `sm` the same spacing; `sm` items just tend to
            // have no description.
            ItemSize::Md | ItemSize::Sm => (px(12.0), px(10.0), px(10.0)),
            ItemSize::Xs => (px(10.0), px(8.0), px(8.0)),
            ItemSize::Compact => (px(14.0), px(12.0), px(14.0)),
        };
        let (pad_x, pad_y) = self.padding.map_or((pad_x, pad_y), |padding| (padding, padding));
        // With a description the media sits at the top, nudged down to line up with the title.
        let top_media = self.description.is_some();
        let xs = self.size == ItemSize::Xs;
        let muted = theme.muted;

        let title = match self.title_suffix {
            Some(suffix) => {
                let start = self.title.len();
                let text = SharedString::from(format!("{}{suffix}", self.title));
                let muted_fg = HighlightStyle { color: Some(theme.muted_foreground), ..Default::default() };
                StyledText::new(text).with_highlights(vec![(start..start + suffix.len(), muted_fg)]).into_any_element()
            }
            None => self.title.clone().into_any_element(),
        };

        let row = div()
            .w_full()
            .flex()
            .items_center()
            .gap(gap)
            .px(pad_x)
            .py(pad_y)
            // rounded-lg: the theme radius is shadcn's rounded-md, 2px tighter.
            .rounded(self.radius.unwrap_or(theme.radius + px(2.0)))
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
                this.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .when(top_media, |this| this.self_start().mt(px(2.0)))
                        .child(media),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .when(!xs, |this| this.gap_1())
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            // leading-snug
                            .line_height(relative(1.375))
                            .text_color(theme.foreground)
                            .child(title),
                    )
                    .when_some(self.description, |this, description| {
                        // leading-normal (1.5), except rhea's, which keeps the 20px text line.
                        let (size, line_height) = match self.size {
                            ItemSize::Compact => (px(14.0), px(20.0)),
                            ItemSize::Xs => (px(12.0), px(18.0)),
                            _ => (px(14.0), px(21.0)),
                        };
                        let line_height = self.description_leading.map_or(line_height, |leading| size * leading);
                        this.child(
                            words(description, size, window)
                                .text_size(size)
                                .line_height(line_height)
                                .text_color(theme.muted_foreground)
                                // line-clamp-2, without the ellipsis.
                                .max_h(line_height * 2.0)
                                .overflow_hidden(),
                        )
                    }),
            )
            .when_some(self.actions, |this, actions| {
                this.child(div().flex_none().flex().items_center().gap_2().child(actions))
            });

        match self.on_click {
            Some(handler) => row
                .id(self.id.unwrap_or_else(|| ElementId::Name(self.title)))
                .cursor_pointer()
                .hover(move |style| style.bg(muted))
                .on_click(handler)
                .into_any_element(),
            None => row.into_any_element(),
        }
    }
}

/// Text that wraps between words like a browser paragraph. GPUI's line wrapper adds up each
/// character's width without kerning, about 1.5% more than the shaped text, so it breaks lines
/// a word early. Each word here gets its shaped width, and a space's width between words on the
/// same line, so a line ends where the browser's would.
fn words(text: SharedString, size: Pixels, window: &mut Window) -> gpui::Div {
    let style = window.text_style();
    let measure = |word: &str| {
        let run = style.to_run(word.len());
        window.text_system().shape_line(SharedString::from(word.to_string()), size, &[run], None).width
    };
    let space = measure(" ");
    let words: Vec<_> = text.split_whitespace().map(|word| (word.to_string(), measure(word))).collect();
    div()
        .flex()
        .flex_wrap()
        .gap_x(space)
        .children(words.into_iter().map(|(word, width)| div().flex_none().w(width).whitespace_nowrap().child(word)))
}
