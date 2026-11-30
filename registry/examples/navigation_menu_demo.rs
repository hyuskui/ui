use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::navigation_menu::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

const COMPONENTS: [(&str, &str); 4] = [
    ("Alert Dialog", "A modal that interrupts the user with important content."),
    ("Hover Card", "Preview the content behind a link when the pointer rests on it."),
    ("Progress", "Shows how far a task has completed, like a progress bar."),
    ("Tabs", "Layered sections of content shown one panel at a time."),
];

#[derive(Default)]
pub struct SiteNav {
    open: Option<usize>,
}

impl Render for SiteNav {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (muted, muted_fg) = (theme.muted, theme.muted_foreground);

        let getting_started = div()
            .flex()
            .gap_2()
            .child(
                div()
                    .w(px(150.0))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .gap_2()
                    .p_4()
                    .rounded(px(6.0))
                    .bg(muted)
                    .child(div().text_lg().font_weight(FontWeight::MEDIUM).child("hyuskui"))
                    .child(div().text_color(muted_fg).child("Components for GPUI that you copy and own.")),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(NavigationMenuLink::new("intro", "Introduction").description("Why copy-and-own components."))
                    .child(NavigationMenuLink::new("install", "Installation").description("Add the theme and a first component."))
                    .child(NavigationMenuLink::new("typography", "Typography").description("Headings, paragraphs and lists.")),
            );

        let components = div().flex().flex_wrap().children(COMPONENTS.iter().enumerate().map(|(ix, (title, description))| {
            div()
                .w_1_2()
                .child(NavigationMenuLink::new(("component", ix), *title).description(*description))
        }));

        // Top-aligned so the panels have room to open downward in the preview.
        div().h(px(300.0)).flex().items_start().child(
            NavigationMenu::new("site-nav", self.open)
                .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(NavigationMenuItem::new("Getting started").width(px(440.0)).content(getting_started))
                .item(NavigationMenuItem::new("Components").width(px(480.0)).content(components))
                .item(NavigationMenuItem::new("Docs").on_click(|_, _, _| println!("open docs"))),
        )
    }
}
