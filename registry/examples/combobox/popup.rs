//! Popup
//!
//! `popup(true)` shows the value on a button and puts the search field at the top of the list.
//! @order 9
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

pub struct ComboboxPopup {
    value: Option<SharedString>,
    open: bool,
}

impl Default for ComboboxPopup {
    fn default() -> Self {
        Self {
            value: Some("".into()),
            open: false,
        }
    }
}

impl Render for ComboboxPopup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("comboboxpopup", self.value.clone(), self.open)
            .popup(true)
            .placeholder("Search")
            .option("", "Select country")
            .map(|this| {
                COUNTRIES
                    .into_iter()
                    .fold(this, |this, (_, value, label, _)| this.option(value, label))
            })
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.value = Some(value.clone());
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
