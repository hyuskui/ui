use std::time::Duration;

use gpui::{
    div, prelude::*, pulsating_between, px, svg, Animation, AnimationExt, AnyElement, App,
    ClickEvent, ElementId, FontWeight, MouseButton, Pixels, SharedString, Window,
};

use crate::theme::ActiveTheme;

/// One shimmer sweep. GPUI can't mask text with a moving gradient, so the shimmer is a pulse.
const SHIMMER: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AttachmentState {
    /// Picked but not sent yet: a dashed border.
    Idle,
    /// The title shimmers and an image preview is dimmed.
    Uploading,
    Processing,
    /// Destructive border, media and description.
    Error,
    #[default]
    Done,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Sm,
    Xs,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum AttachmentOrientation {
    /// Media beside the text, at least 160px wide.
    #[default]
    Horizontal,
    /// Media stacked above the text in a 96px (120px with text) tile; actions float on the
    /// media's top-right corner.
    Vertical,
}

enum Media {
    Icon(&'static [u8]),
    Element(AnyElement),
    Image(AnyElement),
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A file or image attached to a message or a composer: media, a name, metadata such as
/// "PDF · 2.4 MB", its upload state and optional actions.
#[derive(IntoElement)]
pub struct Attachment {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    media: Option<Media>,
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    actions: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl Attachment {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            media: None,
            state: AttachmentState::default(),
            size: AttachmentSize::default(),
            orientation: AttachmentOrientation::default(),
            actions: Vec::new(),
            on_click: None,
        }
    }

    /// The file name. It truncates to one line.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Secondary metadata such as type and size, or why the upload failed.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An SVG icon for the media tile, tinted and sized for the attachment's size and state.
    pub fn icon(mut self, svg: &'static [u8]) -> Self {
        self.media = Some(Media::Icon(svg));
        self
    }

    /// Any element in the media tile, such as a `Spinner` while uploading.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(Media::Element(media.into_any_element()));
        self
    }

    /// An image preview, e.g. `img(src).size_full()`. It is dimmed until the upload is done.
    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.media = Some(Media::Image(image.into_any_element()));
        self
    }

    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    pub fn orientation(mut self, orientation: AttachmentOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// An action at the end, usually a ghost `Button` of size `Xs` with an icon, such as
    /// remove. Clicking it doesn't trigger the attachment's own `on_click`.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Makes the whole card clickable, e.g. to open a preview.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Attachment {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let state = self.state;
        let error = state == AttachmentState::Error;
        let busy = matches!(
            state,
            AttachmentState::Uploading | AttachmentState::Processing
        );
        let vertical = self.orientation == AttachmentOrientation::Vertical;
        let has_content = self.title.is_some() || self.description.is_some();
        let has_media = self.media.is_some();

        // (gap, media size, icon size, padding with media, padding without media)
        let (gap, media_size, icon_size, pad_media, (pad_x, pad_y)): (
            Pixels,
            Pixels,
            Pixels,
            Pixels,
            (Pixels, Pixels),
        ) = match self.size {
            AttachmentSize::Default => (px(8.0), px(40.0), px(16.0), px(8.0), (px(10.0), px(8.0))),
            AttachmentSize::Sm => (px(10.0), px(32.0), px(16.0), px(6.0), (px(8.0), px(6.0))),
            AttachmentSize::Xs => (px(6.0), px(28.0), px(14.0), px(4.0), (px(6.0), px(4.0))),
        };
        let icon_size = if vertical { px(24.0) } else { icon_size };
        let xs = self.size == AttachmentSize::Xs;
        // shadcn's `rounded-2xl` card (`rounded-xl` at xs) around a `rounded-lg` tile
        // (`rounded-md` at xs). On the default theme's 8px radius these are its 18/10 and
        // 14/8, and they scale with the theme's radius.
        let radius = theme.radius;
        let (card_radius, media_radius) = if xs {
            (radius * 1.75, radius)
        } else {
            (radius * 2.25, radius * 1.25)
        };

        let (media_bg, media_fg) = if error {
            (theme.destructive.opacity(0.1), theme.destructive)
        } else {
            (theme.muted, theme.foreground)
        };
        let media = self.media.map(|media| {
            let image = matches!(media, Media::Image(_));
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .rounded(media_radius)
                .bg(media_bg)
                .map(|this| {
                    if vertical {
                        this.w_full().aspect_square()
                    } else {
                        this.size(media_size)
                    }
                })
                .when(
                    image && !matches!(state, AttachmentState::Done | AttachmentState::Idle),
                    |this| this.opacity(0.6),
                )
                .child(match media {
                    Media::Icon(data) => svg()
                        .data(data)
                        .flex_none()
                        .size(icon_size)
                        .text_color(media_fg)
                        .into_any_element(),
                    Media::Element(element) | Media::Image(element) => element,
                })
        });

        let title = self.title.map(|title| {
            let title = div()
                .id("title")
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(title);
            if busy {
                title
                    .with_animation(
                        "shimmer",
                        Animation::new(SHIMMER)
                            .repeat()
                            .with_easing(pulsating_between(0.4, 1.0)),
                        |this, opacity| this.opacity(opacity),
                    )
                    .into_any_element()
            } else {
                title.into_any_element()
            }
        });
        let description = self.description.map(|description| {
            div()
                .mt(px(2.0))
                .min_w_0()
                .truncate()
                .text_xs()
                .text_color(if error {
                    theme.destructive.opacity(0.8)
                } else {
                    theme.muted_foreground
                })
                .child(description)
        });
        let content = has_content.then(|| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .when(vertical, |this| this.w_full().px_1())
                .line_height(gpui::relative(1.25))
                .children(title)
                .children(description)
        });

        let actions = (!self.actions.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .when(vertical, |this| {
                    this.absolute().top(px(12.0)).right(px(12.0)).gap_1()
                })
                // Keeps a click on an action from also counting as a click on the card.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .children(self.actions)
        });

        let hover_bg = theme.muted.opacity(0.5);
        div()
            .id(self.id)
            .relative()
            .flex()
            .min_w_0()
            .max_w_full()
            .gap(gap)
            .map(|this| {
                if vertical {
                    this.flex_col()
                        .w(if has_content { px(120.0) } else { px(96.0) })
                } else {
                    this.items_center().min_w(px(160.0))
                }
            })
            .map(|this| {
                if has_media {
                    this.p(pad_media)
                } else {
                    this.px(pad_x).py(pad_y)
                }
            })
            .rounded(card_radius)
            .border_1()
            .border_color(if error {
                theme.destructive.opacity(0.3)
            } else {
                theme.border
            })
            .when(state == AttachmentState::Idle, |this| this.border_dashed())
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .map(|this| {
                if self.size == AttachmentSize::Default {
                    this.text_sm()
                } else {
                    this.text_xs()
                }
            })
            .when_some(self.on_click, |this, handler| {
                this.cursor_pointer()
                    .hover(move |style| style.bg(hover_bg))
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(media)
            .children(content)
            .children(actions)
    }
}

/// A row of attachments that scrolls sideways when it overflows.
#[derive(IntoElement)]
pub struct AttachmentGroup {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl AttachmentGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for AttachmentGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AttachmentGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // No visible scrollbar, like shadcn's `scrollbar-none`: the row is short and a bar
        // would sit on top of the cards.
        div()
            .id(self.id)
            .w_full()
            .min_w_0()
            .overflow_x_scroll()
            .child(
                div().flex().items_start().gap_3().py_1().children(
                    self.children
                        .into_iter()
                        .map(|child| div().flex_none().child(child)),
                ),
            )
    }
}
