use gpui::{
    div, img, prelude::*, px, AnyElement, App, FontWeight, Hsla, Pixels, SharedString, SharedUri,
    Window,
};

use crate::theme::ActiveTheme;

/// `Sm` 24px, `Default` 32px, `Lg` 40px, or any size in pixels: `.size(px(48.0))`.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum AvatarSize {
    Sm,
    #[default]
    Default,
    Lg,
    Custom(Pixels),
}

impl AvatarSize {
    fn pixels(self) -> Pixels {
        match self {
            AvatarSize::Sm => px(24.0),
            AvatarSize::Default => px(32.0),
            AvatarSize::Lg => px(40.0),
            AvatarSize::Custom(size) => size,
        }
    }
}

impl From<Pixels> for AvatarSize {
    fn from(size: Pixels) -> Self {
        AvatarSize::Custom(size)
    }
}

/// Space the group's background shows around each avatar, so overlaps read as separate faces.
const RING: Pixels = px(2.0);

/// A round image with initials shown while it loads or when it is missing.
#[derive(IntoElement)]
pub struct Avatar {
    src: Option<SharedUri>,
    fallback: SharedString,
    size: AvatarSize,
    badge: Option<Option<Hsla>>,
    grayscale: bool,
}

impl Avatar {
    pub fn new(fallback: impl Into<SharedString>) -> Self {
        Self {
            src: None,
            fallback: fallback.into(),
            size: AvatarSize::default(),
            badge: None,
            grayscale: false,
        }
    }

    pub fn src(mut self, src: impl Into<SharedUri>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn size(mut self, size: impl Into<AvatarSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Draws the image in black and white, like shadcn's `grayscale` class on an avatar.
    pub fn grayscale(mut self, grayscale: bool) -> Self {
        self.grayscale = grayscale;
        self
    }

    /// A status dot at the bottom right, in the theme's primary color.
    pub fn badge(mut self) -> Self {
        self.badge = Some(None);
        self
    }

    /// A status dot in a color of your choosing, e.g. green for "online".
    pub fn badge_color(mut self, color: impl Into<Hsla>) -> Self {
        self.badge = Some(Some(color.into()));
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (bg, fg, ring, primary) =
            (theme.muted, theme.muted_foreground, theme.background, theme.primary);
        let size = self.size.pixels();
        let initials = self.fallback;
        let text_small = size < px(28.0);
        let fallback = move || {
            // GPUI's overflow_hidden does not clip to rounded corners, so round the fill too.
            div()
                .size_full()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(bg)
                .text_color(fg)
                .map(|this| if text_small { this.text_xs() } else { this.text_sm() })
                .font_weight(FontWeight::MEDIUM)
                .child(initials.clone())
                .into_any_element()
        };

        let face = div()
            .size_full()
            .rounded_full()
            .overflow_hidden()
            .map(|this| match self.src {
                Some(src) => this.child(img(src).size_full().rounded_full().grayscale(self.grayscale).with_fallback(fallback)),
                None => this.child(fallback()),
            });

        div()
            .relative()
            .size(size)
            .flex_none()
            .child(face)
            .when_some(self.badge, |this, color| {
                // Scales with the avatar: 10px on the default 32px size, like shadcn's size-2.5.
                let dot = (size * 0.3125).max(px(8.0));
                this.child(
                    div()
                        .absolute()
                        .right(px(-RING.as_f32() / 2.0))
                        .bottom(px(-RING.as_f32() / 2.0))
                        .size(dot + RING * 2.0)
                        .rounded_full()
                        .bg(ring)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(dot).rounded_full().bg(color.unwrap_or(primary))),
                )
            })
    }
}

/// Avatars that overlap left to right, each ringed in the background color, with an optional
/// "+N" bubble at the end for the people not shown.
#[derive(IntoElement, Default)]
pub struct AvatarGroup {
    avatars: Vec<AnyElement>,
    count: Option<SharedString>,
    size: AvatarSize,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Size of the "+N" bubble; match it to the avatars' size.
    pub fn size(mut self, size: impl Into<AvatarSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Shows `+count` after the avatars.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(format!("+{count}").into());
        self
    }

    /// Any label in the count bubble, e.g. an icon glyph or "99+".
    pub fn count_label(mut self, label: impl Into<SharedString>) -> Self {
        self.count = Some(label.into());
        self
    }
}

impl ParentElement for AvatarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.avatars.extend(elements);
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (ring, muted, muted_fg) = (theme.background, theme.muted, theme.muted_foreground);
        let size = self.size.pixels();
        // shadcn's -space-x-2: each avatar overlaps the previous one by 8px.
        let overlap = px(-8.0) - RING;

        let ringed = move |ix: usize, child: AnyElement| {
            div()
                .flex_none()
                .rounded_full()
                .p(RING)
                .bg(ring)
                .when(ix > 0, |this| this.ml(overlap))
                .child(child)
        };

        let mut items: Vec<AnyElement> = self
            .avatars
            .into_iter()
            .enumerate()
            .map(|(ix, child)| ringed(ix, child).into_any_element())
            .collect();
        if let Some(label) = self.count {
            let bubble = div()
                .size(size)
                .rounded_full()
                .bg(muted)
                .flex()
                .items_center()
                .justify_center()
                .text_color(muted_fg)
                .map(|this| if size < px(28.0) { this.text_xs() } else { this.text_sm() })
                .child(label)
                .into_any_element();
            let ix = items.len();
            items.push(ringed(ix, bubble).into_any_element());
        }

        div().flex().items_center().children(items)
    }
}
