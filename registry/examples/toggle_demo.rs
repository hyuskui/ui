use gpui::{prelude::*, px, svg, Context, Window};

use crate::icons::BOOKMARK;
use crate::theme::ActiveTheme;
use crate::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

/// Lucide's bookmark filled with its stroke color, like shadcn's
/// `group-aria-pressed/toggle:fill-foreground`. GPUI tints an SVG as a mask, so a filled look
/// needs its own fill.
const BOOKMARK_FILLED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="black" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg>"#;

#[derive(Default)]
pub struct Note {
    bookmarked: bool,
}

impl Render for Note {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        Toggle::new("bookmark", self.bookmarked)
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Sm)
            .child(
                svg()
                    .data(if self.bookmarked { BOOKMARK_FILLED } else { BOOKMARK })
                    .size(px(14.0))
                    .text_color(fg),
            )
            .child("Bookmark")
            .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                this.bookmarked = *pressed;
                cx.notify();
            }))
    }
}
