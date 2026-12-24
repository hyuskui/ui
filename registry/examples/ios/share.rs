//! Share Sheet
//!
//! Share an article: Share Link sends its title and address, with a subject for Mail; Share Quote
//! sends only text. On iPad the sheet points at the button. The line under the buttons says how
//! the sheet closed. The browser has no share sheet, so there it says sharing isn't set up.
//! @order 19

use std::{cell::Cell, rc::Rc};

use gpui::{canvas, div, prelude::*, px, Bounds, Context, FontWeight, Pixels, SharedString, Window};

use crate::icons::SHARE;
use crate::ios::button::{Button, ButtonSize, ButtonStyle};
use crate::ios::kit::{safe_area, text};
use crate::theme::ActiveTheme;
use crate::ui::share::{self, Share, ShareOutcome};

const TITLE: &str = "Designing for the thumb";
const URL: &str = "https://hyuskui.com/blog/designing-for-the-thumb";
const QUOTE: &str = "\u{201c}Put the actions people repeat where the thumb already rests.\u{201d}";

#[derive(Default)]
pub struct ShareDemo {
    status: Option<SharedString>,
    /// Where each button is, for the iPad popover.
    link_bounds: Rc<Cell<Bounds<Pixels>>>,
    quote_bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl ShareDemo {
    fn share(&mut self, item: Share, cx: &mut Context<Self>) {
        let task = share::share(item, cx);
        cx.spawn(async move |this, cx| {
            let status: SharedString = match task.await {
                Ok(ShareOutcome::Shared { to: Some(to) }) => format!("Shared to {}", to.rsplit('.').next().unwrap_or(&to)).into(),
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

/// Keeps `cell` up to date with the bounds of the element it's laid over.
fn track(cell: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    let cell = cell.clone();
    canvas(move |bounds, _, _| cell.set(bounds), |_, _, _, _| {}).absolute().inset_0()
}

impl Render for ShareDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        let (link_bounds, quote_bounds) = (self.link_bounds.clone(), self.quote_bounds.clone());

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .pt(safe.top + px(24.0))
            .pb(safe.bottom + px(16.0))
            .px(px(20.0))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(text::LARGE_TITLE))
                            .line_height(px(41.0))
                            .font_weight(FontWeight::BOLD)
                            .child(TITLE),
                    )
                    .child(div().text_size(px(text::SUBHEADLINE)).text_color(theme.muted_foreground).child("hyuskui.com · 4 min read"))
                    .child(div().text_size(px(text::BODY)).line_height(px(22.0)).child(
                        "Phones are held in one hand more often than not. Tab bars, sheets and swipe actions all \
                         sit in the lower half of the screen for that reason.",
                    ))
                    .child(
                        div()
                            .text_size(px(text::BODY))
                            .line_height(px(22.0))
                            .text_color(theme.muted_foreground)
                            .child(QUOTE),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .relative()
                            .child(track(&self.link_bounds))
                            .child(
                                Button::new("share-link", "Share Link")
                                    .icon(SHARE)
                                    .size(ButtonSize::Large)
                                    .full_width(true)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let item = Share::url(URL)
                                            .text(TITLE)
                                            .subject(TITLE)
                                            .anchor(link_bounds.get());
                                        this.share(item, cx);
                                    })),
                            ),
                    )
                    .child(
                        div().relative().child(track(&self.quote_bounds)).child(
                            Button::new("share-quote", "Share Quote")
                                .style(ButtonStyle::Gray)
                                .size(ButtonSize::Large)
                                .full_width(true)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.share(Share::message(QUOTE).anchor(quote_bounds.get()), cx);
                                })),
                        ),
                    )
                    .child(
                        div()
                            .h(px(20.0))
                            .flex()
                            .justify_center()
                            .text_size(px(text::FOOTNOTE))
                            .text_color(theme.muted_foreground)
                            .children(self.status.clone()),
                    ),
            )
    }
}
