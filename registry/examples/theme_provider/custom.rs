//! Custom Themes
//!
//! `light` and `dark` give the provider your own themes. Installing a provider again restyles
//! the running app.
//! @order 3

use gpui::{div, hsla, prelude::*, px, Context, Window};

use crate::theme::Theme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::theme_provider::{theme_mode, ModeToggle, ThemeProvider};

/// Theme::light with an orange primary and rounder corners.
fn ember_light() -> Theme {
    Theme {
        primary: hsla(18.0 / 360.0, 0.88, 0.54, 1.0),
        primary_foreground: hsla(0.0, 0.0, 1.0, 1.0),
        ring: hsla(18.0 / 360.0, 0.88, 0.54, 1.0),
        radius: px(14.0),
        ..Theme::light()
    }
}

fn ember_dark() -> Theme {
    Theme {
        primary: hsla(18.0 / 360.0, 0.9, 0.6, 1.0),
        primary_foreground: hsla(0.0, 0.0, 0.08, 1.0),
        ring: hsla(18.0 / 360.0, 0.9, 0.6, 1.0),
        radius: px(14.0),
        ..Theme::dark()
    }
}

#[derive(Default)]
pub struct ThemeProviderCustom {
    ember: bool,
}

impl Render for ThemeProviderCustom {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                Button::new(
                    "theme-provider-custom-switch",
                    if self.ember {
                        "Use built-in themes"
                    } else {
                        "Use Ember themes"
                    },
                )
                .variant(ButtonVariant::Default)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ember = !this.ember;
                    // Keep the mode the user chose; only the themes change.
                    let provider = ThemeProvider::new(theme_mode(cx));
                    if this.ember {
                        provider.light(ember_light).dark(ember_dark).install(cx);
                    } else {
                        provider.install(cx);
                    }
                })),
            )
            .child(ModeToggle::new("theme-provider-custom-toggle"))
    }
}
