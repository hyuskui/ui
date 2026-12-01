use gpui::{div, prelude::*};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::toast::{toast, Toast, Toaster};

pub fn toast_demo() -> impl IntoElement {
    div()
        .child(
            Button::new("show-toast", "Show Toast")
                .variant(ButtonVariant::Outline)
                .on_click(|_, _, cx| {
                    // The action closes the toast after its handler runs.
                    toast(
                        Toast::new("Event created")
                            .description("Sunday, December 3 at 9:00 AM")
                            .action("Undo", |_, _, _| {}),
                        cx,
                    );
                }),
        )
        // Render once near the root of your app; it draws over everything else.
        .child(Toaster::new())
}
