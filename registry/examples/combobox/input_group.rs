//! Input Group
//!
//! `leading` adds an addon before the text, like an `InputGroupAddon`.
//! @order 10
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::icons::{icon, GLOBE};
use crate::theme::ActiveTheme;
use crate::ui::combobox::Combobox;

const TIMEZONES: [(&str, [&str; 6]); 3] = [
    (
        "Americas",
        [
            "(GMT-5) New York",
            "(GMT-8) Los Angeles",
            "(GMT-6) Chicago",
            "(GMT-5) Toronto",
            "(GMT-8) Vancouver",
            "(GMT-3) São Paulo",
        ],
    ),
    (
        "Europe",
        [
            "(GMT+0) London",
            "(GMT+1) Paris",
            "(GMT+1) Berlin",
            "(GMT+1) Rome",
            "(GMT+1) Madrid",
            "(GMT+1) Amsterdam",
        ],
    ),
    (
        "Asia/Pacific",
        [
            "(GMT+9) Tokyo",
            "(GMT+8) Shanghai",
            "(GMT+8) Singapore",
            "(GMT+4) Dubai",
            "(GMT+11) Sydney",
            "(GMT+9) Seoul",
        ],
    ),
];

#[derive(Default)]
pub struct ComboboxInputGroup {
    value: Option<SharedString>,
    open: bool,
}

impl Render for ComboboxInputGroup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted_fg = cx.theme().muted_foreground;
        Combobox::new("comboboxinputgroup", self.value.clone(), self.open)
            .placeholder("Select a timezone")
            .empty("No timezones found.")
            .leading(icon(GLOBE).size(px(16.0)).text_color(muted_fg))
            .content_width(px(240.0))
            .map(|this| {
                TIMEZONES
                    .into_iter()
                    .enumerate()
                    .fold(this, |this, (ix, (group, items))| {
                        let this = items
                            .into_iter()
                            .fold(this.label(group), |this, item| this.option(item, item));
                        let _ = ix;
                        this
                    })
            })
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.value = (!value.is_empty()).then(|| value.clone());
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
