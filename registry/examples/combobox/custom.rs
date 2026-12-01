//! Custom Items
//!
//! `option_with_description` draws a title over a line of muted text.
//! @order 5
//! @height 288

use gpui::{prelude::*, Context, SharedString, Window};

use crate::ui::combobox::Combobox;

const COUNTRIES: [(&str, &str, &str, &str); 19] = [
    ("ar", "argentina", "Argentina", "South America"),
    ("au", "australia", "Australia", "Oceania"),
    ("br", "brazil", "Brazil", "South America"),
    ("ca", "canada", "Canada", "North America"),
    ("cn", "china", "China", "Asia"),
    ("co", "colombia", "Colombia", "South America"),
    ("eg", "egypt", "Egypt", "Africa"),
    ("fr", "france", "France", "Europe"),
    ("de", "germany", "Germany", "Europe"),
    ("it", "italy", "Italy", "Europe"),
    ("jp", "japan", "Japan", "Asia"),
    ("ke", "kenya", "Kenya", "Africa"),
    ("mx", "mexico", "Mexico", "North America"),
    ("nz", "new-zealand", "New Zealand", "Oceania"),
    ("ng", "nigeria", "Nigeria", "Africa"),
    ("za", "south-africa", "South Africa", "Africa"),
    ("kr", "south-korea", "South Korea", "Asia"),
    ("gb", "united-kingdom", "United Kingdom", "Europe"),
    ("us", "united-states", "United States", "North America"),
];

#[derive(Default)]
pub struct ComboboxCustom {
    value: Option<SharedString>,
    open: bool,
}

impl Render for ComboboxCustom {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxcustom", self.value.clone(), self.open)
            .placeholder("Search countries...")
            .empty("No countries found.")
            .map(|this| {
                COUNTRIES
                    .into_iter()
                    .fold(this, |this, (code, value, label, continent)| {
                        this.option_with_description(value, label, format!("{continent} ({code})"))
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
