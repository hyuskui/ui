//! Share Sheet
//!
//! Share an article: the share button in the top app bar sends its title and address, with a
//! subject for email; Share quote sends only text. The line under the button says which app was
//! picked. The browser has no share sheet, so there it says sharing isn't set up.
//! @order 17

use gpui::{div, prelude::*, px, App, Context, FontWeight, SharedString, Window};

use crate::android::kit::{colors, symbols, text, Colors, TypeScale};
use crate::android::top_app_bar::TopAppBar;
use crate::ui::share::{self, Share, ShareOutcome};

const TITLE: &str = "Designing for the thumb";
const URL: &str = "https://hyuskui.com/blog/designing-for-the-thumb";
const QUOTE: &str = "\u{201c}Put the actions people repeat where the thumb already rests.\u{201d}";

#[derive(Default)]
pub struct ShareDemo {
    status: Option<SharedString>,
}

impl ShareDemo {
    fn share(&mut self, item: Share, cx: &mut Context<Self>) {
        let task = share::share(item, cx);
        cx.spawn(async move |this, cx| {
            let status: SharedString = match task.await {
                Ok(ShareOutcome::Shared { to: Some(to) }) => format!("Shared with {to}").into(),
                Ok(ShareOutcome::Shared { to: None }) => "Shared".into(),
                Ok(ShareOutcome::Dismissed) => "Closed without sharing".into(),
                Ok(ShareOutcome::Unknown) => "The share sheet closed".into(),
                Err(error) => error.to_string().into(),
            };
            this.update(cx, |this, cx| {
                this.status = Some(status);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for ShareDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        let this = cx.entity();
        let share_link = move |_: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| this.share(Share::url(URL).text(TITLE).subject(TITLE), cx));
        };
        TopAppBar::new("article", "Article")
            .navigation(symbols::ARROW_BACK, |_, _| {})
            .action("share", symbols::SHARE, share_link)
            .child(
                div()
                    .px(px(16.0))
                    .pt(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(div().type_scale(text::HEADLINE_MEDIUM).text_color(c.on_surface).child(TITLE))
                    .child(
                        div()
                            .type_scale(text::BODY_MEDIUM)
                            .text_color(c.on_surface_variant)
                            .child("hyuskui.com · 4 min read"),
                    )
                    .child(div().type_scale(text::BODY_LARGE).text_color(c.on_surface).child(
                        "Phones are held in one hand more often than not. Navigation bars, bottom sheets and \
                         swipe actions all sit in the lower half of the screen for that reason.",
                    ))
                    .child(div().type_scale(text::BODY_LARGE).text_color(c.on_surface_variant).child(QUOTE))
                    .child(
                        div()
                            .pt(px(8.0))
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("share-quote")
                                    .h(px(40.0))
                                    .px(px(24.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .cursor_pointer()
                                    .bg(c.secondary_container)
                                    .text_color(c.on_secondary_container)
                                    .hover(|s| s.bg(Colors::layered(c.secondary_container, c.on_secondary_container, 0.08)))
                                    .active(|s| s.bg(Colors::layered(c.secondary_container, c.on_secondary_container, 0.10)))
                                    .type_scale(text::LABEL_LARGE)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Share quote")
                                    .on_click(cx.listener(|this, _, _, cx| this.share(Share::message(QUOTE), cx))),
                            )
                            .children(self.status.clone().map(|status| {
                                div().type_scale(text::BODY_MEDIUM).text_color(c.on_surface_variant).child(status)
                            })),
                    ),
            )
    }
}
