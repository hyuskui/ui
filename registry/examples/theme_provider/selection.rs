//! Show Selection
//!
//! `show_selection` marks the chosen mode and gives each row its icon, so System reads as chosen
//! even when it looks the same as Light or Dark.
//! @order 1
//! @height 240

use gpui::{div, prelude::*, Context, Window};

use crate::ui::theme_provider::ModeToggle;

#[derive(Default)]
pub struct ThemeProviderSelection;

impl Render for ThemeProviderSelection {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(ModeToggle::new("theme-provider-selection").show_selection(true))
    }
}
