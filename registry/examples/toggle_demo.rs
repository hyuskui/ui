use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::{Toggle, ToggleVariant};
use crate::icons::BOOKMARK;

#[derive(Default)]
pub struct Note {
    bold: bool,
    strikethrough: bool,
    bookmarked: bool,
}

impl Render for Note {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Toggle::new("bold", self.bold)
                            .child(div().font_weight(FontWeight::BOLD).child("B"))
                            .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                                this.bold = *pressed;
                                cx.notify();
                            })),
                    )
                    .child(
                        Toggle::new("strikethrough", self.strikethrough)
                            .child(div().line_through().child("S"))
                            .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                                this.strikethrough = *pressed;
                                cx.notify();
                            })),
                    )
                    .child(
                        Toggle::new("bookmark", self.bookmarked)
                            .variant(ToggleVariant::Outline)
                            .child(svg().data(BOOKMARK).size(px(16.0)).text_color(theme.foreground))
                            .child("Bookmark")
                            .on_toggle(cx.listener(|this, pressed: &bool, _, cx| {
                                this.bookmarked = *pressed;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .when(self.bold, |this| this.font_weight(FontWeight::BOLD))
                    .when(self.strikethrough, |this| this.line_through())
                    .child("Pick up the dry cleaning before six."),
            )
    }
}
