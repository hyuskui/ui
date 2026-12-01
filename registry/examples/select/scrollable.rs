//! Scrollable
//!
//! A select with many items scrolls, with arrows at the edge that has more.
//! @order 3
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::select::{Select, SelectOption};

pub struct SelectScrollable {
    value: Option<SharedString>,
    open: bool,
}

impl Default for SelectScrollable {
    fn default() -> Self {
        Self {
            value: None,
            open: false,
        }
    }
}

impl Render for SelectScrollable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Select::new("selectscrollable", self.value.clone(), self.open)
            .width(px(256.0))
            .placeholder("Select a timezone")
            .label("North America")
            .option(SelectOption::new("est", "Eastern Standard Time"))
            .option(SelectOption::new("cst", "Central Standard Time"))
            .option(SelectOption::new("mst", "Mountain Standard Time"))
            .option(SelectOption::new("pst", "Pacific Standard Time"))
            .option(SelectOption::new("akst", "Alaska Standard Time"))
            .option(SelectOption::new("hst", "Hawaii Standard Time"))
            .label("Europe & Africa")
            .option(SelectOption::new("gmt", "Greenwich Mean Time"))
            .option(SelectOption::new("cet", "Central European Time"))
            .option(SelectOption::new("eet", "Eastern European Time"))
            .option(SelectOption::new("west", "Western European Summer Time"))
            .option(SelectOption::new("cat", "Central Africa Time"))
            .option(SelectOption::new("eat", "East Africa Time"))
            .label("Asia")
            .option(SelectOption::new("msk", "Moscow Time"))
            .option(SelectOption::new("ist", "India Standard Time"))
            .option(SelectOption::new("cst_china", "China Standard Time"))
            .option(SelectOption::new("jst", "Japan Standard Time"))
            .option(SelectOption::new("kst", "Korea Standard Time"))
            .option(SelectOption::new("ist_indonesia", "Indonesia Central Standard Time"))
            .label("Australia & Pacific")
            .option(SelectOption::new("awst", "Australian Western Standard Time"))
            .option(SelectOption::new("acst", "Australian Central Standard Time"))
            .option(SelectOption::new("aest", "Australian Eastern Standard Time"))
            .option(SelectOption::new("nzst", "New Zealand Standard Time"))
            .option(SelectOption::new("fjt", "Fiji Time"))
            .label("South America")
            .option(SelectOption::new("art", "Argentina Time"))
            .option(SelectOption::new("bot", "Bolivia Time"))
            .option(SelectOption::new("brt", "Brasilia Time"))
            .option(SelectOption::new("clt", "Chile Standard Time"))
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
