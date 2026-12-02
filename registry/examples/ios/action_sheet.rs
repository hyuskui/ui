//! Action Sheet
//!
//! Tap Share, or touch and hold the photo (right-click with a mouse), for Save, Copy and Delete.
//! @order 7

use gpui::{canvas, div, linear_color_stop, linear_gradient, prelude::*, px, Context, FontWeight, Window};

use crate::icons::{icon, SHARE};
use crate::ios::action_sheet::ActionSheet;
use crate::ios::kit::{listen_for_long_press, system, text};
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct PhotoActions {
    open: bool,
    last: Option<&'static str>,
}

impl PhotoActions {
    fn choose(&mut self, choice: &'static str, cx: &mut Context<Self>) {
        self.last = Some(choice);
        cx.notify();
    }
}

impl Render for PhotoActions {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let this = cx.entity().downgrade();
        let open_on_hold = cx.entity().downgrade();
        let dismiss = cx.entity().downgrade();
        let pick = |choice: &'static str| {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui::App| {
                this.update(cx, |this, cx| this.choose(choice, cx)).ok();
            }
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(16.0))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .relative()
                    .w(px(260.0))
                    .h(px(200.0))
                    .rounded(px(16.0))
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(gpui::rgb(0xff9500), 0.),
                        linear_color_stop(gpui::rgb(0xaf52de), 1.),
                    ))
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                listen_for_long_press(
                                    bounds,
                                    move |_, _, cx| {
                                        open_on_hold
                                            .update(cx, |this, cx| {
                                                this.open = true;
                                                cx.notify();
                                            })
                                            .ok();
                                    },
                                    window,
                                );
                            },
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
            .child(
                div()
                    .id("share")
                    .h(px(44.0))
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .text_size(px(text::BODY))
                    .text_color(system::blue())
                    .child(icon(SHARE).size(px(20.0)).text_color(system::blue()))
                    .child("Share")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .h(px(20.0))
                    .text_size(px(text::FOOTNOTE))
                    .text_color(theme.muted_foreground)
                    .font_weight(FontWeight::MEDIUM)
                    .children(self.last.map(|last| format!("Chose: {last}"))),
            )
            .child(
                ActionSheet::new("photo-actions", self.open)
                    .title("Sunset.heic")
                    .message("Taken today at 6:42 PM")
                    .action("Save to Files", pick("Save to Files"))
                    .action("Copy", pick("Copy"))
                    .destructive_action("Delete Photo", pick("Delete Photo"))
                    .on_dismiss(move |_, cx| {
                        dismiss
                            .update(cx, |this, cx| {
                                this.open = false;
                                cx.notify();
                            })
                            .ok();
                    }),
            )
    }
}
