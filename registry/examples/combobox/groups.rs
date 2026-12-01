//! Groups
//!
//! `label` starts a group and `separator` ends one.
//! @order 4
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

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
pub struct ComboboxGroups {
    value: Option<SharedString>,
    open: bool,
}

impl Render for ComboboxGroups {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxgroups", self.value.clone(), self.open)
            .placeholder("Select a timezone")
            .empty("No timezones found.")
            .map(|this| {
                TIMEZONES
                    .into_iter()
                    .enumerate()
                    .fold(this, |this, (ix, (group, items))| {
                        let this = items
                            .into_iter()
                            .fold(this.label(group), |this, item| this.option(item, item));
                        if ix + 1 < TIMEZONES.len() {
                            this.separator()
                        } else {
                            this
                        }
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
